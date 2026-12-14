#![forbid(unsafe_code)]

//! Classical CAN ISO-TP (ISO 15765-2) frame primitives.
//! This crate plans/parses Classical CAN protocol frames. STmin decoding is
//! provided here; scheduling, session timeouts, addressing modes and physical
//! I/O belong to a higher session layer.

use std::time::Duration;

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IsoTpFrame {
    Single {
        payload: Vec<u8>,
    },
    First {
        total_length: usize,
        payload: Vec<u8>,
    },
    Consecutive {
        sequence_number: u8,
        payload: Vec<u8>,
    },
    FlowControl {
        status: u8,
        block_size: u8,
        st_min: u8,
    },
}

#[derive(Debug, Clone, Error, PartialEq, Eq)]
pub enum IsoTpError {
    #[error("empty CAN payload")]
    EmptyFrame,
    #[error("ISO-TP payload must not be empty")]
    EmptyPayload,
    #[error("classical CAN frame must contain at most 8 bytes")]
    FrameTooLarge,
    #[error("single-frame length is invalid")]
    InvalidSingleFrameLength,
    #[error("first-frame length is invalid")]
    InvalidFirstFrameLength,
    #[error("payload is too large for 12-bit classical ISO-TP length")]
    PayloadTooLarge,
    #[error("reserved or invalid ISO-TP STmin value: 0x{0:02X}")]
    InvalidStMin(u8),
    #[error("unsupported PCI frame type or flow-control status: {0}")]
    UnsupportedFrameType(u8),
}

pub fn decode_frame(data: &[u8]) -> Result<IsoTpFrame, IsoTpError> {
    if data.is_empty() {
        return Err(IsoTpError::EmptyFrame);
    }
    if data.len() > 8 {
        return Err(IsoTpError::FrameTooLarge);
    }

    match data[0] >> 4 {
        0x0 => {
            let length = (data[0] & 0x0F) as usize;
            if length == 0 || length > 7 || data.len() < length + 1 {
                return Err(IsoTpError::InvalidSingleFrameLength);
            }
            Ok(IsoTpFrame::Single {
                payload: data[1..1 + length].to_vec(),
            })
        }
        0x1 => {
            if data.len() < 2 {
                return Err(IsoTpError::InvalidFirstFrameLength);
            }
            let total_length = (((data[0] & 0x0F) as usize) << 8) | data[1] as usize;
            if total_length <= 7 || data.len() < 3 {
                return Err(IsoTpError::InvalidFirstFrameLength);
            }
            Ok(IsoTpFrame::First {
                total_length,
                payload: data[2..].to_vec(),
            })
        }
        0x2 => Ok(IsoTpFrame::Consecutive {
            sequence_number: data[0] & 0x0F,
            payload: data[1..].to_vec(),
        }),
        0x3 => {
            if data.len() < 3 {
                return Err(IsoTpError::FrameTooLarge);
            }
            let status = data[0] & 0x0F;
            if status > 2 {
                return Err(IsoTpError::UnsupportedFrameType(status));
            }
            st_min_duration(data[2])?;
            Ok(IsoTpFrame::FlowControl {
                status,
                block_size: data[1],
                st_min: data[2],
            })
        }
        other => Err(IsoTpError::UnsupportedFrameType(other)),
    }
}

/// Split a payload into Classical CAN ISO-TP frames. This does not transmit
/// frames or enforce receiver flow control; a session layer must do that.
pub fn segment_classic(payload: &[u8]) -> Result<Vec<Vec<u8>>, IsoTpError> {
    if payload.is_empty() {
        return Err(IsoTpError::EmptyPayload);
    }
    if payload.len() <= 7 {
        let mut frame = Vec::with_capacity(payload.len() + 1);
        frame.push(payload.len() as u8);
        frame.extend_from_slice(payload);
        return Ok(vec![frame]);
    }
    if payload.len() > 0x0FFF {
        return Err(IsoTpError::PayloadTooLarge);
    }

    let mut frames = Vec::new();
    let mut first = Vec::with_capacity(8);
    first.push(0x10 | ((payload.len() >> 8) as u8 & 0x0F));
    first.push(payload.len() as u8);
    first.extend_from_slice(&payload[..6]);
    frames.push(first);

    let mut offset = 6;
    let mut sequence = 1u8;
    while offset < payload.len() {
        let end = (offset + 7).min(payload.len());
        let mut frame = Vec::with_capacity(8);
        frame.push(0x20 | sequence);
        frame.extend_from_slice(&payload[offset..end]);
        frames.push(frame);
        offset = end;
        sequence = (sequence + 1) & 0x0F;
    }
    Ok(frames)
}

