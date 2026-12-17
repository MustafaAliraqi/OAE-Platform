#![forbid(unsafe_code)]

//! Linux SocketCAN raw-frame adapter. Interface configuration (bitrate, restart,
//! listen-only controller mode) remains an OS/admin responsibility.

#[cfg(target_os = "linux")]
use oae_can::{CanFormat, CanFrame};
#[cfg(target_os = "linux")]
use oae_core::{DeviceCapabilities, TransportKind};
use oae_core::{DeviceId, DeviceInfo};
use oae_transport::{CanAdapter, CanChannel, CanChannelConfig, TransportError};
#[cfg(target_os = "linux")]
use socketcan::Socket;
#[cfg(target_os = "linux")]
use std::time::Duration;

#[derive(Debug, Default)]
pub struct SocketCanAdapter;

impl CanAdapter for SocketCanAdapter {
    fn discover(&self) -> Result<Vec<DeviceInfo>, TransportError> {
        #[cfg(target_os = "linux")]
        {
            let mut devices = Vec::new();
            let entries = std::fs::read_dir("/sys/class/net")
                .map_err(|e| TransportError::Io(e.to_string()))?;
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                let kind = std::fs::read_to_string(entry.path().join("type")).unwrap_or_default();
                if kind.trim() != "280" {
                    continue;
                }
                devices.push(DeviceInfo {
                    id: DeviceId(name),
                    manufacturer: None,
                    model: Some("Linux SocketCAN network interface".into()),
                    serial_number: None,
                    firmware_version: None,
                    transport: TransportKind::SocketCan,
                    capabilities: DeviceCapabilities {
                        can_classic: true,
                        can_fd: false,
                        iso_tp: true,
                        doip: false,
                        k_line: false,
                        j2534: false,
                        voltage_monitoring: false,
                        programmable_pins: false,
                        channel_count: 1,
                    },
                });
            }
            devices.sort_by(|a, b| a.id.0.cmp(&b.id.0));
            Ok(devices)
        }
        #[cfg(not(target_os = "linux"))]
        {
            Ok(Vec::new())
        }
    }

    fn connect(
        &mut self,
        device_id: &DeviceId,
        config: &CanChannelConfig,
    ) -> Result<Box<dyn CanChannel>, TransportError> {
        config.validate()?;
        if config.can_fd {
            return Err(TransportError::UnsupportedCapability(
                "this adapter currently supports Classical CAN only".into(),
            ));
        }
        #[cfg(target_os = "linux")]
        {
            if device_id.0.is_empty() || device_id.0.contains('/') || device_id.0.contains("..") {
                return Err(TransportError::InvalidConfiguration(
                    "invalid SocketCAN interface name".into(),
                ));
            }
            let socket = socketcan::CanSocket::open(&device_id.0)
                .map_err(|e| TransportError::DeviceNotFound(format!("{}: {e}", device_id.0)))?;
            Ok(Box::new(SocketCanChannel {
                socket: Some(socket),
                software_read_only: config.listen_only,
            }))
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = device_id;
            Err(TransportError::UnsupportedCapability(
                "SocketCAN is available only on Linux".into(),
            ))
        }
    }
}

#[cfg(target_os = "linux")]
#[derive(Debug)]
struct SocketCanChannel {
    socket: Option<socketcan::CanSocket>,
    software_read_only: bool,
}

#[cfg(target_os = "linux")]
impl CanChannel for SocketCanChannel {
    fn send(&mut self, frame: &CanFrame) -> Result<(), TransportError> {
        use socketcan::{CanDataFrame, EmbeddedFrame, ExtendedId, Id, Socket, StandardId};
        frame
            .validate()
            .map_err(|e| TransportError::InvalidConfiguration(e.to_string()))?;
        if self.software_read_only {
            return Err(TransportError::UnsupportedCapability(
                "channel opened in software read-only mode".into(),
            ));
        }
        if frame.is_fd {
            return Err(TransportError::UnsupportedCapability(
                "CAN FD transmit is not implemented by this adapter".into(),
            ));
        }
        let id = match frame.format {
            CanFormat::Standard => StandardId::new(frame.id as u16).map(Id::Standard),
            CanFormat::Extended => ExtendedId::new(frame.id).map(Id::Extended),
        }
        .ok_or_else(|| {
            TransportError::InvalidConfiguration("CAN identifier is out of range".into())
        })?;
        let raw = CanDataFrame::new(id, &frame.data).ok_or_else(|| {
            TransportError::InvalidConfiguration("invalid Classical CAN frame".into())
        })?;
        self.socket
            .as_ref()
            .ok_or(TransportError::NotConnected)?
            .write_frame(&raw)
            .map_err(|e| TransportError::Io(e.to_string()))
    }

    fn receive(&mut self, timeout: Duration) -> Result<Option<CanFrame>, TransportError> {
        use socketcan::{CanFrame as SocketFrameType, EmbeddedFrame, Frame as SocketFrame, Socket};
        let socket = self.socket.as_ref().ok_or(TransportError::NotConnected)?;
        match socket.read_frame_timeout(timeout) {
            Ok(SocketFrameType::Data(frame)) => {
                let id = frame.raw_id();
                Ok(Some(CanFrame {
                    id,
                    format: if frame.is_extended() {
                        CanFormat::Extended
                    } else {
                        CanFormat::Standard
                    },
                    is_fd: false,
                    bitrate_switch: false,
                    data: frame.data().to_vec(),
                }))
            }
            Ok(SocketFrameType::Remote(_)) => Ok(None),
            Ok(SocketFrameType::Error(frame)) => Err(TransportError::Adapter(format!(
                "SocketCAN error frame: {frame:?}"
            ))),
            Err(error) if error.kind() == std::io::ErrorKind::TimedOut => Ok(None),
            Err(error) => Err(TransportError::Io(error.to_string())),
        }
    }

    fn close(&mut self) -> Result<(), TransportError> {
        self.socket = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_can_fd_until_fd_socket_support_exists() {
        let mut adapter = SocketCanAdapter;
        let result = adapter.connect(
            &DeviceId("can0".into()),
            &CanChannelConfig {
                nominal_bitrate: 500_000,
                data_bitrate: Some(2_000_000),
                can_fd: true,
                listen_only: true,
            },
        );
        assert!(matches!(
            result,
            Err(TransportError::UnsupportedCapability(_))
        ));
    }

    #[test]
    fn reports_no_interfaces_off_linux() {
        #[cfg(not(target_os = "linux"))]
        assert!(SocketCanAdapter.discover().unwrap().is_empty());
    }
}
