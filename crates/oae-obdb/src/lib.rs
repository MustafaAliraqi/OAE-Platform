#![forbid(unsafe_code)]

//! Runtime reader for separately licensed OBDb signal-set packs.
//! The CC BY-SA data is loaded from a user-provided file path and is not embedded.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ObdbError {
    #[error("OBDb file I/O error: {0}")]
    Io(String),
    #[error("OBDb JSON error: {0}")]
    Json(String),
    #[error("OBDb command for service 0x{service:02X}, PID 0x{pid:02X} was not found")]
    CommandNotFound { service: u8, pid: u8 },
    #[error("OBDb signal {signal} has invalid format metadata")]
    InvalidFormat { signal: String },
    #[error("OBDb signal {signal} needs {required} bits but response contains {available}")]
    TruncatedSignal {
        signal: String,
        required: usize,
        available: usize,
    },
    #[error("OBDb signal {signal} has a zero divisor")]
    ZeroDivisor { signal: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecodedSignal {
    pub id: String,
    pub name: String,
    pub path: Option<String>,
    pub raw: i64,
    pub value: Option<f64>,
    pub mapped_value: Option<String>,
    pub description: Option<String>,
    pub unit: Option<String>,
    pub hidden: bool,
}

#[derive(Debug, Clone)]
pub struct ObdbCatalog {
    root: Value,
}

impl ObdbCatalog {
    pub fn from_json(input: &str) -> Result<Self, ObdbError> {
        let root: Value =
            serde_json::from_str(input).map_err(|e| ObdbError::Json(e.to_string()))?;
        if !root.get("commands").and_then(Value::as_array).is_some() {
            return Err(ObdbError::Json("commands array is missing".into()));
        }
        Ok(Self { root })
    }

    pub fn load_from_path(path: impl AsRef<Path>) -> Result<Self, ObdbError> {
        let input = std::fs::read_to_string(path).map_err(|e| ObdbError::Io(e.to_string()))?;
        Self::from_json(&input)
    }

    pub fn notice(&self) -> Option<&str> {
        self.root.get("notice").and_then(Value::as_str)
    }

    pub fn command_count(&self) -> usize {
        self.root
            .get("commands")
            .and_then(Value::as_array)
            .map_or(0, Vec::len)
    }

    pub fn decode_pid(
        &self,
        service: u8,
        pid: u8,
        payload: &[u8],
    ) -> Result<Vec<DecodedSignal>, ObdbError> {
        let service_key = format!("{service:02X}");
        let pid_key = format!("{pid:02X}");
        let commands = self.root["commands"]
            .as_array()
            .expect("validated commands");
        let command = commands
            .iter()
            .find(|command| {
                command["cmd"]
                    .get(&service_key)
                    .and_then(Value::as_str)
                    .is_some_and(|value| value.eq_ignore_ascii_case(&pid_key))
            })
            .ok_or(ObdbError::CommandNotFound { service, pid })?;
        let mut decoded = Vec::new();
        for signal in command["signals"].as_array().into_iter().flatten() {
            decoded.push(decode_signal(signal, payload)?);
        }
        Ok(decoded)
    }
}

fn decode_signal(signal: &Value, payload: &[u8]) -> Result<DecodedSignal, ObdbError> {
    let id = signal["id"].as_str().unwrap_or("unknown").to_owned();
    let fmt = &signal["fmt"];
    let len = fmt["len"]
        .as_u64()
        .map(|v| v as usize)
        .filter(|v| (1..=64).contains(v))
        .ok_or_else(|| ObdbError::InvalidFormat { signal: id.clone() })?;
    let start = fmt["bix"].as_u64().unwrap_or(0) as usize;
    if start.saturating_add(len) > payload.len().saturating_mul(8) {
        return Err(ObdbError::TruncatedSignal {
            signal: id,
            required: start + len,
            available: payload.len() * 8,
        });
    }
    let mut raw = 0_u64;
    for bit in start..start + len {
        let value = (payload[bit / 8] >> (7 - (bit % 8))) & 1;
        raw = (raw << 1) | u64::from(value);
    }
    let signed = fmt["sign"].as_bool().unwrap_or(false);
    let raw_signed = if signed && len < 64 && raw & (1_u64 << (len - 1)) != 0 {
        (raw as i128 - (1_i128 << len)) as i64
    } else {
        raw as i64
    };
    let multiplier = fmt["mul"].as_f64().unwrap_or(1.0);
    let divisor = fmt["div"].as_f64().unwrap_or(1.0);
    if divisor == 0.0 {
        return Err(ObdbError::ZeroDivisor { signal: id });
    }
    let offset = fmt["add"].as_f64().unwrap_or(0.0);
    let physical = (raw_signed as f64 * multiplier) / divisor + offset;
    let null_min = fmt["nullmin"].as_f64();
    let null_max = fmt["nullmax"].as_f64();
    let is_null =
        null_min.is_some_and(|v| physical <= v) || null_max.is_some_and(|v| physical >= v);
    let map_key = raw_signed.to_string();
    let mapped = fmt["map"].get(map_key.as_str());
    Ok(DecodedSignal {
        id,
        name: signal["name"]
            .as_str()
            .unwrap_or("Unnamed signal")
            .to_owned(),
        path: signal["path"].as_str().map(str::to_owned),
        raw: raw_signed,
        value: if is_null { None } else { Some(physical) },
        mapped_value: mapped.and_then(|v| v["value"].as_str()).map(str::to_owned),
        description: mapped
            .and_then(|v| v["description"].as_str())
            .or_else(|| signal["description"].as_str())
            .map(str::to_owned),
        unit: fmt["unit"].as_str().map(str::to_owned),
        hidden: signal["hidden"].as_bool().unwrap_or(false),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = r#"{
      "notice":"OBDb CC BY-SA 4.0",
      "commands":[
        {"cmd":{"01":"0C"},"signals":[
          {"id":"RPM","name":"Engine RPM","fmt":{"len":16,"div":4,"unit":"rpm"}},
          {"id":"SECOND","name":"Second byte","fmt":{"bix":16,"len":8,"unit":"scalar"}}
        ]},
        {"cmd":{"01":"05"},"signals":[
          {"id":"ECT","name":"Coolant temperature","fmt":{"len":8,"add":-40,"unit":"celsius"}}
        ]},
        {"cmd":{"01":"03"},"signals":[
          {"id":"FUEL","name":"Fuel status","fmt":{"len":8,"map":{"2":{"value":"CL","description":"Closed loop"}}}}
        ]}
      ]
    }"#;

    #[test]
    fn decodes_standard_rpm_and_bit_offset_signal() {
        let catalog = ObdbCatalog::from_json(FIXTURE).unwrap();
        let values = catalog.decode_pid(0x01, 0x0C, &[0x1A, 0xF8, 0x7F]).unwrap();
        assert_eq!(values[0].raw, 0x1AF8);
        assert_eq!(values[0].value, Some(1726.0));
        assert_eq!(values[1].raw, 0x7F);
    }

    #[test]
    fn decodes_offset_temperature() {
        let catalog = ObdbCatalog::from_json(FIXTURE).unwrap();
        let values = catalog.decode_pid(0x01, 0x05, &[90]).unwrap();
        assert_eq!(values[0].value, Some(50.0));
    }

    #[test]
    fn decodes_mapped_signal_value() {
        let catalog = ObdbCatalog::from_json(FIXTURE).unwrap();
        let values = catalog.decode_pid(0x01, 0x03, &[2]).unwrap();
        assert_eq!(values[0].mapped_value.as_deref(), Some("CL"));
        assert_eq!(values[0].description.as_deref(), Some("Closed loop"));
    }

    #[test]
    fn reads_the_pinned_upstream_saej1979_pack_without_embedding_it() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/automotive/obdb/SAEJ1979/signalsets/v3/default.json");
        let catalog = ObdbCatalog::load_from_path(path).unwrap();
        assert_eq!(catalog.command_count(), 205);
        assert!(catalog
            .notice()
            .unwrap()
            .contains("obdb@clutch.engineering"));
        let rpm = catalog.decode_pid(0x01, 0x0C, &[0x1A, 0xF8]).unwrap();
        assert_eq!(rpm[0].id, "RPM");
        assert_eq!(rpm[0].value, Some(1726.0));
    }

    #[test]
    fn refuses_to_guess_when_payload_is_short() {
        let catalog = ObdbCatalog::from_json(FIXTURE).unwrap();
        assert!(matches!(
            catalog.decode_pid(0x01, 0x0C, &[0x1A]),
            Err(ObdbError::TruncatedSignal { .. })
        ));
    }
}