pub fn st_min_duration(value: u8) -> Result<Duration, IsoTpError> {
    match value {
        0x00..=0x7F => Ok(Duration::from_millis(value as u64)),
        0xF1..=0xF9 => Ok(Duration::from_micros(((value - 0xF0) as u64) * 100)),
        _ => Err(IsoTpError::InvalidStMin(value)),
    }
}

pub fn encode_flow_control(status: u8, block_size: u8, st_min: u8) -> Result<Vec<u8>, IsoTpError> {
    if status > 2 {
        return Err(IsoTpError::UnsupportedFrameType(status));
    }
    st_min_duration(st_min)?;
    Ok(vec![0x30 | status, block_size, st_min])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_single_frame() {
        let frames = segment_classic(&[0x22, 0xF1, 0x90]).unwrap();
        assert_eq!(
            decode_frame(&frames[0]).unwrap(),
            IsoTpFrame::Single {
                payload: vec![0x22, 0xF1, 0x90]
            }
        );
    }

    #[test]
    fn segments_long_payload_and_decodes_first_frame() {
        let payload: Vec<u8> = (0..20).collect();
        let frames = segment_classic(&payload).unwrap();
        assert_eq!(frames.len(), 3);
        assert_eq!(
            decode_frame(&frames[0]).unwrap(),
            IsoTpFrame::First {
                total_length: 20,
                payload: payload[..6].to_vec()
            }
        );
        assert_eq!(
            decode_frame(&frames[1]).unwrap(),
            IsoTpFrame::Consecutive {
                sequence_number: 1,
                payload: payload[6..13].to_vec()
            }
        );
    }

    #[test]
    fn rejects_zero_length_classical_single_frames_and_payloads() {
        assert_eq!(
            decode_frame(&[0x00]),
            Err(IsoTpError::InvalidSingleFrameLength)
        );
        assert_eq!(segment_classic(&[]), Err(IsoTpError::EmptyPayload));
    }

    #[test]
    fn rejects_payload_over_classic_limit() {
        assert_eq!(
            segment_classic(&[0; 4096]),
            Err(IsoTpError::PayloadTooLarge)
        );
    }

    #[test]
    fn decodes_standard_st_min_values() {
        assert_eq!(st_min_duration(0x00).unwrap(), Duration::from_millis(0));
        assert_eq!(st_min_duration(0x7F).unwrap(), Duration::from_millis(127));
        assert_eq!(st_min_duration(0xF1).unwrap(), Duration::from_micros(100));
        assert_eq!(st_min_duration(0xF9).unwrap(), Duration::from_micros(900));
    }

    #[test]
    fn rejects_reserved_st_min_values() {
        for value in [0x80, 0xF0, 0xFA, 0xFF] {
            assert_eq!(st_min_duration(value), Err(IsoTpError::InvalidStMin(value)));
        }
        assert!(decode_frame(&[0x30, 0x00, 0x80]).is_err());
        assert!(encode_flow_control(0, 0, 0xFA).is_err());
    }

    #[test]
    fn decodes_flow_control() {
        assert_eq!(
            decode_frame(&[0x30, 0x08, 0x0A]).unwrap(),
            IsoTpFrame::FlowControl {
                status: 0,
                block_size: 8,
                st_min: 0x0A
            }
        );
    }
}

/// Errors produced by the receive-side ISO-TP payload reassembler.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ReassemblyError {
    #[error("a multi-frame message is already in progress")]
    MessageAlreadyInProgress,
    #[error("a consecutive frame arrived without an active first frame")]
    NoMessageInProgress,
    #[error("unexpected consecutive-frame sequence number: expected {expected}, got {actual}")]
    SequenceMismatch { expected: u8, actual: u8 },
    #[error("consecutive frame contains no payload")]
    EmptyConsecutivePayload,
    #[error("flow-control frame cannot be used as a data payload")]
    UnexpectedFlowControl,
    #[error("first-frame payload length is inconsistent with its declared total length")]
    InvalidFirstFramePayload,
    #[error("declared payload exceeds the 12-bit Classical CAN ISO-TP length limit")]
    PayloadLengthOutOfRange,
    #[error("frame payload exceeds the Classical CAN PCI-specific capacity")]
    InvalidFramePayload,
}

