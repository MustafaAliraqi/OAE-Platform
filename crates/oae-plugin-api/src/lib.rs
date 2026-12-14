#![forbid(unsafe_code)]

//! Plugin manifest schema and permission validation.
//! Runtime loading and sandbox enforcement are intentionally separate components.

use std::collections::HashSet;

use semver::Version;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginManifest {
    pub manifest_version: u16,
    pub id: String,
    pub name: String,
    pub version: String,
    pub api_version: String,
    pub kind: PluginKind,
    #[serde(default)]
    pub permissions: Vec<PluginPermission>,
    #[serde(default)]
    pub platforms: Vec<String>,
    #[serde(default)]
    pub capabilities: PluginCapabilities,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginKind {
    WasmData,
    NativeDriver,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginPermission {
    HardwareAccess,
    NetworkAccess,
    FilesystemRead,
    FilesystemWrite,
    ProcessExecution,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginCapabilities {
    pub can_classic: bool,
    pub can_fd: bool,
    pub doip: bool,
    pub k_line: bool,
    pub j2534: bool,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ManifestError {
    #[error("manifest version is unsupported")]
    UnsupportedManifestVersion,
    #[error("plugin id must be reverse-domain style, lowercase and non-empty")]
    InvalidPluginId,
    #[error("plugin name is empty")]
    EmptyName,
    #[error("plugin version is not valid semantic versioning")]
    InvalidVersion,
    #[error("plugin API version is not valid semantic versioning")]
    InvalidApiVersion,
    #[error("duplicate plugin permission: {0:?}")]
    DuplicatePermission(PluginPermission),
    #[error("WASM data plugins cannot request hardware or process execution permissions")]
    ForbiddenWasmPermission,
    #[error("native driver plugins must explicitly request hardware access")]
    NativeDriverNeedsHardwarePermission,
    #[error("plugin manifest JSON is invalid: {0}")]
    Json(String),
}

impl PluginManifest {
    pub fn from_json(input: &str) -> Result<Self, ManifestError> {
        let manifest: Self = serde_json::from_str(input)
            .map_err(|error| ManifestError::Json(error.to_string()))?;
        manifest.validate()?;
        Ok(manifest)
    }

    pub fn to_json(&self) -> Result<String, ManifestError> {
        self.validate()?;
        serde_json::to_string_pretty(self)
            .map_err(|error| ManifestError::Json(error.to_string()))
    }

    pub fn validate(&self) -> Result<(), ManifestError> {
        if self.manifest_version != 1 {
            return Err(ManifestError::UnsupportedManifestVersion);
        }
        if !valid_plugin_id(&self.id) {
            return Err(ManifestError::InvalidPluginId);
        }
        if self.name.trim().is_empty() {
            return Err(ManifestError::EmptyName);
        }
        Version::parse(&self.version).map_err(|_| ManifestError::InvalidVersion)?;
        Version::parse(&self.api_version).map_err(|_| ManifestError::InvalidApiVersion)?;

        let mut permissions = HashSet::new();
        for permission in &self.permissions {
            if !permissions.insert(*permission) {
                return Err(ManifestError::DuplicatePermission(*permission));
            }
        }

        match self.kind {
            PluginKind::WasmData => {
                if self.permissions.iter().any(|permission| {
                    matches!(
                        permission,
                        PluginPermission::HardwareAccess | PluginPermission::ProcessExecution
                    )
                }) {
                    return Err(ManifestError::ForbiddenWasmPermission);
                }
            }
            PluginKind::NativeDriver => {
                if !permissions.contains(&PluginPermission::HardwareAccess) {
                    return Err(ManifestError::NativeDriverNeedsHardwarePermission);
                }
            }
        }
        Ok(())
    }
}

fn valid_plugin_id(id: &str) -> bool {
    if id.trim().is_empty() || id != id.to_ascii_lowercase() {
        return false;
    }
    let segments: Vec<&str> = id.split('.').collect();
    segments.len() >= 2
        && segments.iter().all(|segment| {
            !segment.is_empty()
                && segment
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
                && segment.as_bytes()[0].is_ascii_alphanumeric()
                && segment.as_bytes()[segment.len() - 1].is_ascii_alphanumeric()
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wasm_manifest() -> PluginManifest {
        PluginManifest {
            manifest_version: 1,
            id: "org.oae.example-parser".into(),
            name: "Example Parser".into(),
            version: "0.1.0".into(),
            api_version: "1.0.0".into(),
            kind: PluginKind::WasmData,
            permissions: vec![PluginPermission::FilesystemRead],
            platforms: vec!["any".into()],
            capabilities: PluginCapabilities::default(),
        }
    }

    #[test]
    fn accepts_minimal_wasm_manifest() {
        assert!(wasm_manifest().validate().is_ok());
    }

    #[test]
    fn rejects_hardware_access_for_wasm_data_plugin() {
        let mut manifest = wasm_manifest();
        manifest.permissions.push(PluginPermission::HardwareAccess);
        assert_eq!(
            manifest.validate(),
            Err(ManifestError::ForbiddenWasmPermission)
        );
    }

    #[test]
    fn native_driver_requires_hardware_permission() {
        let mut manifest = wasm_manifest();
        manifest.kind = PluginKind::NativeDriver;
        assert_eq!(
            manifest.validate(),
            Err(ManifestError::NativeDriverNeedsHardwarePermission)
        );
    }

    #[test]
    fn rejects_non_semver_version() {
        let mut manifest = wasm_manifest();
        manifest.version = "latest".into();
        assert_eq!(manifest.validate(), Err(ManifestError::InvalidVersion));
    }

    #[test]
    fn manifest_json_round_trip() {
        let manifest = wasm_manifest();
        let encoded = manifest.to_json().unwrap();
        assert_eq!(PluginManifest::from_json(&encoded).unwrap(), manifest);
    }
}
