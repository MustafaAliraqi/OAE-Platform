#![forbid(unsafe_code)]

//! CAN frame model and validation. Physical I/O belongs in adapter crates.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CanFormat {
    Standard,
    Extended,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CanFrame {
    pub id: u32,
    pub format: CanFormat,
    pub is_fd: bool,
    pub bitrate_switch: bool,
    pub data: Vec<u8>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CanFrameError {
    #[error("standard CAN identifier exceeds 11 bits")]
    StandardIdOutOfRange,
    #[error("extended CAN identifier exceeds 29 bits")]
    ExtendedIdOutOfRange,
    #[error("classical CAN payload exceeds 8 bytes")]
    ClassicalPayloadTooLarge,
    #[error("CAN FD payload exceeds 64 bytes")]
    FdPayloadTooLarge,
    #[error("CAN FD payload length is not a valid DLC mapping")]
    InvalidFdPayloadLength,
    #[error("bit-rate switching requires CAN FD")]
    BitrateSwitchRequiresFd,
}

impl CanFrame {
    pub fn validate(&self) -> Result<(), CanFrameError> {
        match self.format {
            CanFormat::Standard if self.id > 0x7FF => {
                return Err(CanFrameError::StandardIdOutOfRange);
            }
            CanFormat::Extended if self.id > 0x1FFF_FFFF => {
                return Err(CanFrameError::ExtendedIdOutOfRange);
            }
            _ => {}
        }
        if self.is_fd {
            if self.data.len() > 64 {
                return Err(CanFrameError::FdPayloadTooLarge);
            }
            if !matches!(self.data.len(), 0..=8 | 12 | 16 | 20 | 24 | 32 | 48 | 64) {
                return Err(CanFrameError::InvalidFdPayloadLength);
            }
        } else if self.data.len() > 8 {
            return Err(CanFrameError::ClassicalPayloadTooLarge);
        }
        if self.bitrate_switch && !self.is_fd {
            return Err(CanFrameError::BitrateSwitchRequiresFd);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(id: u32, format: CanFormat, is_fd: bool, len: usize) -> CanFrame {
        CanFrame {
            id,
            format,
            is_fd,
            bitrate_switch: false,
            data: vec![0; len],
        }
    }

    #[test]
    fn accepts_classical_frame() {
        assert!(frame(0x7DF, CanFormat::Standard, false, 8)
            .validate()
            .is_ok());
    }

    #[test]
    fn rejects_invalid_standard_identifier() {
        assert_eq!(
            frame(0x800, CanFormat::Standard, false, 1).validate(),
            Err(CanFrameError::StandardIdOutOfRange)
        );
    }

    #[test]
    fn accepts_maximum_fd_payload() {
        assert!(frame(0x123, CanFormat::Standard, true, 64)
            .validate()
            .is_ok());
    }

    #[test]
    fn rejects_invalid_fd_dlc_length() {
        assert_eq!(
            frame(0x123, CanFormat::Standard, true, 9).validate(),
            Err(CanFrameError::InvalidFdPayloadLength)
        );
    }

    #[test]
    fn rejects_classical_payload_over_eight_bytes() {
        assert_eq!(
            frame(0x123, CanFormat::Standard, false, 9).validate(),
            Err(CanFrameError::ClassicalPayloadTooLarge)
        );
    }
}
