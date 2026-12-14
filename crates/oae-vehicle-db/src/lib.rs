#![forbid(unsafe_code)]

//! Versioned, evidence-backed vehicle and ECU profile schema.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VehicleProfile {
    pub schema_version: u16,
    pub profile_id: String,
    pub manufacturer: String,
    pub platform: String,
    pub model: String,
    pub model_years: YearRange,
    #[serde(default)]
    pub variants: Vec<String>,
    #[serde(default)]
    pub ecu_profiles: Vec<EcuProfile>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct YearRange {
    pub first: u16,
    pub last: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EcuProfile {
    pub profile_id: String,
    pub logical_name: String,
    pub supplier: Option<String>,
    #[serde(default)]
    pub hardware_numbers: Vec<String>,
    #[serde(default)]
    pub software_numbers: Vec<String>,
    #[serde(default)]
    pub protocols: Vec<ProtocolKind>,
    #[serde(default)]
    pub operations: Vec<OperationCapability>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolKind {
    ObdIi,
    Uds,
    Kwp2000,
    J1939,
    DoIp,
    ProprietaryDocumented,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationKind {
    Identify,
    ReadDtc,
    ReadData,
    Coding,
    Adaptation,
    ProgrammingRead,
    ProgrammingWrite,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceLevel {
    Proposed,
    Reviewed,
    Simulated,
    HardwareTested,
    VehicleTested,
    OemValidated,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationCapability {
    pub operation: OperationKind,
    pub level: EvidenceLevel,
    #[serde(default)]
    pub evidence: Vec<TestEvidence>,
    #[serde(default)]
    pub limitations: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestEvidence {
    pub evidence_id: String,
    pub description: String,
    pub tested_at: Option<String>,
    pub vehicle_variant: Option<String>,
    pub ecu_hardware_number: Option<String>,
    pub ecu_software_number: Option<String>,
    pub adapter: Option<String>,
    pub test_method: Option<String>,
    pub source_reference: Option<String>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ProfileError {
    #[error("unsupported vehicle profile schema version: {0}")]
    UnsupportedSchemaVersion(u16),
    #[error("required profile field is empty: {0}")]
    EmptyField(&'static str),
    #[error("invalid model year range")]
    InvalidYearRange,
    #[error("duplicate ECU profile identifier: {0}")]
    DuplicateEcuProfile(String),
    #[error("duplicate operation capability: {0:?}")]
    DuplicateOperation(OperationKind),
    #[error("non-proposed capability requires evidence: {0:?}")]
    MissingEvidence(OperationKind),
    #[error("evidence record is missing its identifier or description: {0:?}")]
    IncompleteEvidenceRecord(OperationKind),
    #[error(
        "hardware/vehicle tested capability lacks date, method, adapter or ECU identity: {0:?}"
    )]
    IncompleteTestEvidence(OperationKind),
    #[error("OEM-validated capability requires a source reference: {0:?}")]
    MissingOemSource(OperationKind),
    #[error("profile JSON is invalid: {0}")]
    Json(String),
}

impl VehicleProfile {
    pub fn validate(&self) -> Result<(), ProfileError> {
        if self.schema_version != 1 {
            return Err(ProfileError::UnsupportedSchemaVersion(self.schema_version));
        }
        require_non_empty(&self.profile_id, "profile_id")?;
        require_non_empty(&self.manufacturer, "manufacturer")?;
        require_non_empty(&self.platform, "platform")?;
        require_non_empty(&self.model, "model")?;

        if self.model_years.first < 1886
            || self.model_years.last > 2100
            || self.model_years.first > self.model_years.last
        {
            return Err(ProfileError::InvalidYearRange);
        }

        let mut ecu_ids = HashSet::new();
        for ecu in &self.ecu_profiles {
            require_non_empty(&ecu.profile_id, "ecu.profile_id")?;
            require_non_empty(&ecu.logical_name, "ecu.logical_name")?;
            if !ecu_ids.insert(&ecu.profile_id) {
                return Err(ProfileError::DuplicateEcuProfile(ecu.profile_id.clone()));
            }
            validate_operations(ecu)?;
        }
        Ok(())
    }

    pub fn from_json(input: &str) -> Result<Self, ProfileError> {
        let profile: Self =
            serde_json::from_str(input).map_err(|error| ProfileError::Json(error.to_string()))?;
        profile.validate()?;
        Ok(profile)
    }

    pub fn to_json(&self) -> Result<String, ProfileError> {
        self.validate()?;
        serde_json::to_string_pretty(self).map_err(|error| ProfileError::Json(error.to_string()))
    }
}

fn require_non_empty(value: &str, field: &'static str) -> Result<(), ProfileError> {
    if value.trim().is_empty() {
        Err(ProfileError::EmptyField(field))
    } else {
        Ok(())
    }
}

fn has_text(value: &Option<String>) -> bool {
    value.as_ref().is_some_and(|text| !text.trim().is_empty())
}

fn validate_operations(ecu: &EcuProfile) -> Result<(), ProfileError> {
    let mut operations = HashSet::new();
    for capability in &ecu.operations {
        if !operations.insert(capability.operation) {
            return Err(ProfileError::DuplicateOperation(capability.operation));
        }
        if capability.level == EvidenceLevel::Proposed {
            continue;
        }
        if capability.evidence.is_empty() {
            return Err(ProfileError::MissingEvidence(capability.operation));
        }
        if capability
            .evidence
            .iter()
            .any(|item| item.evidence_id.trim().is_empty() || item.description.trim().is_empty())
        {
            return Err(ProfileError::IncompleteEvidenceRecord(capability.operation));
        }

        if capability.level >= EvidenceLevel::HardwareTested
            && !capability.evidence.iter().any(|item| {
                has_text(&item.tested_at)
                    && has_text(&item.test_method)
                    && has_text(&item.adapter)
                    && has_text(&item.ecu_hardware_number)
            })
        {
            return Err(ProfileError::IncompleteTestEvidence(capability.operation));
        }

        if capability.level >= EvidenceLevel::VehicleTested
            && !capability.evidence.iter().any(|item| {
                has_text(&item.vehicle_variant)
                    && has_text(&item.ecu_hardware_number)
                    && has_text(&item.ecu_software_number)
                    && has_text(&item.adapter)
                    && has_text(&item.tested_at)
                    && has_text(&item.test_method)
            })
        {
            return Err(ProfileError::IncompleteTestEvidence(capability.operation));
        }

        if capability.level == EvidenceLevel::OemValidated
            && !capability
                .evidence
                .iter()
                .any(|item| has_text(&item.source_reference))
        {
            return Err(ProfileError::MissingOemSource(capability.operation));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> VehicleProfile {
        VehicleProfile {
            schema_version: 1,
            profile_id: "example.make.platform.model".into(),
            manufacturer: "Example Motors".into(),
            platform: "P1".into(),
            model: "Example".into(),
            model_years: YearRange {
                first: 2018,
                last: 2022,
            },
            variants: vec!["2.0 petrol".into()],
            ecu_profiles: vec![EcuProfile {
                profile_id: "example.ecm.001".into(),
                logical_name: "EngineControl".into(),
                supplier: Some("Example Supplier".into()),
                hardware_numbers: vec!["HW-001".into()],
                software_numbers: vec!["SW-001".into()],
                protocols: vec![ProtocolKind::Uds],
                operations: vec![OperationCapability {
                    operation: OperationKind::ReadDtc,
                    level: EvidenceLevel::VehicleTested,
                    evidence: vec![TestEvidence {
                        evidence_id: "test-001".into(),
                        description: "Read DTC on controlled test vehicle".into(),
                        tested_at: Some("2026-12-14".into()),
                        vehicle_variant: Some("2.0 petrol".into()),
                        ecu_hardware_number: Some("HW-001".into()),
                        ecu_software_number: Some("SW-001".into()),
                        adapter: Some("Test VCI".into()),
                        test_method: Some("Workshop validation".into()),
                        source_reference: None,
                    }],
                    limitations: vec![],
                }],
            }],
        }
    }

    #[test]
    fn validates_evidence_backed_profile() {
        assert!(sample().validate().is_ok());
    }

    #[test]
    fn rejects_unsupported_schema_version() {
        let mut profile = sample();
        profile.schema_version = 2;
        assert_eq!(
            profile.validate(),
            Err(ProfileError::UnsupportedSchemaVersion(2))
        );
    }

    #[test]
    fn rejects_vehicle_test_claim_without_evidence() {
        let mut profile = sample();
        profile.ecu_profiles[0].operations[0].evidence.clear();
        assert_eq!(
            profile.validate(),
            Err(ProfileError::MissingEvidence(OperationKind::ReadDtc))
        );
    }

    #[test]
    fn rejects_vehicle_test_without_ecu_software_identity() {
        let mut profile = sample();
        profile.ecu_profiles[0].operations[0].evidence[0].ecu_software_number = None;
        assert_eq!(
            profile.validate(),
            Err(ProfileError::IncompleteTestEvidence(OperationKind::ReadDtc))
        );
    }

    #[test]
    fn rejects_duplicate_ecu_profiles() {
        let mut profile = sample();
        profile.ecu_profiles.push(profile.ecu_profiles[0].clone());
        assert_eq!(
            profile.validate(),
            Err(ProfileError::DuplicateEcuProfile("example.ecm.001".into()))
        );
    }

    #[test]
    fn json_round_trip_preserves_profile() {
        let profile = sample();
        let encoded = profile.to_json().unwrap();
        assert_eq!(VehicleProfile::from_json(&encoded).unwrap(), profile);
    }
}
