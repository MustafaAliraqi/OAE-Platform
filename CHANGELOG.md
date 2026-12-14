# Changelog

All notable changes to OAE Platform will be documented here.

## Unreleased

### Added
- Rust workspace foundation with core domain, CAN, adapter contracts, ISO-TP, UDS and OBD-II primitives.
- Classical CAN ISO-TP receive-side reassembly with sequence validation, payload bounds, reset handling and regression tests.
- ISO-TP STmin decoding for millisecond and microsecond encodings with reserved-value rejection.
- Request-aware OBD-II PID response correlation.
- UDS ReadDTCInformation request validation for supported subfunctions 0x01 and 0x02.
- Intel HEX control-record address validation.
- Configuration-change safety prerequisites for verified backup and recovery.
- Detailed implementation audit, missing-data acquisition plan, standards register and provenance requirements.
- Release workflow quality gate and uniquely named platform artifacts.

### Fixed
- Applied the exact formatting corrections reported by the first audit CI run; rerun the workflow on the updated branch before merge.
- CI formatting failure in the ISO-TP reassembly implementation.
- Release artifact filename collision between Linux and macOS executables.
- Release workflow previously skipped explicit test/lint quality checks before packaging.

### Not yet implemented
- Physical VCI drivers and real hardware validation.
- Timed ISO-TP sessions, transmit flow-control scheduling and UDS timing/workflows.
- Complete OBD-II coverage and OEM diagnostic profiles.
- Sandboxed plugin runtime.
- Desktop UI and production packaging.
- Calibration map engine and complete firmware analysis.
- Controlled ECU programming, backup and recovery workflows.
- Project license confirmation, SBOM and public release.
