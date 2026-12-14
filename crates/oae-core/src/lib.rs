#![forbid(unsafe_code)]

//! Shared domain types used across OAE Platform components.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DeviceId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub id: DeviceId,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub serial_number: Option<String>,
    pub firmware_version: Option<String>,
    pub transport: TransportKind,
    pub capabilities: DeviceCapabilities,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransportKind {
    SocketCan,
    J2534,
    Usb,
    Serial,
    Ethernet,
    Bluetooth,
    Simulator,
    Unknown,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceCapabilities {
    pub can_classic: bool,
    pub can_fd: bool,
    pub iso_tp: bool,
    pub doip: bool,
    pub k_line: bool,
    pub j2534: bool,
    pub voltage_monitoring: bool,
    pub programmable_pins: bool,
    pub channel_count: u8,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct VehicleIdentity {
    pub vin: Option<String>,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub model_year: Option<u16>,
    pub engine_code: Option<String>,
    pub variant: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EcuIdentity {
    pub logical_name: Option<String>,
    pub address: Option<u32>,
    pub supplier: Option<String>,
    pub hardware_number: Option<String>,
    pub software_number: Option<String>,
    pub calibration_id: Option<String>,
    pub bootloader_id: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationKind {
    ReadOnly,
    Configuration,
    Programming,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SafetyContext {
    pub vehicle_identity_confirmed: bool,
    pub ecu_identity_confirmed: bool,
    pub stable_power_confirmed: bool,
    pub compatibility_verified: bool,
    pub backup_verified: bool,
    pub recovery_plan_verified: bool,
    pub explicit_user_authorization: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SafetyDecision {
    pub allowed: bool,
    pub reasons: Vec<String>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DomainError {
    #[error("VIN must contain exactly 17 uppercase ASCII letters or digits, excluding I, O and Q")]
    InvalidVin,
}

impl VehicleIdentity {
    /// Checks VIN shape only; it does not authenticate or fully decode a vehicle.
    pub fn validate_vin(vin: &str) -> Result<(), DomainError> {
        let valid = vin.len() == 17
            && vin
                .bytes()
                .all(|b| {
                    b.is_ascii_digit()
                        || (b.is_ascii_uppercase() && !matches!(b, b'I' | b'O' | b'Q'))
                });
        if valid {
            Ok(())
        } else {
            Err(DomainError::InvalidVin)
        }
    }
}

impl SafetyContext {
    /// Policy prerequisites only. This does not prove a physical operation is safe.
    pub fn evaluate(&self, operation: OperationKind) -> SafetyDecision {
        let mut reasons = Vec::new();
        if !self.vehicle_identity_confirmed {
            reasons.push("vehicle identity is unconfirmed".into());
        }
        if !self.ecu_identity_confirmed {
            reasons.push("ECU identity is unconfirmed".into());
        }
        if operation != OperationKind::ReadOnly {
            if !self.stable_power_confirmed {
                reasons.push("stable power is unconfirmed".into());
            }
            if !self.compatibility_verified {
                reasons.push("operation compatibility is unverified".into());
            }
            if !self.explicit_user_authorization {
                reasons.push("explicit authorization is missing".into());
            }
        }
        if matches!(
            operation,
            OperationKind::Configuration | OperationKind::Programming
        ) {
            if !self.backup_verified {
                reasons.push("verified backup is missing".into());
            }
            if !self.recovery_plan_verified {
                reasons.push("validated recovery plan is missing".into());
            }
        }
        SafetyDecision {
            allowed: reasons.is_empty(),
            reasons,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_vin_shape() {
        assert!(VehicleIdentity::validate_vin("1HGCM82633A004352").is_ok());
        assert_eq!(
            VehicleIdentity::validate_vin("INVALID"),
            Err(DomainError::InvalidVin)
        );
    }

    #[test]
    fn rejects_lowercase_and_excluded_vin_letters() {
        assert_eq!(
            VehicleIdentity::validate_vin("1hgcm82633a004352"),
            Err(DomainError::InvalidVin)
        );
        assert_eq!(
            VehicleIdentity::validate_vin("1HGCM82633I004352"),
            Err(DomainError::InvalidVin)
        );
        assert_eq!(
            VehicleIdentity::validate_vin("1HGCM82633O004352"),
            Err(DomainError::InvalidVin)
        );
        assert_eq!(
            VehicleIdentity::validate_vin("1HGCM82633Q004352"),
            Err(DomainError::InvalidVin)
        );
    }

    #[test]
    fn programming_is_default_deny() {
        let result = SafetyContext::default().evaluate(OperationKind::Programming);
        assert!(!result.allowed);
        assert_eq!(result.reasons.len(), 7);
    }

    #[test]
    fn configuration_requires_backup_and_recovery() {
        let result = SafetyContext {
            vehicle_identity_confirmed: true,
            ecu_identity_confirmed: true,
            stable_power_confirmed: true,
            compatibility_verified: true,
            explicit_user_authorization: true,
            ..SafetyContext::default()
        }
        .evaluate(OperationKind::Configuration);
        assert!(!result.allowed);
        assert!(result
            .reasons
            .iter()
            .any(|reason| reason.contains("backup")));
        assert!(result
            .reasons
            .iter()
            .any(|reason| reason.contains("recovery")));
    }

    #[test]
    fn read_only_still_requires_identity() {
        let result = SafetyContext::default().evaluate(OperationKind::ReadOnly);
        assert!(!result.allowed);
        assert_eq!(result.reasons.len(), 2);
    }
}
