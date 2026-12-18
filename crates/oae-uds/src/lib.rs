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
    #[error("malformed request payload for service 0x{service:02X}")]
    MalformedRequest { service: u8 },
    #[error("unsupported UDS request service 0x{service:02X}")]
    UnsupportedService { service: u8 },
    #[error("invalid TesterPresent subfunction 0x{value:02X}")]
    InvalidTesterPresentSubFunction { value: u8 },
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
    #[error("ReadDataByIdentifier positive response is missing its DID echo")]
    MissingDidEcho,
    #[error(
        "ReadDataByIdentifier response DID mismatch: expected 0x{expected:04X}, got 0x{actual:04X}"
    )]
    UnexpectedDidEcho { expected: u16, actual: u16 },
    #[error("ReadDTCInformation positive response is missing its subfunction echo")]
    MissingDtcSubFunctionEcho,
    #[error("ReadDTCInformation response subfunction mismatch: expected 0x{expected:02X}, got 0x{actual:02X}")]
    UnexpectedDtcSubFunctionEcho { expected: u8, actual: u8 },
    #[error("DiagnosticSessionControl positive response is missing timing parameters")]
    MalformedSessionTiming,
    #[error("DiagnosticSessionControl response session mismatch: expected 0x{expected:02X}, got 0x{actual:02X}")]
    UnexpectedSessionEcho { expected: u8, actual: u8 },
    #[error("TesterPresent positive response is missing its subfunction echo")]
    MissingTesterPresentEcho,
    #[error("TesterPresent response subfunction mismatch: expected 0x00, got 0x{actual:02X}")]
    UnexpectedTesterPresentEcho { actual: u8 },
}

impl UdsRequest {
    /// Decode the implemented request subset from a complete UDS payload.
    pub fn decode(bytes: &[u8]) -> Result<Self, UdsError> {
        let Some(&service) = bytes.first() else {
            return Err(UdsError::EmptyPayload);
        };
        match service {
            0x10 if bytes.len() == 2 => Ok(Self::DiagnosticSessionControl { session: bytes[1] }),
            0x10 => Err(UdsError::MalformedRequest { service }),
            0x22 if bytes.len() == 3 => Ok(Self::ReadDataByIdentifier {
                did: u16::from_be_bytes([bytes[1], bytes[2]]),
            }),
            0x22 => Err(UdsError::MalformedRequest { service }),
            0x19 if bytes.len() == 2 => match bytes[1] {
                0x01 | 0x02 => Err(UdsError::MissingDtcStatusMask {
                    sub_function: bytes[1],
                }),
                sub_function => Err(UdsError::UnsupportedDtcSubFunction { sub_function }),
            },
            0x19 if bytes.len() == 3 => {
                let request = Self::ReadDtcInformation {
                    sub_function: bytes[1],
                    status_mask: Some(bytes[2]),
                };
                request.encode()?;
                Ok(request)
            }
            0x19 => Err(UdsError::MalformedRequest { service }),
            0x3E if bytes.len() == 2 && bytes[1] & 0x7F == 0 => Ok(Self::TesterPresent {
                suppress_positive_response: bytes[1] & 0x80 != 0,
            }),
            0x3E if bytes.len() == 2 => {
                Err(UdsError::InvalidTesterPresentSubFunction { value: bytes[1] })
            }
            0x3E => Err(UdsError::MalformedRequest { service }),
            _ => Err(UdsError::UnsupportedService { service }),
        }
    }

