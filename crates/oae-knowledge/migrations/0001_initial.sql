PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS source_artifacts (
    source_id TEXT PRIMARY KEY,
    repository TEXT NOT NULL,
    revision TEXT NOT NULL,
    source_path TEXT NOT NULL,
    sha256 TEXT NOT NULL,
    license_id TEXT NOT NULL,
    license_review_status TEXT NOT NULL CHECK (license_review_status IN ('pending','approved','restricted','rejected')),
    acquired_at TEXT NOT NULL,
    raw_content_uri TEXT NOT NULL,
    UNIQUE(repository, revision, source_path)
);

CREATE TABLE IF NOT EXISTS vehicle_manufacturers (
    manufacturer_id TEXT PRIMARY KEY,
    legal_name TEXT NOT NULL,
    country_code TEXT
);

CREATE TABLE IF NOT EXISTS vehicle_platforms (
    platform_id TEXT PRIMARY KEY,
    manufacturer_id TEXT NOT NULL REFERENCES vehicle_manufacturers(manufacturer_id),
    platform_name TEXT NOT NULL,
    production_start_year INTEGER,
    production_end_year INTEGER,
    source_id TEXT REFERENCES source_artifacts(source_id)
);

CREATE TABLE IF NOT EXISTS vehicle_variants (
    variant_id TEXT PRIMARY KEY,
    platform_id TEXT NOT NULL REFERENCES vehicle_platforms(platform_id),
    model_name TEXT NOT NULL,
    model_year_start INTEGER,
    model_year_end INTEGER,
    market_code TEXT,
    powertrain_code TEXT,
    trim_code TEXT,
    production_breakpoint TEXT,
    applicability_notes TEXT,
    source_id TEXT REFERENCES source_artifacts(source_id)
);

CREATE TABLE IF NOT EXISTS ecu_variants (
    ecu_variant_id TEXT PRIMARY KEY,
    supplier TEXT,
    logical_role TEXT NOT NULL,
    hardware_number TEXT,
    software_number TEXT,
    calibration_id TEXT,
    bootloader_id TEXT,
    protocol_family TEXT,
    source_id TEXT REFERENCES source_artifacts(source_id)
);

CREATE TABLE IF NOT EXISTS vehicle_ecu_applicability (
    applicability_id TEXT PRIMARY KEY,
    variant_id TEXT NOT NULL REFERENCES vehicle_variants(variant_id),
    ecu_variant_id TEXT NOT NULL REFERENCES ecu_variants(ecu_variant_id),
    network_id TEXT,
    address_tx INTEGER,
    address_rx INTEGER,
    applicability_notes TEXT,
    source_id TEXT REFERENCES source_artifacts(source_id),
    UNIQUE(variant_id, ecu_variant_id, network_id, address_tx, address_rx)
);

CREATE TABLE IF NOT EXISTS network_profiles (
    network_id TEXT PRIMARY KEY,
    variant_id TEXT REFERENCES vehicle_variants(variant_id),
    network_name TEXT NOT NULL,
    protocol TEXT NOT NULL,
    nominal_bitrate INTEGER,
    data_bitrate INTEGER,
    addressing_mode TEXT,
    dbc_source_id TEXT REFERENCES source_artifacts(source_id),
    applicability_notes TEXT
);

CREATE TABLE IF NOT EXISTS diagnostic_definitions (
    definition_id TEXT PRIMARY KEY,
    ecu_variant_id TEXT REFERENCES ecu_variants(ecu_variant_id),
    protocol TEXT NOT NULL,
    service_id INTEGER,
    subfunction INTEGER,
    definition_name TEXT NOT NULL,
    request_schema TEXT,
    response_schema TEXT,
    source_id TEXT REFERENCES source_artifacts(source_id)
);

CREATE TABLE IF NOT EXISTS diagnostic_dids (
    did_id TEXT PRIMARY KEY,
    ecu_variant_id TEXT NOT NULL REFERENCES ecu_variants(ecu_variant_id),
    did_code INTEGER NOT NULL,
    did_name TEXT NOT NULL,
    data_type TEXT,
    byte_order TEXT,
    scaling TEXT,
    source_id TEXT NOT NULL REFERENCES source_artifacts(source_id),
    UNIQUE(ecu_variant_id, did_code, source_id)
);

CREATE TABLE IF NOT EXISTS dtc_definitions (
    dtc_id TEXT PRIMARY KEY,
    ecu_variant_id TEXT REFERENCES ecu_variants(ecu_variant_id),
    dtc_code TEXT NOT NULL,
    description TEXT NOT NULL,
    failure_type TEXT,
    status_mask INTEGER,
    source_id TEXT NOT NULL REFERENCES source_artifacts(source_id)
);

