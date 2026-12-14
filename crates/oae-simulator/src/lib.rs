#![forbid(unsafe_code)]

//! Deterministic virtual ECU for development and tests; not an OEM ECU model.

use oae_uds::{UdsChannel, UdsError, UdsRequest, UdsResponse};
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct VirtualEcu {
    vin: String,
    session: u8,
}

impl Default for VirtualEcu {
    fn default() -> Self {
        Self::new("00000000000000000")
    }
}

impl VirtualEcu {
    /// Use a caller-supplied 17-byte VIN-shaped test payload. This does not
    /// verify the VIN check digit, manufacturer assignment or vehicle identity.
    pub fn new(vin: impl Into<String>) -> Self {
        Self {
            vin: vin.into(),
            session: 0x01,
        }
    }

    pub fn handle(&mut self, request: &UdsRequest) -> UdsResponse {
        match request {
            UdsRequest::DiagnosticSessionControl { session } => {
                self.session = *session & 0x7F;
                UdsResponse::Positive {
                    service: 0x50,
                    payload: vec![*session & 0x7F, 0x00, 0x32, 0x01, 0xF4],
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

#[derive(Debug, thiserror::Error)]
pub enum VirtualEcuNodeError {
    #[error("virtual ECU payload channel failed: {0}")]
    Channel(String),
    #[error(transparent)]
    Codec(#[from] UdsError),
}

/// One-request-at-a-time UDS server over a complete-payload channel.
/// A channel can be an ISO-TP adapter; this node is a synthetic ECU fixture,
/// not a model of any OEM implementation.
pub struct VirtualEcuNode<C> {
    channel: C,
    ecu: VirtualEcu,
}

impl<C: UdsChannel> VirtualEcuNode<C> {
    pub fn new(channel: C) -> Self {
        Self::with_ecu(channel, VirtualEcu::default())
    }

    pub fn with_ecu(channel: C, ecu: VirtualEcu) -> Self {
        Self { channel, ecu }
    }

    pub fn ecu(&self) -> &VirtualEcu {
        &self.ecu
    }

    pub fn channel(&self) -> &C {
        &self.channel
    }

    pub fn into_inner(self) -> C {
        self.channel
    }

    /// Serve one complete UDS request. Returns false when no request arrived
    /// before timeout; suppressed TesterPresent requests produce no response.
    pub fn serve_once(&mut self, timeout: Duration) -> Result<bool, VirtualEcuNodeError> {
        let Some(payload) = self
            .channel
            .receive(timeout)
            .map_err(VirtualEcuNodeError::Channel)?
        else {
            return Ok(false);
        };

        let request = match UdsRequest::decode(&payload) {
            Ok(request) => request,
            Err(UdsError::UnsupportedService { service }) => {
                let response = UdsResponse::Negative {
                    request_service: service,
                    code: 0x11,
                };
                self.channel
                    .send(&response.encode())
                    .map_err(VirtualEcuNodeError::Channel)?;
                return Ok(true);
            }
            Err(UdsError::UnsupportedDtcSubFunction { .. }) => {
                let response = UdsResponse::Negative {
                    request_service: 0x19,
                    code: 0x12,
                };
                self.channel
                    .send(&response.encode())
                    .map_err(VirtualEcuNodeError::Channel)?;
                return Ok(true);
            }
            Err(UdsError::MalformedRequest { service })
            | Err(UdsError::MissingDtcStatusMask {
                sub_function: service,
            }) => {
                let request_service = if service == 0x01 || service == 0x02 {
                    0x19
                } else {
                    service
                };
                let response = UdsResponse::Negative {
                    request_service,
                    code: 0x13,
                };
                self.channel
                    .send(&response.encode())
                    .map_err(VirtualEcuNodeError::Channel)?;
                return Ok(true);
            }
            Err(UdsError::InvalidTesterPresentSubFunction { .. }) => {
                let response = UdsResponse::Negative {
                    request_service: 0x3E,
                    code: 0x12,
                };
                self.channel
                    .send(&response.encode())
                    .map_err(VirtualEcuNodeError::Channel)?;
                return Ok(true);
            }
            Err(error) => return Err(error.into()),
        };

        let suppress_positive_response = matches!(
            &request,
            UdsRequest::TesterPresent {
                suppress_positive_response: true
            }
        ) || matches!(
            &request,
            UdsRequest::DiagnosticSessionControl { session } if *session & 0x80 != 0
        );
        let response = self.ecu.handle(&request);
        if suppress_positive_response {
            return Ok(true);
        }
        self.channel
            .send(&response.encode())
            .map_err(VirtualEcuNodeError::Channel)?;
        Ok(true)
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
                payload: [vec![0xF1, 0x90], b"00000000000000000".to_vec()].concat(),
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
