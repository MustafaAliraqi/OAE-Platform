#![forbid(unsafe_code)]

//! Serial ELM327-style OBD-II adapter. This is a standard OBD request/response
//! transport, not a raw CAN/J2534 interface or an OEM enhanced-diagnostics driver.

use oae_core::{DeviceCapabilities, DeviceId, DeviceInfo, TransportKind};
use oae_obd::{ObdRequest, ObdResponse, ObdTransport, ObdTransportError};
use serialport::{SerialPort, SerialPortInfo, SerialPortType};
use std::io::{Read, Write};
use std::time::{Duration, Instant};

const DEFAULT_BAUD_RATE: u32 = 38_400;

#[derive(Debug, Clone, Copy)]
pub struct Elm327Adapter {
    baud_rate: u32,
}

impl Default for Elm327Adapter {
    fn default() -> Self {
        Self {
            baud_rate: DEFAULT_BAUD_RATE,
        }
    }
}

impl Elm327Adapter {
    pub fn with_baud_rate(baud_rate: u32) -> Result<Self, ObdTransportError> {
        if baud_rate == 0 {
            return Err(ObdTransportError::Adapter(
                "serial baud rate must be non-zero".into(),
            ));
        }
        Ok(Self { baud_rate })
    }

    pub fn discover(&self) -> Result<Vec<DeviceInfo>, ObdTransportError> {
        let ports = serialport::available_ports()
            .map_err(|error| ObdTransportError::Io(error.to_string()))?;
        Ok(ports.into_iter().map(device_info).collect())
    }

    pub fn connect(&self, port_name: &str) -> Result<Elm327Channel, ObdTransportError> {
        if port_name.trim().is_empty() {
            return Err(ObdTransportError::Adapter(
                "serial port name cannot be empty".into(),
            ));
        }
        let available = serialport::available_ports()
            .map_err(|error| ObdTransportError::Io(error.to_string()))?;
        if !available.iter().any(|port| port.port_name == port_name) {
            return Err(ObdTransportError::Adapter(
                "requested port is not present in the serial-port discovery list".into(),
            ));
        }
        let port = serialport::new(port_name, self.baud_rate)
            .timeout(Duration::from_millis(100))
            .open()
            .map_err(|error| ObdTransportError::Io(error.to_string()))?;
        let _ = port.clear(serialport::ClearBuffer::All);
        let mut channel = Elm327Channel {
            port,
            port_name: port_name.to_owned(),
        };
        channel.initialize()?;
        Ok(channel)
    }
}

fn device_info(port: SerialPortInfo) -> DeviceInfo {
    let (manufacturer, model, serial_number) = match port.port_type {
        SerialPortType::UsbPort(info) => (info.manufacturer, info.product, info.serial_number),
        SerialPortType::BluetoothPort => (
            Some("Bluetooth serial".into()),
            Some("ELM327-compatible serial adapter (unverified)".into()),
            None,
        ),
        SerialPortType::PciPort => (None, Some("Serial OBD adapter (unverified)".into()), None),
        SerialPortType::Unknown => (None, Some("Serial OBD adapter (unverified)".into()), None),
    };
    DeviceInfo {
        id: DeviceId(port.port_name),
        manufacturer,
        model,
        serial_number,
        firmware_version: None,
        transport: TransportKind::Serial,
        capabilities: DeviceCapabilities {
            can_classic: false,
            can_fd: false,
            iso_tp: true,
            doip: false,
            k_line: false,
            j2534: false,
            voltage_monitoring: false,
            programmable_pins: false,
            channel_count: 1,
        },
    }
}

pub struct Elm327Channel {
    port: Box<dyn SerialPort>,
    port_name: String,
}

impl Elm327Channel {
    pub fn port_name(&self) -> &str {
        &self.port_name
    }

    fn initialize(&mut self) -> Result<(), ObdTransportError> {
        // Reset, disable echo/linefeeds/spaces/headers, select automatic OBD
        // protocol detection, enable automatic CAN formatting and adaptive timing.
        let reset = self.send_command("ATZ", Duration::from_secs(4))?;
        if reset.trim().is_empty() {
            return Err(ObdTransportError::Adapter(
                "ELM327 reset returned no identification response".into(),
            ));
        }
        for command in [
            "ATE0", "ATL0", "ATS0", "ATH0", "ATSP0", "ATCAF1", "ATAT1", "ATST32",
        ] {
            let response = self.send_command(command, Duration::from_secs(2))?;
            if response.contains('?') {
                return Err(ObdTransportError::Adapter(format!(
                    "adapter rejected initialization command {command}"
                )));
            }
        }
        Ok(())
    }