CREATE TABLE IF NOT EXISTS firmware_artifacts (
    firmware_id TEXT PRIMARY KEY,
    ecu_variant_id TEXT REFERENCES ecu_variants(ecu_variant_id),
    artifact_format TEXT NOT NULL,
    file_sha256 TEXT NOT NULL,
    byte_length INTEGER NOT NULL,
    hardware_number TEXT,
    software_number TEXT,
    calibration_id TEXT,
    license_status TEXT NOT NULL,
    source_id TEXT NOT NULL REFERENCES source_artifacts(source_id)
);

CREATE TABLE IF NOT EXISTS flash_regions (
    region_id TEXT PRIMARY KEY,
    firmware_id TEXT NOT NULL REFERENCES firmware_artifacts(firmware_id),
    region_name TEXT NOT NULL,
    start_address TEXT NOT NULL,
    byte_length INTEGER NOT NULL,
    erase_block_size INTEGER,
    write_granularity INTEGER,
    checksum_type TEXT,
    signature_required INTEGER NOT NULL DEFAULT 0,
    source_id TEXT NOT NULL REFERENCES source_artifacts(source_id)
);

CREATE TABLE IF NOT EXISTS pinout_definitions (
    pinout_id TEXT PRIMARY KEY,
    variant_id TEXT REFERENCES vehicle_variants(variant_id),
    connector_name TEXT NOT NULL,
    pin_number TEXT NOT NULL,
    signal_name TEXT NOT NULL,
    voltage_class TEXT,
    direction TEXT,
    source_id TEXT NOT NULL REFERENCES source_artifacts(source_id)
);

CREATE TABLE IF NOT EXISTS vci_devices (
    vci_id TEXT PRIMARY KEY,
    manufacturer TEXT NOT NULL,
    model TEXT NOT NULL,
    hardware_revision TEXT,
    firmware_revision TEXT,
    driver_name TEXT,
    driver_version TEXT,
    license_status TEXT
);

CREATE TABLE IF NOT EXISTS vci_capabilities (
    vci_id TEXT NOT NULL REFERENCES vci_devices(vci_id),
    capability TEXT NOT NULL,
    operating_system TEXT,
    tested_version TEXT,
    source_id TEXT REFERENCES source_artifacts(source_id),
    PRIMARY KEY(vci_id, capability, operating_system, tested_version)
);

CREATE TABLE IF NOT EXISTS compatibility_claims (
    claim_id TEXT PRIMARY KEY,
    variant_id TEXT REFERENCES vehicle_variants(variant_id),
    ecu_variant_id TEXT REFERENCES ecu_variants(ecu_variant_id),
    vci_id TEXT REFERENCES vci_devices(vci_id),
    operation TEXT NOT NULL,
    evidence_level TEXT NOT NULL CHECK (evidence_level IN ('proposed','reviewed','simulated','hardware_tested','vehicle_tested','oem_validated')),
    status TEXT NOT NULL CHECK (status IN ('supported','unsupported','unknown','deprecated')),
    source_id TEXT REFERENCES source_artifacts(source_id),
    applicability_notes TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS evidence_events (
    evidence_id TEXT PRIMARY KEY,
    claim_id TEXT REFERENCES compatibility_claims(claim_id),
    event_type TEXT NOT NULL,
    description TEXT NOT NULL,
    tested_at TEXT,
    adapter_identity TEXT,
    ecu_hardware_number TEXT,
    ecu_software_number TEXT,
    vehicle_variant TEXT,
    code_commit TEXT,
    source_reference TEXT,
    recorded_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_vehicle_variants_platform_year
    ON vehicle_variants(platform_id, model_year_start, model_year_end);
CREATE INDEX IF NOT EXISTS idx_ecu_numbers
    ON ecu_variants(hardware_number, software_number, calibration_id);
CREATE INDEX IF NOT EXISTS idx_did_ecu_code
    ON diagnostic_dids(ecu_variant_id, did_code);
CREATE INDEX IF NOT EXISTS idx_dtc_code
    ON dtc_definitions(dtc_code);
CREATE INDEX IF NOT EXISTS idx_claims_variant_operation
    ON compatibility_claims(variant_id, operation, evidence_level);
CREATE INDEX IF NOT EXISTS idx_source_hash
    ON source_artifacts(sha256);

CREATE TRIGGER IF NOT EXISTS evidence_events_no_update
BEFORE UPDATE ON evidence_events BEGIN
    SELECT RAISE(ABORT, 'evidence events are append-only');
END;
CREATE TRIGGER IF NOT EXISTS evidence_events_no_delete
BEFORE DELETE ON evidence_events BEGIN
    SELECT RAISE(ABORT, 'evidence events are append-only');
END;

CREATE TRIGGER IF NOT EXISTS source_artifacts_no_update
BEFORE UPDATE ON source_artifacts BEGIN
    SELECT RAISE(ABORT, 'source artifacts are immutable; add a new revision');
END;
CREATE TRIGGER IF NOT EXISTS source_artifacts_no_delete
BEFORE DELETE ON source_artifacts BEGIN
    SELECT RAISE(ABORT, 'source artifacts are immutable');
END;
