#![forbid(unsafe_code)]

//! Stable, transport-neutral request/response boundary for OAE graphical clients.
//! This crate intentionally exposes only implemented, read-only operations.
//! It does not discover physical adapters or claim vehicle compatibility.

use oae_core::VehicleIdentity;
use oae_firmware::{diff_images, parse_intel_hex};
use oae_obd::{
    decode_coolant_temperature, decode_engine_rpm, decode_trouble_codes, decode_vehicle_speed,
    TroubleCode,
};
use oae_simulator::VirtualEcu;
use oae_uds::{UdsRequest, UdsResponse};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const API_VERSION: u16 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case")]
pub enum AppRequest {
    GetStatus,
    ValidateVin {
        vin: String,
    },
    InspectIntelHex {
        content: String,
    },
    CompareBinaryHex {
        before_hex: String,
        after_hex: String,
    },
    SimulateVirtualEcuVin,
    DecodeObdTroubleCodes {
        data_hex: String,
    },
    DecodeObdPid {
        pid: u8,
        data_hex: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum AppResponse {
    Status {
        api_version: u16,
        product: &'static str,
        mode: &'static str,
        physical_vci_available: bool,
        ecu_programming_available: bool,
    },
    VinValidation {
        valid_shape: bool,
        message: String,
    },
    IntelHexSummary {
        data_bytes: usize,
        first_address: Option<u32>,
        last_address: Option<u32>,
        start_address: Option<u32>,
    },
    BinaryComparison {
        before_bytes: usize,
        after_bytes: usize,
        differing_bytes: usize,
        changed_regions: Vec<ChangedRegion>,
    },
    VirtualEcuDemo {
        synthetic: bool,
        did: u16,
        payload: String,
        warning: &'static str,
    },
    ObdTroubleCodes {
        codes: Vec<String>,
    },
    ObdPidValue {
        pid: u8,
        name: String,
        value: String,
        unit: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChangedRegion {
    pub start: usize,
    pub end_exclusive: usize,
    pub before_hex: String,
    pub after_hex: String,
}

#[derive(Debug, Error)]
pub enum AppApiError {
    #[error("invalid request JSON: {0}")]
    InvalidJson(String),
    #[error("invalid hexadecimal byte string at character {index}")]
    InvalidHex { index: usize },
    #[error("input exceeds the {limit}-byte limit")]
    InputTooLarge { limit: usize },
    #[error("firmware parser rejected input: {0}")]
    Firmware(String),
    #[error("OBD-II decoder rejected input: {0}")]
    Diagnostic(String),
}

const MAX_TEXT_BYTES: usize = 20 * 1024 * 1024;
const MAX_BINARY_BYTES: usize = 4 * 1024 * 1024;

pub fn dispatch_json(input: &str) -> Result<String, AppApiError> {
    if input.len() > MAX_TEXT_BYTES {
        return Err(AppApiError::InputTooLarge {
            limit: MAX_TEXT_BYTES,
        });
    }
    let request: AppRequest =
        serde_json::from_str(input).map_err(|error| AppApiError::InvalidJson(error.to_string()))?;
    let response = dispatch(request)?;
    serde_json::to_string(&response).map_err(|error| AppApiError::InvalidJson(error.to_string()))
}

pub fn dispatch(request: AppRequest) -> Result<AppResponse, AppApiError> {
    match request {
        AppRequest::GetStatus => Ok(AppResponse::Status {
            api_version: API_VERSION,
            product: "OAE Platform",
            mode: "experimental_read_only",
            physical_vci_available: false,
            ecu_programming_available: false,
        }),
        AppRequest::ValidateVin { vin } => {
            let valid = VehicleIdentity::validate_vin(&vin).is_ok();
            Ok(AppResponse::VinValidation {
                valid_shape: valid,
                message: if valid {
                    "VIN shape is valid; this does not verify the vehicle identity or check digit."
                } else {
                    "VIN must be 17 uppercase ASCII letters/digits and must not contain I, O or Q."
                }
                .to_owned(),
            })
        }
        AppRequest::InspectIntelHex { content } => {
            if content.len() > MAX_TEXT_BYTES {
                return Err(AppApiError::InputTooLarge {
                    limit: MAX_TEXT_BYTES,
                });
            }
            let image = parse_intel_hex(&content)
                .map_err(|error| AppApiError::Firmware(error.to_string()))?;
            Ok(AppResponse::IntelHexSummary {
                data_bytes: image.data.len(),
                first_address: image.data.keys().next().copied(),
                last_address: image.data.keys().next_back().copied(),
                start_address: image.start_address,
            })
        }
        AppRequest::CompareBinaryHex {
            before_hex,
            after_hex,
        } => {
            let before = decode_hex(&before_hex)?;
            let after = decode_hex(&after_hex)?;
            let ranges = diff_images(&before, &after);
            let differing_bytes = ranges
                .iter()
                .map(|range| range.before.len().max(range.after.len()))
                .sum();
            let changed_regions = ranges
                .into_iter()
                .map(|range| ChangedRegion {
                    start: range.start,
                    end_exclusive: range.end,
                    before_hex: encode_hex(&range.before),
                    after_hex: encode_hex(&range.after),
                })
                .collect();
            Ok(AppResponse::BinaryComparison {
                before_bytes: before.len(),
                after_bytes: after.len(),
                differing_bytes,
                changed_regions,
            })
        }
        AppRequest::DecodeObdTroubleCodes { data_hex } => {
            let bytes = decode_hex(&data_hex)?;
            let codes = decode_trouble_codes(&bytes)
                .map_err(|error| AppApiError::Diagnostic(error.to_string()))?;
            Ok(AppResponse::ObdTroubleCodes {
                codes: codes.into_iter().map(|TroubleCode(code)| code).collect(),
            })
        }
        AppRequest::DecodeObdPid { pid, data_hex } => {
            let bytes = decode_hex(&data_hex)?;
            let (name, value, unit) = match pid {
                0x0C => (
                    "Engine speed",
                    decode_engine_rpm(&bytes)
                        .map_err(|error| AppApiError::Diagnostic(error.to_string()))?
                        .to_string(),
                    "rpm",
                ),
                0x0D => (
                    "Vehicle speed",
                    decode_vehicle_speed(&bytes)
                        .map_err(|error| AppApiError::Diagnostic(error.to_string()))?
                        .to_string(),
                    "km/h",
                ),
                0x05 => (
                    "Coolant temperature",
                    decode_coolant_temperature(&bytes)
                        .map_err(|error| AppApiError::Diagnostic(error.to_string()))?
                        .to_string(),
                    "°C",
                ),
                _ => {
                    return Err(AppApiError::Diagnostic(format!(
                        "unsupported standard OBD-II PID 0x{pid:02X}"
                    )))
                }
            };
            Ok(AppResponse::ObdPidValue {
                pid,
                name: name.to_owned(),
                value,
                unit: unit.to_owned(),
            })
        }
        AppRequest::SimulateVirtualEcuVin => {
            let mut ecu = VirtualEcu::default();
            let response = ecu.handle(&UdsRequest::ReadDataByIdentifier { did: 0xF190 });
            let payload = match response {
                UdsResponse::Positive {
                    service: 0x62,
                    payload,
                } if payload.len() >= 2 => String::from_utf8_lossy(&payload[2..]).into_owned(),
                other => {
                    return Err(AppApiError::Firmware(format!(
                        "unexpected virtual ECU response: {other:?}"
                    )))
                }
            };
            Ok(AppResponse::VirtualEcuDemo {
                synthetic: true,
                did: 0xF190,
                payload,
                warning: "SIMULATOR ONLY: not a real vehicle VIN and not a physical ECU response.",
            })
        }
    }
}

fn decode_hex(input: &str) -> Result<Vec<u8>, AppApiError> {
    if input.len() > MAX_BINARY_BYTES * 3 {
        return Err(AppApiError::InputTooLarge {
            limit: MAX_BINARY_BYTES,
        });
    }
    let compact: Vec<(usize, u8)> = input
        .bytes()
        .enumerate()
        .filter(|(_, byte)| !byte.is_ascii_whitespace() && *byte != b'_' && *byte != b'-')
        .collect();
    if compact.len() % 2 != 0 {
        return Err(AppApiError::InvalidHex { index: input.len() });
    }
    let mut output = Vec::with_capacity(compact.len() / 2);
    for pair in compact.chunks_exact(2) {
        let high = hex_nibble(pair[0].1).ok_or(AppApiError::InvalidHex { index: pair[0].0 })?;
        let low = hex_nibble(pair[1].1).ok_or(AppApiError::InvalidHex { index: pair[1].0 })?;
        output.push((high << 4) | low);
        if output.len() > MAX_BINARY_BYTES {
            return Err(AppApiError::InputTooLarge {
                limit: MAX_BINARY_BYTES,
            });
        }
    }
    Ok(output)
}

fn hex_nibble(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn encode_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0F) as usize] as char);
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_is_explicitly_read_only_and_reports_missing_hardware() {
        let result = dispatch(AppRequest::GetStatus).unwrap();
        assert_eq!(
            result,
            AppResponse::Status {
                api_version: 1,
                product: "OAE Platform",
                mode: "experimental_read_only",
                physical_vci_available: false,
                ecu_programming_available: false,
            }
        );
    }

    #[test]
    fn validates_vin_shape_without_claiming_identity() {
        let result = dispatch(AppRequest::ValidateVin {
            vin: "1HGCM82633A004352".into(),
        })
        .unwrap();
        assert!(matches!(
            result,
            AppResponse::VinValidation {
                valid_shape: true,
                ..
            }
        ));
    }

    #[test]
    fn reports_sparse_hex_address_range() {
        let result = dispatch(AppRequest::InspectIntelHex {
            content: ":10010000214601360121470136007EFE09D2190140\n:00000001FF".into(),
        })
        .unwrap();
        assert!(matches!(
            result,
            AppResponse::IntelHexSummary {
                data_bytes: 16,
                first_address: Some(0x100),
                last_address: Some(0x10f),
                ..
            }
        ));
    }

    #[test]
    fn compares_binary_hex_and_reports_changed_region() {
        let result = dispatch(AppRequest::CompareBinaryHex {
            before_hex: "01 02 03".into(),
            after_hex: "01 09 03 04".into(),
        })
        .unwrap();
        assert!(matches!(
            result,
            AppResponse::BinaryComparison {
                before_bytes: 3,
                after_bytes: 4,
                differing_bytes: 2,
                ..
            }
        ));
    }

    #[test]
    fn simulator_response_is_never_labelled_as_a_real_vin() {
        let result = dispatch(AppRequest::SimulateVirtualEcuVin).unwrap();
        assert!(matches!(
            result,
            AppResponse::VirtualEcuDemo {
                synthetic: true,
                ..
            }
        ));
    }

    #[test]
    fn decodes_standard_obd_trouble_codes_through_gui_api() {
        let result = dispatch(AppRequest::DecodeObdTroubleCodes {
            data_hex: "01 33".into(),
        })
        .unwrap();
        assert_eq!(
            result,
            AppResponse::ObdTroubleCodes {
                codes: vec!["P0133".to_owned()],
            }
        );
    }

    #[test]
    fn decodes_common_obd_pid_values_through_gui_api() {
        let result = dispatch(AppRequest::DecodeObdPid {
            pid: 0x0C,
            data_hex: "1A F8".into(),
        })
        .unwrap();
        assert_eq!(
            result,
            AppResponse::ObdPidValue {
                pid: 0x0C,
                name: "Engine speed".into(),
                value: "1726".into(),
                unit: "rpm".into(),
            }
        );
    }

    #[test]
    fn rejects_unknown_obd_pid_instead_of_guessing() {
        let result = dispatch(AppRequest::DecodeObdPid {
            pid: 0x99,
            data_hex: "00".into(),
        });
        assert!(matches!(result, Err(AppApiError::Diagnostic(_))));
    }

    #[test]
    fn rejects_malformed_hex() {
        assert!(matches!(
            dispatch(AppRequest::CompareBinaryHex {
                before_hex: "0G".into(),
                after_hex: "00".into(),
            }),
            Err(AppApiError::InvalidHex { .. })
        ));
    }

    #[test]
    fn json_boundary_round_trips() {
        let output = dispatch_json(r#"{"command":"get_status"}"#).unwrap();
        assert!(output.contains("\"api_version\":1"));
    }
}