    pub fn encode(&self) -> Result<Vec<u8>, UdsError> {
        match self {
            Self::DiagnosticSessionControl { session } => Ok(vec![0x10, *session]),
            Self::ReadDataByIdentifier { did } => Ok(vec![0x22, (did >> 8) as u8, *did as u8]),
            Self::ReadDtcInformation {
                sub_function,
                status_mask,
            } => match (*sub_function, status_mask) {
                (0x01 | 0x02, Some(mask)) => Ok(vec![0x19, *sub_function, *mask]),
                (0x01 | 0x02, None) => Err(UdsError::MissingDtcStatusMask {
                    sub_function: *sub_function,
                }),
                _ => Err(UdsError::UnsupportedDtcSubFunction {
                    sub_function: *sub_function,
                }),
            },
            Self::TesterPresent {
                suppress_positive_response,
            } => Ok(vec![
                0x3E,
                if *suppress_positive_response {
                    0x80
                } else {
                    0x00
                },
            ]),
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
    pub fn encode(&self) -> Vec<u8> {
        match self {
            Self::Positive { service, payload } => {
                let mut bytes = Vec::with_capacity(payload.len() + 1);
                bytes.push(*service);
                bytes.extend_from_slice(payload);
                bytes
            }
            Self::Negative {
                request_service,
                code,
            } => vec![0x7F, *request_service, *code],
        }
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, UdsError> {
        let Some(&service) = bytes.first() else {
            return Err(UdsError::EmptyPayload);
        };
        if service == 0x7F {
            if bytes.len() != 3 {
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
    fn decodes_the_implemented_request_subset() {
        assert_eq!(
            UdsRequest::decode(&[0x22, 0xF1, 0x90]),
            Ok(UdsRequest::ReadDataByIdentifier { did: 0xF190 })
        );
        assert_eq!(
            UdsRequest::decode(&[0x19, 0x02, 0x08]),
            Ok(UdsRequest::ReadDtcInformation {
                sub_function: 0x02,
                status_mask: Some(0x08),
            })
        );
        assert_eq!(
            UdsRequest::decode(&[0x3E, 0x80]),
            Ok(UdsRequest::TesterPresent {
                suppress_positive_response: true,
            })
        );
    }

    #[test]
    fn rejects_malformed_and_unsupported_request_payloads() {
        assert_eq!(
            UdsRequest::decode(&[0x22, 0xF1]),
            Err(UdsError::MalformedRequest { service: 0x22 })
        );
        assert_eq!(
            UdsRequest::decode(&[0x99, 0x00]),
            Err(UdsError::UnsupportedService { service: 0x99 })
        );
        assert_eq!(
            UdsRequest::decode(&[0x3E, 0x01]),
            Err(UdsError::InvalidTesterPresentSubFunction { value: 0x01 })
        );
    }

    #[test]
    fn encodes_positive_and_negative_responses() {
        assert_eq!(
            UdsResponse::Positive {
                service: 0x62,
                payload: vec![0xF1, 0x90],
            }
            .encode(),
            vec![0x62, 0xF1, 0x90]
        );
        assert_eq!(
            UdsResponse::Negative {
                request_service: 0x22,
                code: 0x31,
            }
            .encode(),
            vec![0x7F, 0x22, 0x31]
        );
    }

    #[test]
    fn encodes_read_did() {
        assert_eq!(
            UdsRequest::ReadDataByIdentifier { did: 0xF190 }
                .encode()
                .unwrap(),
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

/// Minimal payload transport expected by the UDS transaction manager.
/// Implementations normally wrap an ISO-TP session. receive must honor its
/// timeout and return a complete UDS payload, not a raw CAN frame.
pub trait UdsChannel {
    fn send(&mut self, payload: &[u8]) -> Result<(), String>;
    fn receive(&mut self, timeout: std::time::Duration) -> Result<Option<Vec<u8>>, String>;
}

/// Server timing values negotiated through a successful 0x50 response.
/// They are supplied explicitly; the library does not assume OEM defaults.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UdsTiming {
    pub p2: std::time::Duration,
    pub p2_star: std::time::Duration,
    pub max_response_pending: u16,
}

impl UdsTiming {
    pub const fn new(
        p2: std::time::Duration,
        p2_star: std::time::Duration,
        max_response_pending: u16,
    ) -> Self {
        Self {
            p2,
            p2_star,
            max_response_pending,
        }
    }

    /// Validate configured server-response deadlines before a request is sent.
    pub fn validate(self) -> Result<(), UdsTransactionError> {
        if self.p2.is_zero() || self.p2_star.is_zero() {
            return Err(UdsTransactionError::InvalidTiming);
        }
        Ok(())
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum UdsTransactionError {
    #[error(transparent)]
    Codec(#[from] UdsError),
    #[error("UDS channel send failed: {0}")]
    Send(String),
    #[error("UDS channel receive failed: {0}")]
    Receive(String),
    #[error("UDS response timed out while waiting in {phase}")]
    Timeout { phase: &'static str },
    #[error("maximum response-pending count exceeded ({limit})")]
    TooManyResponsePending { limit: u16 },
    #[error("configured UDS timeout is outside the supported clock range")]
    InvalidTiming,
}

/// Synchronous UDS request/response transaction manager.
///
/// It correlates positive and negative responses, handles NRC 0x78 using P2*,
/// validates the DID/subfunction echoes for implemented request types, and
/// learns P2/P2* from DiagnosticSessionControl positive responses.
///
/// This expects a complete-payload channel (typically ISO-TP). It does not
/// implement ISO-TP, S3 keep-alive scheduling, security access, OEM-specific
/// codecs, or physical adapter I/O.
pub struct UdsClient<C> {
    channel: C,
    timing: UdsTiming,
}

impl<C: UdsChannel> UdsClient<C> {
    pub fn new(channel: C, timing: UdsTiming) -> Self {
        Self { channel, timing }
    }

    pub fn timing(&self) -> UdsTiming {
        self.timing
    }

    pub fn channel(&self) -> &C {
        &self.channel
    }

    pub fn channel_mut(&mut self) -> &mut C {
        &mut self.channel
    }

    pub fn into_inner(self) -> C {
        self.channel
    }

    /// Execute one request. Ok(None) is returned only for TesterPresent
    /// when its suppress-positive-response bit was requested.
    pub fn execute(
        &mut self,
        request: &UdsRequest,
    ) -> Result<Option<UdsResponse>, UdsTransactionError> {
        use std::time::Instant;

        let suppress_positive_response = matches!(
            request,
            UdsRequest::TesterPresent {
                suppress_positive_response: true
            }
        ) || matches!(
            request,
            UdsRequest::DiagnosticSessionControl { session } if *session & 0x80 != 0
        );

        let encoded = request.encode()?;

        self.timing.validate()?;
        self.channel
            .send(&encoded)
            .map_err(UdsTransactionError::Send)?;

        let mut phase = "P2";
        let mut deadline = Instant::now()
            .checked_add(self.timing.p2)
            .ok_or(UdsTransactionError::InvalidTiming)?;
        let mut pending_count = 0u16;

        loop {
            let now = Instant::now();
            if now >= deadline {
                return Err(UdsTransactionError::Timeout { phase });
            }
            let remaining = deadline.saturating_duration_since(now);
            let received = self
                .channel
                .receive(remaining)
                .map_err(UdsTransactionError::Receive)?;
            let Some(bytes) = received else {
                if suppress_positive_response {
                    return Ok(None);
                }
                return Err(UdsTransactionError::Timeout { phase });
            };

            if Instant::now() >= deadline {
                return Err(UdsTransactionError::Timeout { phase });
            }

            let response = UdsResponse::decode(&bytes)?;
            let response = UdsResponse::ensure_for(request, response)?;

            if matches!(&response, UdsResponse::Negative { code: 0x78, .. }) {
                if pending_count >= self.timing.max_response_pending {
                    return Err(UdsTransactionError::TooManyResponsePending {
                        limit: self.timing.max_response_pending,
                    });
                }
                pending_count += 1;
                phase = "P2*";
                deadline = Instant::now()
                    .checked_add(self.timing.p2_star)
                    .ok_or(UdsTransactionError::InvalidTiming)?;
                continue;
            }

            self.validate_service_echo(request, &response)?;
            self.learn_session_timing(request, &response)?;
            return Ok(Some(response));
        }
    }

    fn validate_service_echo(
        &self,
        request: &UdsRequest,
        response: &UdsResponse,
    ) -> Result<(), UdsTransactionError> {
        let UdsResponse::Positive { payload, .. } = response else {
            return Ok(());
        };

        match request {
            UdsRequest::ReadDataByIdentifier { did } => {
                if payload.len() < 2 {
                    return Err(UdsError::MissingDidEcho.into());
                }
                let actual = u16::from_be_bytes([payload[0], payload[1]]);
                if actual != *did {
                    return Err(UdsError::UnexpectedDidEcho {
                        expected: *did,
                        actual,
                    }
                    .into());
                }
            }
            UdsRequest::ReadDtcInformation { sub_function, .. } => {
                let Some(&actual) = payload.first() else {
                    return Err(UdsError::MissingDtcSubFunctionEcho.into());
                };
                if actual & 0x7F != sub_function & 0x7F {
                    return Err(UdsError::UnexpectedDtcSubFunctionEcho {
                        expected: *sub_function & 0x7F,
                        actual: actual & 0x7F,
                    }
                    .into());
                }
            }
            UdsRequest::DiagnosticSessionControl { session } => {
                let Some(&actual) = payload.first() else {
                    return Err(UdsError::MalformedSessionTiming.into());
                };
                if actual & 0x7F != session & 0x7F {
                    return Err(UdsError::UnexpectedSessionEcho {
                        expected: *session & 0x7F,
                        actual: actual & 0x7F,
                    }
                    .into());
                }
                if payload.len() < 5 {
                    return Err(UdsError::MalformedSessionTiming.into());
                }
            }
            UdsRequest::TesterPresent { .. } => {
                let Some(&actual) = payload.first() else {
                    return Err(UdsError::MissingTesterPresentEcho.into());
                };
                if actual != 0x00 {
                    return Err(UdsError::UnexpectedTesterPresentEcho { actual }.into());
                }
            }
        }
        Ok(())
    }

    fn learn_session_timing(
        &mut self,
        request: &UdsRequest,
        response: &UdsResponse,
    ) -> Result<(), UdsTransactionError> {
        if !matches!(request, UdsRequest::DiagnosticSessionControl { .. }) {
            return Ok(());
        }
        let UdsResponse::Positive { payload, .. } = response else {
            return Ok(());
        };
        if payload.len() < 5 {
            return Err(UdsError::MalformedSessionTiming.into());
        }
        let p2_ms = u16::from_be_bytes([payload[1], payload[2]]) as u64;
        let p2_star_10ms = u16::from_be_bytes([payload[3], payload[4]]) as u64;
        let negotiated = UdsTiming::new(
            std::time::Duration::from_millis(p2_ms),
            std::time::Duration::from_millis(p2_star_10ms * 10),
            self.timing.max_response_pending,
        );
        negotiated.validate()?;
        self.timing.p2 = negotiated.p2;
        self.timing.p2_star = negotiated.p2_star;
        Ok(())
    }
}

#[cfg(test)]
mod transaction_tests {
    use super::*;
    use std::collections::VecDeque;
    use std::time::Duration;

    #[derive(Default)]
    struct MockChannel {
        sent: Vec<Vec<u8>>,
        responses: VecDeque<Vec<u8>>,
    }

    impl UdsChannel for MockChannel {
        fn send(&mut self, payload: &[u8]) -> Result<(), String> {
            self.sent.push(payload.to_vec());
            Ok(())
        }
        fn receive(&mut self, _timeout: Duration) -> Result<Option<Vec<u8>>, String> {
            Ok(self.responses.pop_front())
        }
    }

    fn client(responses: &[&[u8]]) -> UdsClient<MockChannel> {
        let channel = MockChannel {
            sent: Vec::new(),
            responses: responses.iter().map(|bytes| bytes.to_vec()).collect(),
        };
        UdsClient::new(
            channel,
            UdsTiming::new(Duration::from_millis(50), Duration::from_millis(500), 3),
        )
    }

    #[test]
    fn correlates_did_echo_and_sends_encoded_request() {
        let mut client = client(&[&[0x62, 0xF1, 0x90, b'1']]);
        let response = client
            .execute(&UdsRequest::ReadDataByIdentifier { did: 0xF190 })
            .unwrap();
        assert_eq!(
            response,
            Some(UdsResponse::Positive {
                service: 0x62,
                payload: vec![0xF1, 0x90, b'1'],
            })
        );
        assert_eq!(client.channel().sent, vec![vec![0x22, 0xF1, 0x90]]);
    }

    #[test]
    fn rejects_mismatched_did_echo() {
        let mut client = client(&[&[0x62, 0xF1, 0x91, 0x00]]);
        assert_eq!(
            client.execute(&UdsRequest::ReadDataByIdentifier { did: 0xF190 }),
            Err(UdsTransactionError::Codec(UdsError::UnexpectedDidEcho {
                expected: 0xF190,
                actual: 0xF191,
            }))
        );
    }

    #[test]
    fn continues_after_response_pending_using_p2_star() {
        let mut client = client(&[&[0x7F, 0x22, 0x78], &[0x62, 0xF1, 0x90, b'1']]);
        assert!(client
            .execute(&UdsRequest::ReadDataByIdentifier { did: 0xF190 })
            .unwrap()
            .is_some());
    }

    #[test]
    fn learns_server_timing_from_session_control_response() {
        let mut client = client(&[&[0x50, 0x03, 0x00, 0x32, 0x01, 0xF4]]);
        client
            .execute(&UdsRequest::DiagnosticSessionControl { session: 0x03 })
            .unwrap();
        assert_eq!(client.timing().p2, Duration::from_millis(50));
        assert_eq!(client.timing().p2_star, Duration::from_millis(5000));
    }

    #[test]
    fn enforces_pending_response_limit() {
        let mut client = client(&[
            &[0x7F, 0x22, 0x78],
            &[0x7F, 0x22, 0x78],
            &[0x7F, 0x22, 0x78],
            &[0x7F, 0x22, 0x78],
        ]);
        assert_eq!(
            client.execute(&UdsRequest::ReadDataByIdentifier { did: 0xF190 }),
            Err(UdsTransactionError::TooManyResponsePending { limit: 3 })
        );
    }

    #[test]
    fn suppress_positive_response_returns_none_after_p2_without_a_response() {
        let mut client = client(&[]);
        assert_eq!(
            client.execute(&UdsRequest::TesterPresent {
                suppress_positive_response: true
            }),
            Ok(None)
        );
        assert_eq!(client.channel().sent, vec![vec![0x3E, 0x80]]);
    }

    #[test]
    fn suppressed_positive_response_still_reports_a_negative_response() {
        let mut client = client(&[&[0x7F, 0x3E, 0x11]]);
        assert_eq!(
            client.execute(&UdsRequest::TesterPresent {
                suppress_positive_response: true
            }),
            Ok(Some(UdsResponse::Negative {
                request_service: 0x3E,
                code: 0x11,
            }))
        );
    }

    #[test]
    fn suppresses_diagnostic_session_control_positive_response_when_bit_is_set() {
        let mut client = client(&[]);
        assert_eq!(
            client.execute(&UdsRequest::DiagnosticSessionControl { session: 0x83 }),
            Ok(None)
        );
        assert_eq!(client.channel().sent, vec![vec![0x10, 0x83]]);
    }

    #[test]
    fn rejects_zero_initial_timing_before_sending_request() {
        let channel = MockChannel::default();
        let mut client = UdsClient::new(
            channel,
            UdsTiming::new(Duration::ZERO, Duration::from_secs(1), 2),
        );

        assert_eq!(
            client.execute(&UdsRequest::ReadDataByIdentifier { did: 0xF190 }),
            Err(UdsTransactionError::InvalidTiming)
        );
        assert!(client.channel().sent.is_empty());
    }

    #[test]
    fn rejects_zero_server_negotiated_timing() {
        let mut client = client(&[&[0x50, 0x03, 0x00, 0x00, 0x00, 0x00]]);
        assert_eq!(
            client.execute(&UdsRequest::DiagnosticSessionControl { session: 0x03 }),
            Err(UdsTransactionError::InvalidTiming)
        );
        assert_eq!(client.timing().p2, Duration::from_millis(50));
        assert_eq!(client.timing().p2_star, Duration::from_millis(500));
    }

    #[test]
    fn pending_response_limit_cannot_wrap_at_u16_maximum() {
        let channel = MockChannel {
            sent: Vec::new(),
            responses: (0..=u16::MAX).map(|_| vec![0x7F, 0x22, 0x78]).collect(),
        };
        let mut client = UdsClient::new(
            channel,
            UdsTiming::new(
                Duration::from_millis(50),
                Duration::from_millis(500),
                u16::MAX,
            ),
        );

        assert_eq!(
            client.execute(&UdsRequest::ReadDataByIdentifier { did: 0xF190 }),
            Err(UdsTransactionError::TooManyResponsePending { limit: u16::MAX })
        );
    }

    #[test]
    fn validates_tester_present_positive_response_echo() {
        let mut valid = client(&[&[0x7E, 0x00]]);
        assert!(valid
            .execute(&UdsRequest::TesterPresent {
                suppress_positive_response: false,
            })
            .unwrap()
            .is_some());

        let mut invalid = client(&[&[0x7E, 0x01]]);
        assert_eq!(
            invalid.execute(&UdsRequest::TesterPresent {
                suppress_positive_response: false,
            }),
            Err(UdsTransactionError::Codec(
                UdsError::UnexpectedTesterPresentEcho { actual: 0x01 }
            ))
        );
    }

    #[test]
    fn rejects_negative_response_with_trailing_bytes() {
        assert_eq!(
            UdsResponse::decode(&[0x7F, 0x22, 0x31, 0x00]),
            Err(UdsError::MalformedNegativeResponse)
        );
    }
}
