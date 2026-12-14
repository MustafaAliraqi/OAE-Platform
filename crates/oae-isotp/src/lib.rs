#![forbid(unsafe_code)]

//! Classical CAN ISO-TP (ISO 15765-2) frame primitives.
//! This crate plans/parses protocol frames; scheduling, flow-control timing,
//! addressing modes and physical I/O belong to a higher session layer.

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

#[derive(Debug, Error, PartialEq, Eq)]
pub enum IsoTpError {
    #[error("empty CAN payload")]
    EmptyFrame,
    #[error("classical CAN frame must contain at most 8 bytes")]
    FrameTooLarge,
    #[error("single-frame length is invalid")]
    InvalidSingleFrameLength,
    #[error("first-frame length is invalid")]
    InvalidFirstFrameLength,
    #[error("payload is too large for 12-bit classical ISO-TP length")]
    PayloadTooLarge,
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
            if length > 7 || data.len() < length + 1 {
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

pub fn encode_flow_control(status: u8, block_size: u8, st_min: u8) -> Result<Vec<u8>, IsoTpError> {
    if status > 2 {
        return Err(IsoTpError::UnsupportedFrameType(status));
    }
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
    fn rejects_payload_over_classic_limit() {
        assert_eq!(
            segment_classic(&[0; 4096]),
            Err(IsoTpError::PayloadTooLarge)
        );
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