/// Stateful Classical CAN ISO-TP receive reassembly.
///
/// The caller is responsible for sending flow-control frames, enforcing N_Cr
/// timeouts, handling addressing modes, and passing frames in receive order.
/// Padding bytes beyond the declared message length are ignored.
#[derive(Debug, Default, Clone)]
pub struct IsoTpReassembler {
    total_length: Option<usize>,
    buffer: Vec<u8>,
    next_sequence_number: u8,
}

impl IsoTpReassembler {
    pub fn new() -> Self {
        Self::default()
    }

    /// Feed one decoded frame. Returns Some(payload) only when a complete
    /// message is available; otherwise returns None.
    pub fn push(&mut self, frame: IsoTpFrame) -> Result<Option<Vec<u8>>, ReassemblyError> {
        match frame {
            IsoTpFrame::Single { payload } => {
                if payload.len() > 7 {
                    return Err(ReassemblyError::InvalidFramePayload);
                }
                if self.total_length.is_some() {
                    return Err(ReassemblyError::MessageAlreadyInProgress);
                }
                Ok(Some(payload))
            }
            IsoTpFrame::First {
                total_length,
                payload,
            } => {
                if self.total_length.is_some() {
                    return Err(ReassemblyError::MessageAlreadyInProgress);
                }
                if total_length > 0x0FFF {
                    return Err(ReassemblyError::PayloadLengthOutOfRange);
                }
                if total_length <= payload.len() || payload.is_empty() || payload.len() > 6 {
                    return Err(ReassemblyError::InvalidFirstFramePayload);
                }
                self.total_length = Some(total_length);
                self.buffer = payload;
                self.next_sequence_number = 1;
                Ok(None)
            }
            IsoTpFrame::Consecutive {
                sequence_number,
                payload,
            } => {
                let total_length = self
                    .total_length
                    .ok_or(ReassemblyError::NoMessageInProgress)?;
                if sequence_number != self.next_sequence_number {
                    let error = ReassemblyError::SequenceMismatch {
                        expected: self.next_sequence_number,
                        actual: sequence_number,
                    };
                    self.reset();
                    return Err(error);
                }
                if payload.is_empty() || payload.len() > 7 {
                    self.reset();
                    return Err(if payload.is_empty() {
                        ReassemblyError::EmptyConsecutivePayload
                    } else {
                        ReassemblyError::InvalidFramePayload
                    });
                }

                let remaining = total_length.saturating_sub(self.buffer.len());
                self.buffer
                    .extend_from_slice(&payload[..payload.len().min(remaining)]);
                self.next_sequence_number = (self.next_sequence_number + 1) & 0x0F;

                if self.buffer.len() == total_length {
                    self.total_length = None;
                    self.next_sequence_number = 0;
                    Ok(Some(std::mem::take(&mut self.buffer)))
                } else {
                    Ok(None)
                }
            }
            IsoTpFrame::FlowControl { .. } => Err(ReassemblyError::UnexpectedFlowControl),
        }
    }

    /// Discard an incomplete message, for example after a transport timeout.
    pub fn reset(&mut self) {
        self.total_length = None;
        self.buffer.clear();
        self.next_sequence_number = 0;
    }

    pub fn is_in_progress(&self) -> bool {
        self.total_length.is_some()
    }
}

#[cfg(test)]
mod reassembly_tests {
    use super::*;

    #[test]
    fn reassembles_a_multi_frame_message() {
        let payload: Vec<u8> = (0..20).collect();
        let frames = segment_classic(&payload).unwrap();
        let mut receiver = IsoTpReassembler::new();
        assert_eq!(receiver.push(decode_frame(&frames[0]).unwrap()), Ok(None));
        assert_eq!(receiver.push(decode_frame(&frames[1]).unwrap()), Ok(None));
        assert_eq!(
            receiver.push(decode_frame(&frames[2]).unwrap()),
            Ok(Some(payload))
        );
        assert!(!receiver.is_in_progress());
    }

    #[test]
    fn rejects_out_of_order_consecutive_frame() {
        let mut receiver = IsoTpReassembler::new();
        receiver
            .push(IsoTpFrame::First {
                total_length: 10,
                payload: vec![1, 2, 3, 4, 5, 6],
            })
            .unwrap();
        assert_eq!(
            receiver.push(IsoTpFrame::Consecutive {
                sequence_number: 2,
                payload: vec![7, 8, 9, 10],
            }),
            Err(ReassemblyError::SequenceMismatch {
                expected: 1,
                actual: 2,
            })
        );
        assert!(!receiver.is_in_progress());
    }

