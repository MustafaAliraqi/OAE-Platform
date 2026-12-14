#![forbid(unsafe_code)]

//! Legislated OBD-II request/response primitives and common PID decoders.
//! This crate does not infer OEM-specific diagnostic meanings.

use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObdMode {
    CurrentData,
    StoredTroubleCodes,
    PendingTroubleCodes,
    PermanentTroubleCodes,
}

impl ObdMode {
    pub fn request_service(self) -> u8 {
        match self {
            Self::CurrentData => 0x01,
            Self::StoredTroubleCodes => 0x03,
            Self::PendingTroubleCodes => 0x07,
            Self::PermanentTroubleCodes => 0x0A,
        }
    }

    pub fn positive_service(self) -> u8 {
        self.request_service() + 0x40
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObdRequest {
    pub mode: ObdMode,
    pub pid: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObdResponse {
    pub service: u8,
    pub pid: Option<u8>,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TroubleCode(pub String);

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ObdError {
    #[error("PID is required for this OBD mode")]
    MissingPid,
    #[error("PID is not valid for a trouble-code mode")]
    UnexpectedPid,
    #[error("OBD response is empty")]
    EmptyResponse,
    #[error("OBD response is shorter than required for its mode")]
    TruncatedResponse,
    #[error("unexpected OBD response service: expected 0x{expected:02X}, got 0x{actual:02X}")]
    UnexpectedService { expected: u8, actual: u8 },
    #[error("invalid trouble-code bytes")]
    InvalidTroubleCode,
    #[error("OBD response PID mismatch: expected 0x{expected:02X}, got 0x{actual:02X}")]
    UnexpectedResponsePid { expected: u8, actual: u8 },
    #[error("PID 0x{pid:02X} data length mismatch: expected {expected} bytes, got {actual}")]
    InvalidPidDataLength { pid: u8, expected: usize, actual: usize },
    #[error("supported-PID bitmap base must be a multiple of 0x20 within 0x00..=0xE0")]
    InvalidSupportedPidBase,
    #[error("supported-PID bitmap must contain exactly four data bytes")]
    InvalidSupportedPidBitmapLength,
}

impl ObdRequest {
    pub fn encode(&self) -> Result<Vec<u8>, ObdError> {
        match (self.mode, self.pid) {
            (ObdMode::CurrentData, Some(pid)) => Ok(vec![0x01, pid]),
            (ObdMode::CurrentData, None) => Err(ObdError::MissingPid),
            (ObdMode::StoredTroubleCodes, None) => Ok(vec![0x03]),
            (ObdMode::PendingTroubleCodes, None) => Ok(vec![0x07]),
            (ObdMode::PermanentTroubleCodes, None) => Ok(vec![0x0A]),
            (_, Some(_)) => Err(ObdError::UnexpectedPid),
        }
    }
}

impl ObdResponse {
    pub fn decode_for_request(request: &ObdRequest, bytes: &[u8]) -> Result<Self, ObdError> {
        let response = Self::decode(request.mode, bytes)?;
        if let (Some(expected), Some(actual)) = (request.pid, response.pid) {
            if expected != actual {
                return Err(ObdError::UnexpectedResponsePid { expected, actual });
            }
        }
        Ok(response)
    }

    pub fn decode(mode: ObdMode, bytes: &[u8]) -> Result<Self, ObdError> {
        let Some(&service) = bytes.first() else {
            return Err(ObdError::EmptyResponse);
        };
        if service != mode.positive_service() {
            return Err(ObdError::UnexpectedService {
                expected: mode.positive_service(),
                actual: service,
            });
        }

        if mode == ObdMode::CurrentData {
            if bytes.len() < 2 {
                return Err(ObdError::TruncatedResponse);
            }
            Ok(Self {
                service,
                pid: Some(bytes[1]),
                data: bytes[2..].to_vec(),
            })
        } else {
            Ok(Self {
                service,
                pid: None,
                data: bytes[1..].to_vec(),
            })
        }
    }
}

/// Decode the standardized two-byte OBD DTC representation (for example P0133).
pub fn decode_trouble_codes(bytes: &[u8]) -> Result<Vec<TroubleCode>, ObdError> {
    if bytes.len() % 2 != 0 {
        return Err(ObdError::InvalidTroubleCode);
    }

    let mut codes = Vec::new();
    for pair in bytes.chunks_exact(2) {
        let first = pair[0];
        let second = pair[1];
        if first == 0 && second == 0 {
            continue;
        }
        let prefix = match first >> 6 {
            0 => 'P',
            1 => 'C',
            2 => 'B',
            _ => 'U',
        };
        let digit_one = (first >> 4) & 0x03;
        let digit_two = first & 0x0F;
        let digit_three = second >> 4;
        let digit_four = second & 0x0F;
        codes.push(TroubleCode(format!(
            "{prefix}{digit_one:X}{digit_two:X}{digit_three:X}{digit_four:X}"
        )));
    }
    Ok(codes)
}

/// Decode the four-byte Mode 01 supported-PID bitmap for base PID 0x00,
/// 0x20, ..., 0xE0. Bit 7 of byte A represents base+1; bit 0 of byte D
/// represents base+32. The next bitmap PID is included when its bit is set.
pub fn decode_supported_pids(base_pid: u8, data: &[u8]) -> Result<Vec<u8>, ObdError> {
    if base_pid > 0xE0 || base_pid % 0x20 != 0 {
        return Err(ObdError::InvalidSupportedPidBase);
    }
    if data.len() != 4 {
        return Err(ObdError::InvalidSupportedPidBitmapLength);
    }

    let mut supported = Vec::new();
    for (byte_index, byte) in data.iter().enumerate() {
        for bit_index in 0..8 {
            if byte & (1 << (7 - bit_index)) != 0 {
                let pid = u16::from(base_pid) + (byte_index * 8 + bit_index + 1) as u16;
                if pid <= u16::from(u8::MAX) {
                    supported.push(pid as u8);
                }
            }
        }
    }
    Ok(supported)
}

/// PID 0x0C: engine speed in RPM = ((A * 256) + B) / 4.
pub fn decode_engine_rpm(data: &[u8]) -> Result<f32, ObdError> {
    if data.len() != 2 {
        return Err(ObdError::InvalidPidDataLength {
            pid: 0x0C,
            expected: 2,
            actual: data.len(),
        });
    }
    let raw = u16::from_be_bytes([data[0], data[1]]);
    Ok(raw as f32 / 4.0)
}

/// PID 0x0D: vehicle speed in km/h.
pub fn decode_vehicle_speed(data: &[u8]) -> Result<u8, ObdError> {
    if data.len() != 1 {
        return Err(ObdError::InvalidPidDataLength {
            pid: 0x0D,
            expected: 1,
            actual: data.len(),
        });
    }
    Ok(data[0])
}

/// PID 0x05: engine coolant temperature in degrees Celsius = A - 40.
pub fn decode_coolant_temperature(data: &[u8]) -> Result<i16, ObdError> {
    if data.len() != 1 {
        return Err(ObdError::InvalidPidDataLength {
            pid: 0x05,
            expected: 1,
            actual: data.len(),
        });
    }
    Ok(data[0] as i16 - 40)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_mode_one_pid_request() {
        assert_eq!(
            ObdRequest {
                mode: ObdMode::CurrentData,
                pid: Some(0x0C)
            }
            .encode()
            .unwrap(),
            vec![0x01, 0x0C]
        );
    }

    #[test]
    fn encodes_stored_dtc_request() {
        assert_eq!(
            ObdRequest {
                mode: ObdMode::StoredTroubleCodes,
                pid: None
            }
            .encode()
            .unwrap(),
            vec![0x03]
        );
    }

    #[test]
    fn decodes_standard_trouble_code() {
        assert_eq!(
            decode_trouble_codes(&[0x01, 0x33]).unwrap(),
            vec![TroubleCode("P0133".into())]
        );
    }

    #[test]
    fn decodes_common_pids() {
        assert_eq!(decode_engine_rpm(&[0x1A, 0xF8]).unwrap(), 1726.0);
        assert_eq!(decode_vehicle_speed(&[88]).unwrap(), 88);
        assert_eq!(decode_coolant_temperature(&[90]).unwrap(), 50);
    }

    #[test]
    fn rejects_response_for_a_different_pid() {
        let request = ObdRequest {
            mode: ObdMode::CurrentData,
            pid: Some(0x0C),
        };
        assert_eq!(
            ObdResponse::decode_for_request(&request, &[0x41, 0x0D, 88]),
            Err(ObdError::UnexpectedResponsePid {
                expected: 0x0C,
                actual: 0x0D,
            })
        );
    }


    #[test]
    fn decodes_supported_pid_bitmap_in_most_significant_bit_order() {
        assert_eq!(
            decode_supported_pids(0x00, &[0x80, 0x01, 0x00, 0x01]).unwrap(),
            vec![0x01, 0x10, 0x20]
        );
    }

    #[test]
    fn rejects_invalid_supported_pid_bitmap_inputs() {
        assert_eq!(
            decode_supported_pids(0x01, &[0, 0, 0, 0]),
            Err(ObdError::InvalidSupportedPidBase)
        );
        assert_eq!(
            decode_supported_pids(0x00, &[0, 0, 0]),
            Err(ObdError::InvalidSupportedPidBitmapLength)
        );
    }

    #[test]
    fn rejects_short_and_overlong_standard_pid_data() {
        assert_eq!(
            decode_engine_rpm(&[0x10]),
            Err(ObdError::InvalidPidDataLength {
                pid: 0x0C,
                expected: 2,
                actual: 1,
            })
        );
        assert_eq!(
            decode_vehicle_speed(&[80, 81]),
            Err(ObdError::InvalidPidDataLength {
                pid: 0x0D,
                expected: 1,
                actual: 2,
            })
        );
        assert_eq!(
            decode_coolant_temperature(&[]),
            Err(ObdError::InvalidPidDataLength {
                pid: 0x05,
                expected: 1,
                actual: 0,
            })
        );
    }

    #[test]
    fn rejects_wrong_response_mode() {
        assert_eq!(
            ObdResponse::decode(ObdMode::CurrentData, &[0x43]),
            Err(ObdError::UnexpectedService {
                expected: 0x41,
                actual: 0x43
            })
        );
    }
}
