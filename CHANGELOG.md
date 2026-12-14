# Changelog

All notable changes to OAE Platform will be documented here.

## Unreleased

### Added
- Rust workspace foundation with core domain, CAN, adapter contracts, ISO-TP, UDS and OBD-II primitives.
- Classical CAN ISO-TP receive-side reassembly with sequence-number validation, padding truncation, reset handling and regression tests.
- Read-only Intel HEX parsing and binary image diffing.
- Evidence-backed vehicle/ECU profile schema and plugin manifest validation.
- Deterministic virtual ECU and CLI tools for validation and inspection.
- Cross-platform GitHub Actions quality checks and example smoke tests.
- Expanded roadmap with explicit acceptance criteria and hardware-validation boundaries.

### Not yet implemented
- Physical VCI drivers and real hardware validation.
- Timed ISO-TP sessions, transmit flow-control scheduling and UDS timing/workflows.
- Full OBD-II coverage and OEM diagnostic profiles.
- Sandboxed plugin runtime.
- Desktop UI and production packaging.
- Calibration map engine and complete firmware analysis.
- Controlled ECU programming, backup and recovery workflows.
- Project license confirmation and public release.