    #[test]
    fn ignores_padding_after_declared_payload() {
        let mut receiver = IsoTpReassembler::new();
        receiver
            .push(IsoTpFrame::First {
                total_length: 8,
                payload: vec![1, 2, 3, 4, 5, 6],
            })
            .unwrap();
        assert_eq!(
            receiver.push(IsoTpFrame::Consecutive {
                sequence_number: 1,
                payload: vec![7, 8, 0xAA, 0xAA],
            }),
            Ok(Some(vec![1, 2, 3, 4, 5, 6, 7, 8]))
        );
    }

    #[test]
    fn rejects_oversized_first_frame_payload() {
        let mut receiver = IsoTpReassembler::new();
        assert_eq!(
            receiver.push(IsoTpFrame::First {
                total_length: 12,
                payload: vec![1, 2, 3, 4, 5, 6, 7],
            }),
            Err(ReassemblyError::InvalidFirstFramePayload)
        );
        assert!(!receiver.is_in_progress());
    }

    #[test]
    fn rejects_declared_length_above_classic_iso_tp_limit() {
        let mut receiver = IsoTpReassembler::new();
        assert_eq!(
            receiver.push(IsoTpFrame::First {
                total_length: 0x1000,
                payload: vec![1, 2, 3, 4, 5, 6],
            }),
            Err(ReassemblyError::PayloadLengthOutOfRange)
        );
        assert!(!receiver.is_in_progress());
    }

    #[test]
    fn reset_discards_incomplete_message() {
        let mut receiver = IsoTpReassembler::new();
        receiver
            .push(IsoTpFrame::First {
                total_length: 10,
                payload: vec![1, 2, 3, 4, 5, 6],
            })
            .unwrap();
        receiver.reset();
        assert!(!receiver.is_in_progress());
        assert_eq!(
            receiver.push(IsoTpFrame::Consecutive {
                sequence_number: 1,
                payload: vec![7, 8],
            }),
            Err(ReassemblyError::NoMessageInProgress)
        );
    }
}

/// Deterministic transmit-side Classical CAN ISO-TP flow-control state machine.
/// The caller supplies monotonic logical time; this type performs no I/O.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum IsoTpTxError {
    #[error("an ISO-TP transmission is already active")]
    Busy,
    #[error("no ISO-TP transmission is active")]
    NotStarted,
    #[error("flow-control response timed out")]
    FlowControlTimeout,
    #[error("receiver reported overflow")]
    ReceiverOverflow,
    #[error("maximum number of WAIT flow-control frames exceeded")]
    WaitFrameLimitExceeded,
    #[error("received a non-flow-control frame while awaiting flow control")]
    ExpectedFlowControl,
    #[error("logical clock moved backwards from {previous:?} to {current:?}")]
    NonMonotonicClock {
        previous: Duration,
        current: Duration,
    },
    #[error(transparent)]
    Frame(#[from] IsoTpError),
}

#[derive(Debug, Clone)]
enum TxState {
    Idle,
    AwaitingFlowControl {
        deadline: Duration,
        wait_frames: u8,
    },
    Sending {
        block_size: u8,
        sent_in_block: u16,
        st_min: Duration,
        next_send_at: Duration,
        wait_frames: u8,
    },
}

/// Classical CAN normal-addressing transmitter. The adapter sends returned
/// frames and feeds received Flow Control frames into on_flow_control.
#[derive(Debug, Clone)]
pub struct IsoTpTransmitter {
    remaining: std::collections::VecDeque<Vec<u8>>,
    state: TxState,
    flow_control_timeout: Duration,
    max_wait_frames: u8,
    last_observed_at: Option<Duration>,
}

impl IsoTpTransmitter {
    pub fn new(flow_control_timeout: Duration, max_wait_frames: u8) -> Self {
        Self {
            remaining: std::collections::VecDeque::new(),
            state: TxState::Idle,
            flow_control_timeout,
            max_wait_frames,
            last_observed_at: None,
        }
    }

    pub fn is_active(&self) -> bool {
        !matches!(self.state, TxState::Idle)
    }

