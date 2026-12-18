#![forbid(unsafe_code)]

//! Stable, transport-neutral request/response boundary for OAE graphical clients.
//! This crate intentionally exposes only implemented, read-only operations.
//! It does not discover physical adapters or claim vehicle compatibility.

use oae_core::{DeviceId, DeviceInfo, VehicleIdentity};
use oae_firmware::{diff_images_bounded, parse_intel_hex};
use oae_obd::{
    decode_coolant_temperature, decode_engine_rpm, decode_trouble_codes, decode_vehicle_speed,
    ObdMode, ObdRequest, ObdTransport, TroubleCode,
};
use oae_simulator::VirtualEcu;
use oae_uds::{UdsRequest, UdsResponse};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::Duration;
use thiserror::Error;

pub const API_VERSION: u16 = 1;

static KNOWLEDGE_STORE: OnceLock<Result<Mutex<oae_knowledge::KnowledgeStore>, String>> =
    OnceLock::new();

static DBC_CACHE: OnceLock<Mutex<HashMap<&'static str, Result<oae_dbc::Database, String>>>> =
    OnceLock::new();

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case")]
pub enum AppRequest {
    GetKnowledgeStatus,
    ListObdAdapters,
    ReadObdPid {
        port_name: String,
        baud_rate: u32,
        pid: u8,
        timeout_ms: u64,
    },
    ListCanAdapters,
    ReadCanFrame {
        interface_name: String,
        nominal_bitrate: u32,
        timeout_ms: u64,
    },
    ListCanDatabases,
    DecodeCanFrame {
        database_id: String,
        frame_id: u32,
        data_hex: String,
    },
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

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum AppResponse {
    ObdAdapterCatalog {
        devices: Vec<DeviceInfo>,
    },
    ObdPidRead {
        pid: u8,
        raw_data: Vec<u8>,
        value: Option<f64>,
        unit: Option<String>,
        obdb_signals: Vec<oae_obdb::DecodedSignal>,
    },
    KnowledgeStatus {
        schema_version: i64,
        table_count: u32,
        source_artifact_count: u64,
        evidence_event_count: u64,
    },
    CanAdapterCatalog {
        devices: Vec<DeviceInfo>,
    },
    CanFrameRead {
        frame: oae_can::CanFrame,
    },
    CanDatabaseCatalog {
        databases: Vec<CanDatabaseInfo>,
    },
    CanFrameDecoded {
        frame: oae_dbc::DecodedFrame,
    },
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
        truncated_regions: bool,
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
pub struct CanDatabaseInfo {
    pub id: String,
    pub filename: String,
    pub source: &'static str,
    pub license: &'static str,
    pub revision: &'static str,
    pub scope_warning: &'static str,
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
const MAX_CHANGED_REGIONS: usize = 4096;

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
        AppRequest::ListCanAdapters => {
            use oae_transport::CanAdapter;
            let adapter = oae_socketcan::SocketCanAdapter;
            let devices = adapter.discover().map_err(|error| AppApiError::Diagnostic(error.to_string()))?;
            Ok(AppResponse::CanAdapterCatalog { devices })
        }
        AppRequest::ReadCanFrame { interface_name, nominal_bitrate, timeout_ms } => {
            use oae_transport::{CanAdapter, CanChannelConfig};
            if !(50..=30_000).contains(&timeout_ms) {
                return Err(AppApiError::Diagnostic("CAN receive timeout must be between 50 and 30000 ms".into()));
            }
            let mut adapter = oae_socketcan::SocketCanAdapter;
            let config = CanChannelConfig { nominal_bitrate, data_bitrate: None, can_fd: false, listen_only: true };
            let mut channel = adapter.connect(&DeviceId(interface_name), &config)
                .map_err(|error| AppApiError::Diagnostic(error.to_string()))?;
            let frame = channel.receive(Duration::from_millis(timeout_ms))
                .map_err(|error| AppApiError::Diagnostic(error.to_string()))?
                .ok_or_else(|| AppApiError::Diagnostic("CAN receive timed out".into()))?;
            channel.close().map_err(|error| AppApiError::Diagnostic(error.to_string()))?;
            Ok(AppResponse::CanFrameRead { frame })
        }
        AppRequest::ListObdAdapters => {
            let adapter = oae_elm327::Elm327Adapter::default();
            let devices = adapter.discover().map_err(|error| AppApiError::Diagnostic(error.to_string()))?;
            Ok(AppResponse::ObdAdapterCatalog { devices })
        }
        AppRequest::ReadObdPid { port_name, baud_rate, pid, timeout_ms } => {
            if !(100..=30_000).contains(&timeout_ms) {
                return Err(AppApiError::Diagnostic("OBD timeout must be between 100 and 30000 ms".into()));
            }
            let adapter = oae_elm327::Elm327Adapter::with_baud_rate(baud_rate)
                .map_err(|error| AppApiError::Diagnostic(error.to_string()))?;
            let mut channel = adapter.connect(&port_name)
                .map_err(|error| AppApiError::Diagnostic(error.to_string()))?;
            let request = ObdRequest { mode: ObdMode::CurrentData, pid: Some(pid) };
            let response = channel.transact(&request, Duration::from_millis(timeout_ms))
                .map_err(|error| AppApiError::Diagnostic(error.to_string()))?;
            let (value, unit) = match pid {
                0x0C => (Some(oae_obd::decode_engine_rpm(&response.data).map_err(|e| AppApiError::Diagnostic(e.to_string()))? as f64), Some("rpm".to_owned())),
                0x0D => (Some(oae_obd::decode_vehicle_speed(&response.data).map_err(|e| AppApiError::Diagnostic(e.to_string()))? as f64), Some("km/h".to_owned())),
                0x05 => (Some(oae_obd::decode_coolant_temperature(&response.data).map_err(|e| AppApiError::Diagnostic(e.to_string()))? as f64), Some("°C".to_owned())),
                _ => (None, None),
            };
            let obdb_signals = if let Some(path) = std::env::var_os("OAE_OBDB_SAEJ1979_PATH") {
                let catalog = oae_obdb::ObdbCatalog::load_from_path(path)
                    .map_err(|error| AppApiError::Diagnostic(error.to_string()))?;
                match catalog.decode_pid(0x01, pid, &response.data) {
                    Ok(signals) => signals,
                    Err(oae_obdb::ObdbError::CommandNotFound { .. }) => Vec::new(),
                    Err(error) => return Err(AppApiError::Diagnostic(error.to_string())),
                }
            } else {
                Vec::new()
            };
            Ok(AppResponse::ObdPidRead { pid, raw_data: response.data, value, unit, obdb_signals })
        }
        AppRequest::GetKnowledgeStatus => {
            let store = knowledge_store()?;
            Ok(AppResponse::KnowledgeStatus {
                schema_version: store.schema_version().map_err(|e| AppApiError::Diagnostic(e.to_string()))?,
                table_count: store.table_count().map_err(|e| AppApiError::Diagnostic(e.to_string()))?,
                source_artifact_count: store.source_artifact_count().map_err(|e| AppApiError::Diagnostic(e.to_string()))?,
                evidence_event_count: store.evidence_event_count().map_err(|e| AppApiError::Diagnostic(e.to_string()))?,
            })
        }
        AppRequest::ListCanDatabases => Ok(AppResponse::CanDatabaseCatalog {
            databases: oae_dbc::catalog::DATABASES.iter().map(|db| CanDatabaseInfo {
                id: db.id.to_owned(), filename: db.filename.to_owned(),
                source: "commaai/opendbc", license: "MIT",
                revision: "8ce7a970bc461da138aa5e54239afcfd02d5b4ca",
                scope_warning: "DBC CAN message/signal definitions only; not ECU part numbers, diagnostics, firmware or programming support.",
            }).collect()
        }),
        AppRequest::DecodeCanFrame { database_id, frame_id, data_hex } => {
            let asset = oae_dbc::catalog::find(&database_id)
                .ok_or_else(|| AppApiError::Diagnostic(format!("unknown DBC database: {database_id}")))?;
            let bytes = decode_hex(&data_hex)?;
            if bytes.len() > 64 { return Err(AppApiError::InputTooLarge { limit: 64 }); }
            let db = cached_dbc(asset.id, asset.content).map_err(AppApiError::Diagnostic)?;
            let frame = db.decode(frame_id, &bytes)
                .map_err(|e| AppApiError::Diagnostic(e.to_string()))?;
            Ok(AppResponse::CanFrameDecoded { frame })
        }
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
            let diff = diff_images_bounded(&before, &after, MAX_CHANGED_REGIONS);
            let changed_regions = diff
                .ranges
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
                differing_bytes: diff.differing_bytes,
                changed_regions,
                truncated_regions: diff.truncated_regions,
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

fn knowledge_store() -> Result<MutexGuard<'static, oae_knowledge::KnowledgeStore>, AppApiError> {
    let initialized = KNOWLEDGE_STORE.get_or_init(|| {
        let directory = std::env::var_os("OAE_DATA_DIR")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("XDG_DATA_HOME").map(|p| PathBuf::from(p).join("oae-platform"))
            })
            .or_else(|| {
                std::env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/share/oae-platform"))
            })
            .unwrap_or_else(|| PathBuf::from(".oae-platform"));
        std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
        let store =
            oae_knowledge::KnowledgeStore::open(directory.join("automotive-knowledge.sqlite3"))
                .map_err(|error| error.to_string())?;
        store
            .seed_open_dbc_sources()
            .map_err(|error| error.to_string())?;
        Ok(Mutex::new(store))
    });
    let mutex = initialized
        .as_ref()
        .map_err(|error| AppApiError::Diagnostic(error.clone()))?;
    mutex
        .lock()
        .map_err(|_| AppApiError::Diagnostic("knowledge database lock is poisoned".into()))
}
fn cached_dbc(id: &'static str, content: &'static str) -> Result<oae_dbc::Database, String> {
    let cache = DBC_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut entries = cache
        .lock()
        .map_err(|_| "DBC cache lock is poisoned".to_owned())?;
    if let Some(parsed) = entries.get(id) {
        return parsed.clone();
    }
    let parsed = oae_dbc::Database::parse(id, content).map_err(|error| error.to_string());
    entries.insert(id, parsed.clone());
    parsed
}
fn decode_hex(input: &str) -> Result<Vec<u8>, AppApiError> {
    if input.len() > MAX_BINARY_BYTES * 3 {
        return Err(AppApiError::InputTooLarge {
            limit: MAX_BINARY_BYTES,
        });
    }

    let mut output = Vec::with_capacity((input.len() / 2).min(MAX_BINARY_BYTES));
    let mut high_nibble: Option<u8> = None;
    for (index, byte) in input.bytes().enumerate() {
        if byte.is_ascii_whitespace() || byte == b'_' || byte == b'-' {
            continue;
        }
        let nibble = hex_nibble(byte).ok_or(AppApiError::InvalidHex { index })?;
        if let Some(high) = high_nibble.take() {
            if output.len() >= MAX_BINARY_BYTES {
                return Err(AppApiError::InputTooLarge {
                    limit: MAX_BINARY_BYTES,
                });
            }
            output.push((high << 4) | nibble);
        } else {
            high_nibble = Some(nibble);
        }
    }

    if high_nibble.is_some() {
        return Err(AppApiError::InvalidHex { index: input.len() });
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
    fn lists_the_pinned_open_dbc_catalog() {
        let result = dispatch(AppRequest::ListCanDatabases).unwrap();
        match result {
            AppResponse::CanDatabaseCatalog { databases } => {
                assert_eq!(databases.len(), 58);
                assert!(databases.iter().any(|db| db.id == "byd_atto3"));
                assert!(databases.iter().all(|db| db.license == "MIT"));
            }
            other => panic!("unexpected response: {other:?}"),
        }
    }

    #[test]
    fn parses_every_embedded_upstream_dbc_database() {
        for asset in oae_dbc::catalog::DATABASES {
            let db = oae_dbc::Database::parse(asset.id, asset.content)
                .unwrap_or_else(|error| panic!("{}: {error}", asset.filename));
            assert!(
                !db.messages.is_empty(),
                "{} has no messages",
                asset.filename
            );
        }
    }

    #[test]
    fn decodes_real_byd_atto3_wheel_speed_frame_from_pinned_dbc() {
        let result = dispatch(AppRequest::DecodeCanFrame {
            database_id: "byd_atto3".into(),
            frame_id: 290,
            data_hex: "E803D007B80BA00F".into(),
        })
        .unwrap();
        match result {
            AppResponse::CanFrameDecoded { frame } => {
                assert_eq!(frame.message_name, "WHEEL_SPEED");
                assert_eq!(frame.signals.len(), 4);
                assert_eq!(frame.signals[0].name, "WHEELSPEED_FL");
                assert!((frame.signals[0].physical - 100.0).abs() < 0.001);
            }
            other => panic!("unexpected response: {other:?}"),
        }
    }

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
    fn caps_binary_diff_regions_without_under_counting_changed_bytes() {
        let before_hex = "00".repeat(8193);
        let after_hex: String = (0..8193)
            .map(|index| if index % 2 == 0 { "01" } else { "00" })
            .collect();
        let result = dispatch(AppRequest::CompareBinaryHex {
            before_hex,
            after_hex,
        })
        .unwrap();
        assert!(matches!(
            result,
            AppResponse::BinaryComparison {
                differing_bytes: 4097,
                truncated_regions: true,
                changed_regions,
                ..
            } if changed_regions.len() == MAX_CHANGED_REGIONS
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
    fn enforces_binary_size_limit_during_streaming_hex_decode() {
        let input = "00".repeat(MAX_BINARY_BYTES + 1);
        assert!(matches!(
            decode_hex(&input),
            Err(AppApiError::InputTooLarge {
                limit: MAX_BINARY_BYTES
            })
        ));
    }

    #[test]
    fn decodes_hex_separators_without_building_an_intermediate_buffer() {
        assert_eq!(decode_hex("01 02_03-04").unwrap(), vec![1, 2, 3, 4]);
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
