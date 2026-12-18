#![forbid(unsafe_code)]

//! Read-only DBC parser and CAN signal decoder.
//! Supports BO_, SG_, CM_ (message/signal), and VAL_ records.
//! It deliberately does not infer vehicle applicability from a DBC filename.

pub mod catalog;

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Database {
    pub name: String,
    pub messages: BTreeMap<u32, Message>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub id: u32,
    pub name: String,
    pub length: u8,
    pub sender: String,
    pub comment: Option<String>,
    pub signals: Vec<Signal>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Signal {
    pub name: String,
    pub start_bit: u16,
    pub bit_length: u8,
    pub byte_order: ByteOrder,
    pub signed: bool,
    pub factor: f64,
    pub offset: f64,
    pub minimum: f64,
    pub maximum: f64,
    pub unit: String,
    pub receivers: Vec<String>,
    pub comment: Option<String>,
    pub values: BTreeMap<i64, String>,
    pub multiplex: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ByteOrder {
    LittleEndian,
    BigEndian,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecodedSignal {
    pub name: String,
    pub raw: i64,
    pub physical: f64,
    pub unit: String,
    pub minimum: f64,
    pub maximum: f64,
    pub comment: Option<String>,
    pub value_description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecodedFrame {
    pub database: String,
    pub message_id: u32,
    pub message_name: String,
    pub expected_length: u8,
    pub actual_length: usize,
    pub signals: Vec<DecodedSignal>,
}

#[derive(Debug, Error, PartialEq)]
pub enum DbcError {
    #[error("DBC parse error on line {line}: {message}")]
    Parse { line: usize, message: String },
    #[error("duplicate CAN message identifier 0x{id:X}")]
    DuplicateMessage { id: u32 },
    #[error("message 0x{id:X} is not present in database")]
    MessageNotFound { id: u32 },
    #[error("CAN payload length {actual} does not match DBC message length {expected}")]
    PayloadLength { expected: u8, actual: usize },
    #[error("signal {signal} exceeds message payload bounds")]
    SignalOutOfBounds { signal: String },
    #[error("signal {signal} uses unsupported multiplexing selector {selector}")]
    UnsupportedMultiplexing { signal: String, selector: String },
    #[error("signal {signal} has an invalid bit length")]
    InvalidSignalLength { signal: String },
    #[error("signal {signal} produced a non-finite physical value")]
    InvalidSignalScaling { signal: String },
}

impl Database {
    pub fn parse(name: impl Into<String>, input: &str) -> Result<Self, DbcError> {
        let mut db = Self {
            name: name.into(),
            messages: BTreeMap::new(),
        };
        let mut current: Option<u32> = None;
        let mut message_comments: BTreeMap<u32, String> = BTreeMap::new();
        let mut signal_comments: BTreeMap<(u32, String), String> = BTreeMap::new();
        let mut value_tables: BTreeMap<(u32, String), BTreeMap<i64, String>> = BTreeMap::new();
        for (index, raw_line) in input.lines().enumerate() {
            let line_no = index + 1;
            let line = raw_line.trim();
            if let Some(rest) = line.strip_prefix("BO_ ") {
                let mut parts = rest.split_whitespace();
                let id = parts
                    .next()
                    .and_then(|v| v.parse::<u32>().ok())
                    .ok_or_else(|| parse_err(line_no, "invalid BO_ identifier"))?;
                let name = parts
                    .next()
                    .ok_or_else(|| parse_err(line_no, "missing BO_ name"))?
                    .trim_end_matches(':')
                    .to_owned();
                let len_token = parts
                    .next()
                    .ok_or_else(|| parse_err(line_no, "missing BO_ length"))?;
                let length = len_token
                    .trim_end_matches(':')
                    .parse::<u8>()
                    .map_err(|_| parse_err(line_no, "invalid BO_ length"))?;
                if length > 64 {
                    return Err(parse_err(line_no, "message length must be 0..64 bytes"));
                }
                let sender = parts.next().unwrap_or("").to_owned();
                if db
                    .messages
                    .insert(
                        id,
                        Message {
                            id,
                            name,
                            length,
                            sender,
                            comment: None,
                            signals: Vec::new(),
                        },
                    )
                    .is_some()
                {
                    return Err(DbcError::DuplicateMessage { id });
                }
                current = Some(id);
            } else if let Some(rest) = line
                .strip_prefix(" SG_ ")
                .or_else(|| line.strip_prefix("SG_ "))
            {
                let id = current.ok_or_else(|| parse_err(line_no, "SG_ appears before BO_"))?;
                let signal = parse_signal(rest, line_no)?;
                db.messages
                    .get_mut(&id)
                    .expect("current message exists")
                    .signals
                    .push(signal);
            } else if line.starts_with("CM_ BO_ ") {
                if let Some((id, comment)) = parse_comment(line, "CM_ BO_ ") {
                    message_comments.insert(id, comment);
                }
            } else if line.starts_with("CM_ SG_ ") {
                if let Some((id, signal, comment)) = parse_signal_comment(line) {
                    signal_comments.insert((id, signal), comment);
                }
            } else if line.starts_with("VAL_ ") {
                if let Some((id, signal, values)) = parse_value_table(line) {
                    value_tables.insert((id, signal), values);
                }
            }
        }
        for (id, comment) in message_comments {
            if let Some(m) = db.messages.get_mut(&id) {
                m.comment = Some(comment);
            }
        }
        for (id, message) in db.messages.iter_mut() {
            for signal in &mut message.signals {
                if let Some(comment) = signal_comments.get(&(*id, signal.name.clone())) {
                    signal.comment = Some(comment.clone());
                }
                if let Some(values) = value_tables.get(&(*id, signal.name.clone())) {
                    signal.values = values.clone();
                }
            }
        }
        Ok(db)
    }

    pub fn decode(&self, id: u32, payload: &[u8]) -> Result<DecodedFrame, DbcError> {
        let message = self
            .messages
            .get(&id)
            .ok_or(DbcError::MessageNotFound { id })?;
        if payload.len() != message.length as usize {
            return Err(DbcError::PayloadLength {
                expected: message.length,
                actual: payload.len(),
            });
        }
        let mut decoded = Vec::with_capacity(message.signals.len());
        let mut mux_value: Option<i64> = None;
        for signal in &message.signals {
            if signal.bit_length == 0 || signal.bit_length > 64 {
                return Err(DbcError::InvalidSignalLength {
                    signal: signal.name.clone(),
                });
            }
            if let Some(mux) = &signal.multiplex {
                if mux == "M" {
                    continue;
                }
                let selector =
                    mux.strip_prefix('m')
                        .ok_or_else(|| DbcError::UnsupportedMultiplexing {
                            signal: signal.name.clone(),
                            selector: mux.clone(),
                        })?;
                let expected =
                    selector
                        .parse::<i64>()
                        .map_err(|_| DbcError::UnsupportedMultiplexing {
                            signal: signal.name.clone(),
                            selector: mux.clone(),
                        })?;
                let actual = match mux_value {
                    Some(v) => v,
                    None => {
                        let selector_signal = message
                            .signals
                            .iter()
                            .find(|s| s.multiplex.as_deref() == Some("M"))
                            .ok_or_else(|| DbcError::UnsupportedMultiplexing {
                                signal: signal.name.clone(),
                                selector: mux.clone(),
                            })?;
                        let raw = extract_raw(selector_signal, payload)?;
                        mux_value = Some(raw);
                        raw
                    }
                };
                if actual != expected {
                    continue;
                }
            }
            let raw = extract_raw(signal, payload)?;
            if signal.multiplex.as_deref() == Some("M") {
                mux_value = Some(raw);
            }
            let physical = (raw as f64) * signal.factor + signal.offset;
            if !physical.is_finite() {
                return Err(DbcError::InvalidSignalScaling {
                    signal: signal.name.clone(),
                });
            }
            decoded.push(DecodedSignal {
                name: signal.name.clone(),
                raw,
                physical,
                unit: signal.unit.clone(),
                minimum: signal.minimum,
                maximum: signal.maximum,
                comment: signal.comment.clone(),
                value_description: signal.values.get(&raw).cloned(),
            });
        }
        Ok(DecodedFrame {
            database: self.name.clone(),
            message_id: id,
            message_name: message.name.clone(),
            expected_length: message.length,
            actual_length: payload.len(),
            signals: decoded,
        })
    }
}

fn parse_err(line: usize, message: &str) -> DbcError {
    DbcError::Parse {
        line,
        message: message.into(),
    }
}
fn parse_signal(input: &str, line: usize) -> Result<Signal, DbcError> {
    let colon = input
        .find(':')
        .ok_or_else(|| parse_err(line, "SG_ missing colon"))?;
    let mut left = input[..colon].split_whitespace();
    let name = left
        .next()
        .ok_or_else(|| parse_err(line, "SG_ missing name"))?
        .to_owned();
    let multiplex = left.next().map(str::to_owned);
    let rest = input[colon + 1..].trim();
    let bar = rest
        .find('|')
        .ok_or_else(|| parse_err(line, "SG_ missing bit separator"))?;
    let start_bit = rest[..bar]
        .trim()
        .parse::<u16>()
        .map_err(|_| parse_err(line, "invalid signal start bit"))?;
    let after_bar = &rest[bar + 1..];
    let at = after_bar
        .find('@')
        .ok_or_else(|| parse_err(line, "SG_ missing byte order"))?;
    let bit_length = after_bar[..at]
        .trim()
        .parse::<u8>()
        .map_err(|_| parse_err(line, "invalid signal bit length"))?;
    if !(1..=64).contains(&bit_length) {
        return Err(parse_err(
            line,
            "signal bit length must be between 1 and 64",
        ));
    }
    let tail = &after_bar[at + 1..];
    let order = tail
        .as_bytes()
        .first()
        .copied()
        .ok_or_else(|| parse_err(line, "missing byte order"))?;
    let sign = tail
        .as_bytes()
        .get(1)
        .copied()
        .ok_or_else(|| parse_err(line, "missing sign"))?;
    let byte_order = match order {
        b'1' => ByteOrder::LittleEndian,
        b'0' => ByteOrder::BigEndian,
        _ => return Err(parse_err(line, "byte order must be 0 or 1")),
    };
    if !matches!(sign, b'+' | b'-') {
        return Err(parse_err(line, "signal sign must be + or -"));
    }
    let p0 = tail
        .find('(')
        .ok_or_else(|| parse_err(line, "missing factor/offset"))?;
    let p1 = tail[p0 + 1..]
        .find(')')
        .map(|x| x + p0 + 1)
        .ok_or_else(|| parse_err(line, "unterminated factor/offset"))?;
    let pair: Vec<&str> = tail[p0 + 1..p1].split(',').collect();
    if pair.len() != 2 {
        return Err(parse_err(line, "factor/offset must have two values"));
    }
    let factor = pair[0]
        .trim()
        .parse::<f64>()
        .map_err(|_| parse_err(line, "invalid factor"))?;
    let offset = pair[1]
        .trim()
        .parse::<f64>()
        .map_err(|_| parse_err(line, "invalid offset"))?;
    let b0 = tail
        .find('[')
        .ok_or_else(|| parse_err(line, "missing min/max"))?;
    let b1 = tail[b0 + 1..]
        .find(']')
        .map(|x| x + b0 + 1)
        .ok_or_else(|| parse_err(line, "unterminated min/max"))?;
    let bounds: Vec<&str> = tail[b0 + 1..b1].split('|').collect();
    if bounds.len() != 2 {
        return Err(parse_err(line, "min/max must have two values"));
    }
    let minimum = bounds[0]
        .trim()
        .parse::<f64>()
        .map_err(|_| parse_err(line, "invalid minimum"))?;
    let maximum = bounds[1]
        .trim()
        .parse::<f64>()
        .map_err(|_| parse_err(line, "invalid maximum"))?;
    if !factor.is_finite() || !offset.is_finite() || !minimum.is_finite() || !maximum.is_finite() {
        return Err(parse_err(
            line,
            "signal scaling and bounds must be finite numbers",
        ));
    }
    if minimum > maximum {
        return Err(parse_err(line, "signal minimum must not exceed maximum"));
    }
    let q0 = tail[b1 + 1..]
        .find('"')
        .map(|x| x + b1 + 1)
        .ok_or_else(|| parse_err(line, "missing unit"))?;
    let q1 = tail[q0 + 1..]
        .find('"')
        .map(|x| x + q0 + 1)
        .ok_or_else(|| parse_err(line, "unterminated unit"))?;
    let unit = tail[q0 + 1..q1].to_owned();
    let receivers = tail[q1 + 1..]
        .split_whitespace()
        .next()
        .unwrap_or("")
        .split(',')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();
    Ok(Signal {
        name,
        start_bit,
        bit_length,
        byte_order,
        signed: sign == b'-',
        factor,
        offset,
        minimum,
        maximum,
        unit,
        receivers,
        comment: None,
        values: BTreeMap::new(),
        multiplex,
    })
}
fn quoted(s: &str) -> Option<String> {
    let a = s.find('"')?;
    let b = s[a + 1..].find('"')?;
    Some(s[a + 1..a + 1 + b].to_owned())
}
fn parse_comment(line: &str, prefix: &str) -> Option<(u32, String)> {
    let r = line.strip_prefix(prefix)?;
    let mut p = r.split_whitespace();
    let id = p.next()?.parse().ok()?;
    Some((id, quoted(r)?))
}
fn parse_signal_comment(line: &str) -> Option<(u32, String, String)> {
    let r = line.strip_prefix("CM_ SG_ ")?;
    let mut p = r.split_whitespace();
    let id = p.next()?.parse().ok()?;
    let sig = p.next()?.to_owned();
    Some((id, sig, quoted(r)?))
}
fn parse_value_table(line: &str) -> Option<(u32, String, BTreeMap<i64, String>)> {
    let r = line.strip_prefix("VAL_ ")?;
    let semi = r.rfind(';')?;
    let mut p = r[..semi].split_whitespace();
    let id = p.next()?.parse().ok()?;
    let sig = p.next()?.to_owned();
    let rest = r[..semi].split_once(&sig)?.1;
    let mut vals = BTreeMap::new();
    let bytes = rest.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let start = i;
        if bytes[i] == b'-' {
            i += 1;
        }
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if start == i {
            break;
        }
        let n = rest[start..i].parse::<i64>().ok()?;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b'"' {
            break;
        }
        i += 1;
        let q = i;
        while i < bytes.len() && bytes[i] != b'"' {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        vals.insert(n, rest[q..i].to_owned());
        i += 1;
    }
    Some((id, sig, vals))
}
fn extract_raw(signal: &Signal, data: &[u8]) -> Result<i64, DbcError> {
    let len = signal.bit_length as usize;
    let mut raw = 0u64;
    for i in 0..len {
        let bit_index = match signal.byte_order {
            ByteOrder::LittleEndian => signal.start_bit as usize + i,
            ByteOrder::BigEndian => {
                let mut p = signal.start_bit as usize;
                for _ in 0..i {
                    p = if p % 8 == 0 { p + 15 } else { p - 1 };
                }
                p
            }
        };
        if bit_index >= data.len() * 8 {
            return Err(DbcError::SignalOutOfBounds {
                signal: signal.name.clone(),
            });
        }
        let bit = match signal.byte_order {
            ByteOrder::LittleEndian => (data[bit_index / 8] >> (bit_index % 8)) & 1,
            ByteOrder::BigEndian => (data[bit_index / 8] >> (7 - (bit_index % 8))) & 1,
        };
        match signal.byte_order {
            ByteOrder::LittleEndian => raw |= (bit as u64) << i,
            ByteOrder::BigEndian => raw = (raw << 1) | (bit as u64),
        }
    }
    let signed = if signal.signed && len < 64 && (raw & (1u64 << (len - 1))) != 0 {
        (raw as i128 - (1i128 << len)) as i64
    } else {
        raw as i64
    };
    Ok(signed)
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE:&str="VERSION \"1.0\"\nBO_ 256 Example: 8 ECU\n SG_ Speed : 0|16@1+ (0.1,0) [0|6553.5] \"km/h\" ECU\n SG_ Temp : 16|8@1- (1,-40) [-40|87] \"degC\" ECU\n SG_ State : 31|2@0+ (1,0) [0|3] \"\" ECU\n";
    #[test]
    fn rejects_zero_or_oversized_signal_bit_lengths_during_parse() {
        for length in ["0", "65"] {
            let input = format!(
                r#"BO_ 1 Example: 8 ECU
 SG_ Bad : 0|{length}@1+ (1,0) [0|1] "" ECU
"#
            );
            assert!(matches!(
                Database::parse("invalid", &input),
                Err(DbcError::Parse { .. })
            ));
        }
    }

    #[test]
    fn rejects_non_finite_signal_scaling_and_bounds() {
        for definition in [
            r#"1|8@1+ (NaN,0) [0|1] "" ECU"#,
            r#"1|8@1+ (1,inf) [0|1] "" ECU"#,
            r#"1|8@1+ (1,0) [0|inf] "" ECU"#,
        ] {
            let input = format!("BO_ 1 Example: 8 ECU\n SG_ Bad : {definition}\n");
            assert!(matches!(
                Database::parse("invalid", &input),
                Err(DbcError::Parse { .. })
            ));
        }
    }

    #[test]
    fn rejects_inverted_signal_physical_range() {
        let input = r#"BO_ 1 Example: 8 ECU
 SG_ Bad : 0|8@1+ (1,0) [10|1] "" ECU
"#;
        assert!(matches!(
            Database::parse("invalid", input),
            Err(DbcError::Parse { .. })
        ));
    }

    #[test]
    fn parses_and_decodes_little_endian_signed_and_motorola() {
        let db = Database::parse("sample", SAMPLE).unwrap();
        let d = db.decode(256, &[0xD2, 0x04, 0xFA, 0, 0, 0, 0, 0]).unwrap();
        assert_eq!(d.signals[0].raw, 1234);
        assert!((d.signals[0].physical - 123.4).abs() < 0.001);
        assert_eq!(d.signals[1].raw, -6);
        assert_eq!(d.signals[1].physical, -46.0);
        assert_eq!(d.signals[2].raw, 0);
    }
    #[test]
    fn rejects_physical_value_overflow_during_decode() {
        let input = r#"BO_ 1 Example: 1 ECU
 SG_ Extreme : 0|8@1+ (1e308,0) [0|1e308] "" ECU
"#;
        let db = Database::parse("extreme", input).unwrap();
        assert_eq!(
            db.decode(1, &[0xFF]),
            Err(DbcError::InvalidSignalScaling {
                signal: "Extreme".into()
            })
        );
    }

    #[test]
    fn rejects_payload_length_mismatch() {
        let db = Database::parse("sample", SAMPLE).unwrap();
        assert!(matches!(
            db.decode(256, &[0]),
            Err(DbcError::PayloadLength { .. })
        ));
    }
    #[test]
    fn handles_multiplexed_signals() {
        let s="BO_ 1 Mux: 2 ECU\n SG_ Mode M : 0|4@1+ (1,0) [0|15] \"\" ECU\n SG_ A m1 : 4|4@1+ (1,0) [0|15] \"\" ECU\n SG_ B m2 : 4|4@1+ (1,0) [0|15] \"\" ECU\n";
        let db = Database::parse("mux", s).unwrap();
        let d = db.decode(1, &[0x31, 0]).unwrap();
        assert_eq!(d.signals.len(), 1);
        assert_eq!(d.signals[0].name, "A");
    }
}