    /// Start a payload. Returns the Single Frame or First Frame to transmit.
    pub fn start(&mut self, payload: &[u8], now: Duration) -> Result<Vec<u8>, IsoTpTxError> {
        if self.is_active() {
            return Err(IsoTpTxError::Busy);
        }
        let frames = segment_classic(payload)?;
        self.observe_time(now)?;
        let mut frames = frames.into_iter();
        let first = frames.next().ok_or(IsoTpTxError::NotStarted)?;
        self.remaining = frames.collect();
        if self.remaining.is_empty() {
            self.state = TxState::Idle;
        } else {
            self.state = TxState::AwaitingFlowControl {
                deadline: now.saturating_add(self.flow_control_timeout),
                wait_frames: 0,
            };
        }
        Ok(first)
    }

    pub fn on_flow_control(&mut self, data: &[u8], now: Duration) -> Result<(), IsoTpTxError> {
        let wait_frames = match &self.state {
            TxState::AwaitingFlowControl { wait_frames, .. } => *wait_frames,
            TxState::Idle => return Err(IsoTpTxError::NotStarted),
            TxState::Sending { .. } => return Err(IsoTpTxError::Busy),
        };
        self.observe_time(now)?;
        let flow = decode_frame(data)?;
        let IsoTpFrame::FlowControl {
            status,
            block_size,
            st_min,
        } = flow
        else {
            return Err(IsoTpTxError::ExpectedFlowControl);
        };
        match status {
            0 => {
                self.state = TxState::Sending {
                    block_size,
                    sent_in_block: 0,
                    st_min: st_min_duration(st_min)?,
                    next_send_at: now,
                    wait_frames: 0,
                };
                Ok(())
            }
            1 => {
                let next_wait = wait_frames.saturating_add(1);
                if next_wait > self.max_wait_frames {
                    self.reset();
                    return Err(IsoTpTxError::WaitFrameLimitExceeded);
                }
                self.state = TxState::AwaitingFlowControl {
                    deadline: now.saturating_add(self.flow_control_timeout),
                    wait_frames: next_wait,
                };
                Ok(())
            }
            2 => {
                self.reset();
                Err(IsoTpTxError::ReceiverOverflow)
            }
            _ => Err(IsoTpTxError::Frame(IsoTpError::UnsupportedFrameType(
                status,
            ))),
        }
    }

    /// Return a permitted Consecutive Frame, or None while waiting/completed.
    /// Calling this method also checks the N_Bs flow-control timeout.
    pub fn poll(&mut self, now: Duration) -> Result<Option<Vec<u8>>, IsoTpTxError> {
        self.observe_time(now)?;
        match self.state.clone() {
            TxState::Idle => Ok(None),
            TxState::AwaitingFlowControl { deadline, .. } => {
                if now >= deadline {
                    self.reset();
                    Err(IsoTpTxError::FlowControlTimeout)
                } else {
                    Ok(None)
                }
            }
            TxState::Sending {
                block_size,
                sent_in_block,
                st_min,
                next_send_at,
                wait_frames,
            } => {
                if now < next_send_at {
                    return Ok(None);
                }
                let Some(frame) = self.remaining.pop_front() else {
                    self.state = TxState::Idle;
                    return Ok(None);
                };
                if self.remaining.is_empty() {
                    self.state = TxState::Idle;
                } else {
                    let sent = sent_in_block.saturating_add(1);
                    if block_size != 0 && sent >= u16::from(block_size) {
                        self.state = TxState::AwaitingFlowControl {
                            deadline: now.saturating_add(self.flow_control_timeout),
                            wait_frames,
                        };
                    } else {
                        self.state = TxState::Sending {
                            block_size,
                            sent_in_block: sent,
                            st_min,
                            next_send_at: now.saturating_add(st_min),
                            wait_frames,
                        };
                    }
                }
                Ok(Some(frame))
            }
        }
    }

    fn observe_time(&mut self, now: Duration) -> Result<(), IsoTpTxError> {
        if let Some(previous) = self.last_observed_at {
            if now < previous {
                return Err(IsoTpTxError::NonMonotonicClock {
                    previous,
                    current: now,
                });
            }
        }
        self.last_observed_at = Some(now);
        Ok(())
    }

    pub fn reset(&mut self) {
        self.remaining.clear();
        self.state = TxState::Idle;
    }
}

#[cfg(test)]
mod transmitter_tests {
    use super::*;

