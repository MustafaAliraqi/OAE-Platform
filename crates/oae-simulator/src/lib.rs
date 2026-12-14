#![forbid(unsafe_code)]

//! Deterministic virtual ECU for development and tests; not an OEM ECU model.

use oae_uds::{UdsRequest, UdsResponse};

#[derive(Debug, Clone)]
pub struct VirtualEcu {
    vin: String,
    session: u8,
}

impl Default for VirtualEcu {
    fn default() -> Self {
        Self::new("1HGCM82633A004352")
    }
}

impl VirtualEcu {
    pub fn new(vin: impl Into<String>) -> Self {
        Self {
            vin: vin.into(),
            session: 0x01,
        }
    }

    pub fn handle(&mut self, request: &UdsRequest) -> UdsResponse {
        match request {
            UdsRequest::DiagnosticSessionControl { session } => {
                self.session = *session;
                UdsResponse::Positive {
                    service: 0x50,
                    payload: vec![*session, 0x00, 0x32, 0x01, 0xF4],
                }
            }
            UdsRequest::ReadDataByIdentifier { did: 0xF190 } => {
                let mut payload = vec![0xF1, 0x90];
                payload.extend_from_slice(self.vin.as_bytes());
                UdsResponse::Positive {
                    service: 0x62,
                    payload,
                }
            }
            UdsRequest::ReadDataByIdentifier { .. } => UdsResponse::Negative {
                request_service: 0x22,
                code: 0x31,
            },
            UdsRequest::ReadDtcInformation {
                sub_function: 0x01,
                status_mask: Some(_),
            } => UdsResponse::Positive {
                service: 0x59,
                // Synthetic fixture: all status bits reported available, zero DTCs.
                payload: vec![0x01, 0xFF, 0x01, 0x00, 0x00],
            },
            UdsRequest::ReadDtcInformation {
                sub_function: 0x02,
                status_mask: Some(_),
            } => UdsResponse::Positive {
                service: 0x59,
                // Synthetic fixture: no matching DTC records.
                payload: vec![0x02, 0xFF],
            },
            UdsRequest::ReadDtcInformation { .. } => UdsResponse::Negative {
                request_service: 0x19,
                code: 0x12,
            },
            UdsRequest::TesterPresent { .. } => UdsResponse::Positive {
                service: 0x7E,
                payload: vec![0x00],
            },
        }
    }

    pub fn current_session(&self) -> u8 {
        self.session
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_configured_vin() {
        let mut ecu = VirtualEcu::default();
        let response = ecu.handle(&UdsRequest::ReadDataByIdentifier { did: 0xF190 });
        assert_eq!(
            response,
            UdsResponse::Positive {
                service: 0x62,
                payload: [vec![0xF1, 0x90], b"1HGCM82633A004352".to_vec()].concat(),
            }
        );
    }


    #[test]
    fn echoes_supported_dtc_subfunction_in_simulated_response() {
        let mut ecu = VirtualEcu::default();
        let response = ecu.handle(&UdsRequest::ReadDtcInformation {
            sub_function: 0x01,
            status_mask: Some(0xFF),
        });
        assert_eq!(
            response,
            UdsResponse::Positive {
                service: 0x59,
                payload: vec![0x01, 0xFF, 0x01, 0x00, 0x00],
            }
        );
    }

    #[test]
    fn rejects_unsupported_dtc_subfunction_in_simulator() {
        let mut ecu = VirtualEcu::default();
        assert_eq!(
            ecu.handle(&UdsRequest::ReadDtcInformation {
                sub_function: 0x04,
                status_mask: None,
            }),
            UdsResponse::Negative {
                request_service: 0x19,
                code: 0x12,
            }
        );
    }

    #[test]
    fn tracks_diagnostic_session() {
        let mut ecu = VirtualEcu::default();
        ecu.handle(&UdsRequest::DiagnosticSessionControl { session: 0x03 });
        assert_eq!(ecu.current_session(), 0x03);
    }
}
