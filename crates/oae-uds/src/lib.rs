#![forbid(unsafe_code)]

//! Transport-independent UDS request/response primitives (ISO 14229).
//! This is not a complete diagnostic stack: timing, ISO-TP and OEM behavior are separate.

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UdsRequest {
    DiagnosticSessionControl {
        session: u8,
    },
    ReadDataByIdentifier {
        did: u16,
    },
    ReadDtcInformation {
        sub_function: u8,
        status_mask: Option<u8>,
    },
    TesterPresent {
        suppress_positive_response: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UdsResponse {
    Positive { service: u8, payload: Vec<u8> },
    Negative { request_service: u8, code: u8 },
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum UdsError {
    #[error("empty UDS payload")]
    EmptyPayload,
    #[error("malformed negative response")]
    MalformedNegativeResponse,
    #[error("unexpected positive response service: expected 0x{expected:02X}, got 0x{actual:02X}")]
    UnexpectedService { expected: u8, actual: u8 },
    #[error("negative response refers to service 0x{actual:02X}, expected 0x{expected:02X}")]
    UnexpectedNegativeService { expected: u8, actual: u8 },
    #[error("ReadDTCInformation subfunction 0x{sub_function:02X} is not implemented by this request builder")]
    UnsupportedDtcSubFunction { sub_function: u8 },
    #[error("ReadDTCInformation subfunction 0x{sub_function:02X} requires a status mask")]
    MissingDtcStatusMask { sub_function: u8 },
}

impl UdsRequest {
    pub fn encode(&self) -> Result<Vec<u8>, UdsError> {
        match self {
            Self::DiagnosticSessionControl { session } => Ok(vec![0x10, *session]),
            Self::ReadDataByIdentifier { did } => {
                Ok(vec![0x22, (did >> 8) as u8, *did as u8])
            }
            Self::ReadDtcInformation {
                sub_function,
                status_mask,
            } => {
                match (*sub_function, status_mask) {
                    (0x01 | 0x02, Some(mask)) => Ok(vec![0x19, *sub_function, *mask]),
                    (0x01 | 0x02, None) => Err(UdsError::MissingDtcStatusMask {
                        sub_function: *sub_function,
                    }),
                    _ => Err(UdsError::UnsupportedDtcSubFunction {
                        sub_function: *sub_function,
                    }),
                }
            }
            Self::TesterPresent {
                suppress_positive_response,
            } => {
                Ok(vec![
                    0x3E,
                    if *suppress_positive_response {
                        0x80
                    } else {
                        0x00
                    },
                ])
            }
        }
    }

    pub fn service_id(&self) -> u8 {
        match self {
            Self::DiagnosticSessionControl { .. } => 0x10,
            Self::ReadDataByIdentifier { .. } => 0x22,
            Self::ReadDtcInformation { .. } => 0x19,
            Self::TesterPresent { .. } => 0x3E,
        }
    }

    pub fn expected_positive_service(&self) -> u8 {
        self.service_id() + 0x40
    }
}

impl UdsResponse {
    pub fn decode(bytes: &[u8]) -> Result<Self, UdsError> {
        let Some(&service) = bytes.first() else {
            return Err(UdsError::EmptyPayload);
        };
        if service == 0x7F {
            if bytes.len() < 3 {
                return Err(UdsError::MalformedNegativeResponse);
            }
            return Ok(Self::Negative {
                request_service: bytes[1],
                code: bytes[2],
            });
        }
        Ok(Self::Positive {
            service,
            payload: bytes[1..].to_vec(),
        })
    }

    pub fn ensure_for(request: &UdsRequest, response: Self) -> Result<Self, UdsError> {
        match response {
            Self::Positive { service, .. } if service != request.expected_positive_service() => {
                Err(UdsError::UnexpectedService {
                    expected: request.expected_positive_service(),
                    actual: service,
                })
            }
            Self::Negative {
                request_service, ..
            } if request_service != request.service_id() => {
                Err(UdsError::UnexpectedNegativeService {
                    expected: request.service_id(),
                    actual: request_service,
                })
            }
            other => Ok(other),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_read_did() {
        assert_eq!(
            UdsRequest::ReadDataByIdentifier { did: 0xF190 }.encode().unwrap(),
            vec![0x22, 0xF1, 0x90]
        );
    }


    #[test]
    fn encodes_supported_dtc_status_subfunctions() {
        assert_eq!(
            UdsRequest::ReadDtcInformation {
                sub_function: 0x02,
                status_mask: Some(0x08),
            }
            .encode(),
            Ok(vec![0x19, 0x02, 0x08])
        );
    }

    #[test]
    fn rejects_dtc_subfunction_without_required_status_mask() {
        assert_eq!(
            UdsRequest::ReadDtcInformation {
                sub_function: 0x01,
                status_mask: None,
            }
            .encode(),
            Err(UdsError::MissingDtcStatusMask { sub_function: 0x01 })
        );
    }

    #[test]
    fn rejects_unimplemented_dtc_subfunction() {
        assert_eq!(
            UdsRequest::ReadDtcInformation {
                sub_function: 0x04,
                status_mask: None,
            }
            .encode(),
            Err(UdsError::UnsupportedDtcSubFunction { sub_function: 0x04 })
        );
    }

    #[test]
    fn decodes_negative_response() {
        assert_eq!(
            UdsResponse::decode(&[0x7F, 0x22, 0x31]).unwrap(),
            UdsResponse::Negative {
                request_service: 0x22,
                code: 0x31
            }
        );
    }

    #[test]
    fn rejects_truncated_negative_response() {
        assert_eq!(
            UdsResponse::decode(&[0x7F, 0x22]),
            Err(UdsError::MalformedNegativeResponse)
        );
    }

    #[test]
    fn rejects_negative_response_for_another_service() {
        let request = UdsRequest::ReadDataByIdentifier { did: 0xF190 };
        let response = UdsResponse::Negative {
            request_service: 0x19,
            code: 0x31,
        };
        assert_eq!(
            UdsResponse::ensure_for(&request, response),
            Err(UdsError::UnexpectedNegativeService {
                expected: 0x22,
                actual: 0x19
            })
        );
    }
}