    fn at(ms: u64) -> Duration {
        Duration::from_millis(ms)
    }

    #[test]
    fn waits_for_flow_control_and_obeys_stmin() {
        let mut tx = IsoTpTransmitter::new(at(100), 3);
        let payload: Vec<u8> = (0..20).collect();
        let first = tx.start(&payload, at(0)).unwrap();
        assert_eq!(
            decode_frame(&first).unwrap(),
            IsoTpFrame::First {
                total_length: 20,
                payload: payload[..6].to_vec(),
            }
        );
        assert_eq!(tx.poll(at(0)).unwrap(), None);
        tx.on_flow_control(&[0x30, 0x00, 0x05], at(1)).unwrap();
        let cf1 = tx.poll(at(1)).unwrap().unwrap();
        assert_eq!(
            decode_frame(&cf1).unwrap(),
            IsoTpFrame::Consecutive {
                sequence_number: 1,
                payload: payload[6..13].to_vec(),
            }
        );
        assert_eq!(tx.poll(at(5)).unwrap(), None);
        let cf2 = tx.poll(at(6)).unwrap().unwrap();
        assert_eq!(
            decode_frame(&cf2).unwrap(),
            IsoTpFrame::Consecutive {
                sequence_number: 2,
                payload: payload[13..20].to_vec(),
            }
        );
        assert!(!tx.is_active());
    }

    #[test]
    fn enforces_block_size_and_requires_another_flow_control() {
        let mut tx = IsoTpTransmitter::new(at(50), 2);
        tx.start(&(0..30).collect::<Vec<u8>>(), at(0)).unwrap();
        tx.on_flow_control(&[0x30, 0x01, 0x00], at(1)).unwrap();
        assert!(tx.poll(at(1)).unwrap().is_some());
        assert!(tx.poll(at(1)).unwrap().is_none());
        assert!(tx.is_active());
        tx.on_flow_control(&[0x30, 0x00, 0x00], at(2)).unwrap();
        while tx.poll(at(2)).unwrap().is_some() {}
        assert!(!tx.is_active());
    }

    #[test]
    fn handles_wait_and_overflow_flow_control_statuses() {
        let mut tx = IsoTpTransmitter::new(at(100), 1);
        tx.start(&(0..20).collect::<Vec<u8>>(), at(0)).unwrap();
        tx.on_flow_control(&[0x31, 0x00, 0x00], at(1)).unwrap();
        assert!(tx.poll(at(1)).unwrap().is_none());
        assert_eq!(
            tx.on_flow_control(&[0x32, 0x00, 0x00], at(2)),
            Err(IsoTpTxError::ReceiverOverflow)
        );
        assert!(!tx.is_active());
    }

    #[test]
    fn enforces_wait_limit_and_flow_control_timeout() {
        let mut tx = IsoTpTransmitter::new(at(10), 1);
        tx.start(&(0..20).collect::<Vec<u8>>(), at(0)).unwrap();
        tx.on_flow_control(&[0x31, 0x00, 0x00], at(1)).unwrap();
        assert_eq!(
            tx.on_flow_control(&[0x31, 0x00, 0x00], at(2)),
            Err(IsoTpTxError::WaitFrameLimitExceeded)
        );
        tx.start(&(0..20).collect::<Vec<u8>>(), at(14)).unwrap();
        assert_eq!(tx.poll(at(24)), Err(IsoTpTxError::FlowControlTimeout));
        assert!(!tx.is_active());
    }

    #[test]
    fn rejects_a_backwards_logical_clock() {
        let mut tx = IsoTpTransmitter::new(at(10), 2);
        tx.start(&(0..20).collect::<Vec<u8>>(), at(5)).unwrap();
        assert_eq!(
            tx.on_flow_control(&[0x30, 0x00, 0x00], at(4)),
            Err(IsoTpTxError::NonMonotonicClock {
                previous: at(5),
                current: at(4),
            })
        );
    }

    #[test]
    fn rejects_non_flow_control_and_busy_start() {
        let mut tx = IsoTpTransmitter::new(at(10), 2);
        tx.start(&(0..20).collect::<Vec<u8>>(), at(0)).unwrap();
        assert_eq!(tx.start(&[1, 2], at(0)), Err(IsoTpTxError::Busy));
        assert_eq!(
            tx.on_flow_control(&[0x01, 0xAA], at(1)),
            Err(IsoTpTxError::ExpectedFlowControl)
        );
    }
}
