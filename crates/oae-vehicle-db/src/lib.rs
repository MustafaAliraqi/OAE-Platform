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
    #[serde(default)]
    pub reviewed_by: Option<String>,
    #[serde(default)]
    pub reviewed_at: Option<String>,
    #[serde(default)]
    pub simulator: Option<String>,
    #[serde(default)]
    pub code_commit: Option<String>,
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
    #[error("duplicate protocol in ECU profile: {0:?}")]
    DuplicateProtocol(ProtocolKind),
    #[error("duplicate evidence identifier: {0}")]
    DuplicateEvidenceId(String),
    #[error("evidence date must be a real YYYY-MM-DD date: {0}")]
    InvalidEvidenceDate(String),
    #[error("reviewed capability lacks reviewer and review date: {0:?}")]
    MissingReviewMetadata(OperationKind),
    #[error("simulated capability lacks simulator, code commit, date or method: {0:?}")]
    IncompleteSimulationEvidence(OperationKind),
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
        for variant in &self.variants {
            require_non_empty(variant, "variants[]")?;
        }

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
            validate_optional_text(&ecu.supplier, "ecu.supplier")?;
            for number in ecu.hardware_numbers.iter().chain(&ecu.software_numbers) {
                require_non_empty(number, "ecu.hardware_or_software_number")?;
            }
            let mut protocols = HashSet::new();
            for protocol in &ecu.protocols {
                if !protocols.insert(*protocol) {
                    return Err(ProfileError::DuplicateProtocol(*protocol));
                }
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

fn validate_optional_text(value: &Option<String>, field: &'static str) -> Result<(), ProfileError> {
    if let Some(text) = value {
        require_non_empty(text, field)?;
    }
    Ok(())
}

fn is_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes[..4].iter().all(u8::is_ascii_digit)
        || !bytes[5..7].iter().all(u8::is_ascii_digit)
        || !bytes[8..].iter().all(u8::is_ascii_digit)
    {
        return false;
    }

    let Ok(year) = value[..4].parse::<u16>() else {
        return false;
    };
    let Ok(month) = value[5..7].parse::<u8>() else {
        return false;
    };
    let Ok(day) = value[8..].parse::<u8>() else {
        return false;
    };
    if year == 0 || !(1..=12).contains(&month) {
        return false;
    }

    let leap_year = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap_year => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days_in_month).contains(&day)
}

fn validate_operations(ecu: &EcuProfile) -> Result<(), ProfileError> {
    let mut operations = HashSet::new();
    let mut evidence_ids = HashSet::new();
    for capability in &ecu.operations {
        if !operations.insert(capability.operation) {
            return Err(ProfileError::DuplicateOperation(capability.operation));
        }
        for limitation in &capability.limitations {
            require_non_empty(limitation, "operation.limitations[]")?;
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
        for item in &capability.evidence {
            if !evidence_ids.insert(&item.evidence_id) {
                return Err(ProfileError::DuplicateEvidenceId(item.evidence_id.clone()));
            }
            for date in [&item.tested_at, &item.reviewed_at].into_iter().flatten() {
                if !is_iso_date(date) {
                    return Err(ProfileError::InvalidEvidenceDate(date.clone()));
                }
            }
            validate_optional_text(&item.vehicle_variant, "evidence.vehicle_variant")?;
            validate_optional_text(&item.ecu_hardware_number, "evidence.ecu_hardware_number")?;
            validate_optional_text(&item.ecu_software_number, "evidence.ecu_software_number")?;
            validate_optional_text(&item.adapter, "evidence.adapter")?;
            validate_optional_text(&item.test_method, "evidence.test_method")?;
            validate_optional_text(&item.source_reference, "evidence.source_reference")?;
            validate_optional_text(&item.reviewed_by, "evidence.reviewed_by")?;
            validate_optional_text(&item.simulator, "evidence.simulator")?;
            validate_optional_text(&item.code_commit, "evidence.code_commit")?;
        }
        if capability.level == EvidenceLevel::Reviewed
            && !capability.evidence.iter().any(|item| {
                has_text(&item.reviewed_by) && item.reviewed_at.as_deref().is_some_and(is_iso_date)
            })
        {
            return Err(ProfileError::MissingReviewMetadata(capability.operation));
        }

        if capability.level == EvidenceLevel::Simulated
            && !capability.evidence.iter().any(|item| {
                has_text(&item.tested_at)
                    && has_text(&item.test_method)
                    && has_text(&item.simulator)
                    && has_text(&item.code_commit)
            })
        {
            return Err(ProfileError::IncompleteSimulationEvidence(
                capability.operation,
            ));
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
                        reviewed_by: None,
                        reviewed_at: None,
                        simulator: None,
                        code_commit: None,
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
    fn rejects_invalid_evidence_calendar_dates() {
        let mut profile = sample();
        profile.ecu_profiles[0].operations[0].evidence[0].tested_at = Some("2026-02-30".into());
        assert_eq!(
            profile.validate(),
            Err(ProfileError::InvalidEvidenceDate("2026-02-30".into()))
        );
    }

    #[test]
    fn rejects_duplicate_evidence_identifiers() {
        let mut profile = sample();
        let mut duplicate = profile.ecu_profiles[0].operations[0].evidence[0].clone();
        duplicate.description = "Second record with duplicated ID".into();
        profile.ecu_profiles[0].operations[0]
            .evidence
            .push(duplicate);
        assert_eq!(
            profile.validate(),
            Err(ProfileError::DuplicateEvidenceId("test-001".into()))
        );
    }

    #[test]
    fn proposed_capability_still_rejects_blank_limitations() {
        let mut profile = sample();
        let capability = &mut profile.ecu_profiles[0].operations[0];
        capability.level = EvidenceLevel::Proposed;
        capability.evidence.clear();
        capability.limitations = vec!["   ".into()];

        assert_eq!(
            profile.validate(),
            Err(ProfileError::EmptyField("operation.limitations[]"))
        );
    }

    #[test]
    fn reviewed_claim_requires_reviewer_and_review_date() {
        let mut profile = sample();
        profile.ecu_profiles[0].operations[0].level = EvidenceLevel::Reviewed;
        profile.ecu_profiles[0].operations[0].evidence[0].reviewed_by = None;
        assert_eq!(
            profile.validate(),
            Err(ProfileError::MissingReviewMetadata(OperationKind::ReadDtc))
        );
    }

    #[test]
    fn simulated_claim_requires_simulator_and_code_commit() {
        let mut profile = sample();
        profile.ecu_profiles[0].operations[0].level = EvidenceLevel::Simulated;
        assert_eq!(
            profile.validate(),
            Err(ProfileError::IncompleteSimulationEvidence(
                OperationKind::ReadDtc
            ))
        );
    }

    #[test]
    fn json_round_trip_preserves_profile() {
        let profile = sample();
        let encoded = profile.to_json().unwrap();
        assert_eq!(VehicleProfile::from_json(&encoded).unwrap(), profile);
    }
}
