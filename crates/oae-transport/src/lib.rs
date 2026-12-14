#![forbid(unsafe_code)]

//! Hardware-independent adapter contracts. Concrete VCI drivers implement these traits.

use std::time::Duration;

use oae_can::CanFrame;
use oae_core::{DeviceId, DeviceInfo};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CanChannelConfig {
    pub nominal_bitrate: u32,
    pub data_bitrate: Option<u32>,
    pub can_fd: bool,
    pub listen_only: bool,
}

impl CanChannelConfig {
    pub fn validate(&self) -> Result<(), TransportError> {
        if self.nominal_bitrate == 0 {
            return Err(TransportError::InvalidConfiguration(
                "nominal bitrate must be non-zero".into(),
            ));
        }
        if self.can_fd && self.data_bitrate.unwrap_or(0) == 0 {
            return Err(TransportError::InvalidConfiguration(
                "CAN FD requires a non-zero data bitrate".into(),
            ));
        }
        if !self.can_fd && self.data_bitrate.is_some() {
            return Err(TransportError::InvalidConfiguration(
                "data bitrate is only valid when CAN FD is enabled".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Error)]
pub enum TransportError {
    #[error("device not found: {0}")]
    DeviceNotFound(String),
    #[error("unsupported capability: {0}")]
    UnsupportedCapability(String),
    #[error("invalid channel configuration: {0}")]
    InvalidConfiguration(String),
    #[error("I/O error: {0}")]
    Io(String),
    #[error("adapter is not connected")]
    NotConnected,
    #[error("adapter error: {0}")]
    Adapter(String),
}

/// A single owned CAN channel. Implementations must honor timeouts and avoid
/// silently retrying non-idempotent transmissions.
pub trait CanChannel: Send {
    fn send(&mut self, frame: &CanFrame) -> Result<(), TransportError>;
    fn receive(&mut self, timeout: Duration) -> Result<Option<CanFrame>, TransportError>;
    fn close(&mut self) -> Result<(), TransportError>;
}

/// Adapter discovery and channel creation contract. Device-specific SDK code
/// stays behind this interface and outside protocol crates.
pub trait CanAdapter: Send {
    fn discover(&self) -> Result<Vec<DeviceInfo>, TransportError>;
    fn connect(
        &mut self,
        device_id: &DeviceId,
        config: &CanChannelConfig,
    ) -> Result<Box<dyn CanChannel>, TransportError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_bitrate() {
        let config = CanChannelConfig {
            nominal_bitrate: 0,
            data_bitrate: None,
            can_fd: false,
            listen_only: true,
        };
        assert!(matches!(
            config.validate(),
            Err(TransportError::InvalidConfiguration(_))
        ));
    }

    #[test]
    fn requires_fd_data_bitrate() {
        let config = CanChannelConfig {
            nominal_bitrate: 500_000,
            data_bitrate: None,
            can_fd: true,
            listen_only: false,
        };
        assert!(matches!(
            config.validate(),
            Err(TransportError::InvalidConfiguration(_))
        ));
    }

    #[test]
    fn accepts_classical_can_configuration() {
        let config = CanChannelConfig {
            nominal_bitrate: 500_000,
            data_bitrate: None,
            can_fd: false,
            listen_only: true,
        };
        assert!(config.validate().is_ok());
    }
}