    fn send_command(
        &mut self,
        command: &str,
        timeout: Duration,
    ) -> Result<String, ObdTransportError> {
        let mut wire = command.as_bytes().to_vec();
        wire.push(b'\r');
        self.port
            .write_all(&wire)
            .map_err(|error| ObdTransportError::Io(error.to_string()))?;
        self.port
            .flush()
            .map_err(|error| ObdTransportError::Io(error.to_string()))?;

        let deadline = Instant::now()
            .checked_add(timeout)
            .ok_or_else(|| ObdTransportError::Adapter("timeout is outside clock range".into()))?;
        let mut response = Vec::new();
        let mut buffer = [0_u8; 128];
        while Instant::now() < deadline {
            match self.port.read(&mut buffer) {
                Ok(0) => {}
                Ok(count) => {
                    append_bounded_response(&mut response, &buffer[..count])?;
                    if response.contains(&b'>') {
                        return Ok(String::from_utf8_lossy(&response).into_owned());
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::TimedOut => {}
                Err(error) => return Err(ObdTransportError::Io(error.to_string())),
            }
        }
        if response.is_empty() {
            return Err(ObdTransportError::Timeout);
        }
        Err(ObdTransportError::Timeout)
    }
}

impl ObdTransport for Elm327Channel {
    fn transact(
        &mut self,
        request: &ObdRequest,
        timeout: Duration,
    ) -> Result<ObdResponse, ObdTransportError> {
        let bytes = request.encode()?;
        let mut command = String::with_capacity(bytes.len() * 2);
        for byte in &bytes {
            use std::fmt::Write as _;
            write!(&mut command, "{byte:02X}").expect("writing to String cannot fail");
        }
        let response = self.send_command(&command, timeout)?;
        let payload = parse_elm_response(&response, &command)?;
        Ok(ObdResponse::decode_for_request(request, &payload)?)
    }
}

fn append_bounded_response(
    response: &mut Vec<u8>,
    chunk: &[u8],
) -> Result<(), ObdTransportError> {
    const MAX_RESPONSE_BYTES: usize = 16 * 1024;
    if response.len().saturating_add(chunk.len()) > MAX_RESPONSE_BYTES {
        return Err(ObdTransportError::Adapter(
            "ELM327 response exceeded 16 KiB".into(),
        ));
    }
    response.extend_from_slice(chunk);
    Ok(())
}

fn parse_elm_response(response: &str, command: &str) -> Result<Vec<u8>, ObdTransportError> {
    for line in response.split(['\r', '\n']) {
        let line = line.trim().trim_end_matches('>').trim();
        if line.is_empty()
            || line.eq_ignore_ascii_case(command)
            || line.starts_with("SEARCHING")
            || line.starts_with("BUS INIT")
            || line == "OK"
        {
            continue;
        }
        if [
            "NO DATA",
            "UNABLE TO CONNECT",
            "STOPPED",
            "CAN ERROR",
            "BUS ERROR",
        ]
        .iter()
        .any(|message| line.contains(message))
        {
            return Err(ObdTransportError::Adapter(line.to_owned()));
        }
        let compact: String = line
            .chars()
            .filter(|character| !character.is_whitespace())
            .collect();
        if compact.is_empty()
            || compact.len() % 2 != 0
            || !compact.bytes().all(|b| b.is_ascii_hexdigit())
        {
            continue;
        }
        let bytes = (0..compact.len())
            .step_by(2)
            .map(|index| u8::from_str_radix(&compact[index..index + 2], 16))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| ObdTransportError::Adapter(error.to_string()))?;
        if !bytes.is_empty() {
            return Ok(bytes);
        }
    }
    Err(ObdTransportError::Adapter(
        "ELM327 returned no hexadecimal OBD response".into(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use oae_obd::{ObdMode, ObdRequest};

    #[test]
    fn rejects_oversized_prompt_terminated_chunk() {
        let mut response = Vec::new();
        let mut chunk = vec![b'0'; 16 * 1024 + 1];
        *chunk.last_mut().unwrap() = b'>';
        assert!(matches!(
            append_bounded_response(&mut response, &chunk),
            Err(ObdTransportError::Adapter(_))
        ));
        assert!(response.is_empty());
    }

    #[test]
    fn accepts_response_exactly_at_limit() {
        let mut response = Vec::new();
        let chunk = vec![b'0'; 16 * 1024];
        append_bounded_response(&mut response, &chunk).unwrap();
        assert_eq!(response.len(), 16 * 1024);
    }

    #[test]
    fn discovers_serial_device_as_obd_transport_not_raw_can() {
        let info = device_info(SerialPortInfo {
            port_name: "COM7".into(),
            port_type: SerialPortType::UsbPort(serialport::UsbPortInfo {
                vid: 0x1234,
                pid: 0x5678,
                serial_number: Some("TEST".into()),
                manufacturer: Some("Adapter Vendor".into()),
                product: Some("ELM327".into()),
            }),
        });
        assert_eq!(info.id.0, "COM7");
        assert!(!info.capabilities.can_classic);
        assert!(info.capabilities.iso_tp);
    }

    #[test]
    fn parses_compact_positive_pid_response() {
        assert_eq!(
            parse_elm_response("010C\rSEARCHING...\r410C1AF8\r>", "010C").unwrap(),
            vec![0x41, 0x0C, 0x1A, 0xF8]
        );
    }

    #[test]
    fn parses_spaced_positive_dtc_response() {
        assert_eq!(
            parse_elm_response("43 01 33\r>", "03").unwrap(),
            vec![0x43, 0x01, 0x33]
        );
    }

    #[test]
    fn rejects_no_data_instead_of_returning_an_empty_success() {
        assert!(matches!(
            parse_elm_response("NO DATA\r>", "010C"),
            Err(ObdTransportError::Adapter(_))
        ));
    }

    #[test]
    fn request_is_correlated_with_expected_pid() {
        let request = ObdRequest {
            mode: ObdMode::CurrentData,
            pid: Some(0x0C),
        };
        let response = parse_elm_response("410C1AF8\r>", "010C").unwrap();
        assert_eq!(
            ObdResponse::decode_for_request(&request, &response)
                .unwrap()
                .pid,
            Some(0x0C)
        );
    }
}
