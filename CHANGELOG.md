# Changelog

All notable changes to OAE Platform will be documented here.

## Unreleased

### Added
- Raise the declared Rust MSRV from 1.75 to 1.85 after CI showed the resolved clap 4.6.10 manifest requires Cargo Edition 2024 support.
- Explicit roadmap with verified implementation boundaries, ordered engineering phases, external data dependencies and safety acceptance gates.
- Rust workspace foundation with core domain, CAN, adapter contracts, ISO-TP, UDS and OBD-II primitives.
- Classical CAN ISO-TP receive-side reassembly with sequence validation, payload bounds, reset handling and regression tests.
- Deterministic ISO-TP transmit state machine with Flow Control CTS/WAIT/OVERFLOW handling, STmin pacing, block-size enforcement, WAIT limits and N_Bs timeout checks.
- Deterministic in-memory virtual CAN bus with filters, source identity, logical timestamps and drop/duplicate fault injection.
- MIT project license and matching Cargo workspace license metadata.
- ISO-TP STmin decoding for millisecond and microsecond encodings with reserved-value rejection.
- Request-aware OBD-II PID response correlation.
- UDS ReadDTCInformation request validation for supported subfunctions 0x01 and 0x02.
- UDS transaction manager over a pluggable complete-payload channel, including P2/P2* timeouts, NRC 0x78 continuation, bounded pending responses, response echo checks and session timing negotiation.
- Bounded virtual CAN endpoint queues with atomic overflow rejection.
- OBD-II supported-PID bitmap decoding for aligned 0x00–0xE0 ranges, with a u16 continuation marker to avoid 0x100 wraparound; strict input-length checks for implemented standard PID decoders.
- Classical CAN ISO-TP adapter over CanChannel, integrated with UdsClient; includes N_Bs/N_Cr, Flow Control, block-size and STmin handling.
- VirtualCanNetwork and VirtualCanChannel implementing CanChannel, plus VirtualEcuNode and UDS request decoding/response encoding.
- End-to-end integration test across UdsClient, ISO-TP, virtual CAN and the synthetic virtual ECU, including a multi-frame VIN-shaped payload response.
- Vehicle profile validation for duplicate evidence/protocol IDs, real calendar dates, review metadata and simulator/code-commit provenance; replace the simulator's example VIN with an explicitly synthetic zero-filled payload.
- Intel HEX control-record address validation.
- Configuration-change safety prerequisites for verified backup and recovery.
- Detailed implementation audit, missing-data acquisition plan, standards register and provenance requirements.
- Release workflow quality gate and uniquely named platform artifacts.

### Fixed
- Applied the exact formatting corrections reported by the first audit CI run; rerun the workflow on the updated branch before merge.
- CI formatting failure in the ISO-TP reassembly implementation.
- Release artifact filename collision between Linux and macOS executables.
- Release workflow previously skipped explicit test/lint quality checks before packaging.
- Reject zero-length Classical CAN ISO-TP single frames and empty outbound payloads.
- Enforce the ISO-TP receive deadline even when an adapter returns a frame after its requested timeout.
- Prevent the ISO-TP Flow Control WAIT counter from saturating at its maximum 8-bit value.
- Enforce exact byte lengths for the implemented OBD RPM, vehicle-speed and coolant-temperature PID decoders, and validate request shape before request-aware response decoding.
- Require canonical uppercase ASCII VIN characters and reject excluded I/O/Q characters in the VIN shape validator.
- Retire virtual CAN endpoints on close/drop so stale closed-channel queues cannot consume capacity or block active peers.
- Allow virtual CAN endpoint filters to distinguish Standard and Extended identifier formats when required.
- Reject zero UDS P2/P2* deadlines before response-bearing requests; reject zero timing negotiated from a session response without replacing the previous valid timing.
- Reject non-ASCII Intel HEX record lines before byte slicing to prevent malformed Unicode input from triggering a parser panic.
- Validate declared limitations even on Proposed vehicle/ECU operation capabilities.
- Check UDS NRC 0x78 pending-response limits before incrementing the counter, including the maximum u16 limit.

### Not yet implemented
- Physical VCI drivers and real hardware validation.
- Physical transport scheduling and hardware adapters; UDS S3 keep-alive and full service-specific workflows.
- Complete OBD-II coverage and OEM diagnostic profiles.
- Sandboxed plugin runtime.
- Desktop UI and production packaging.
- Calibration map engine and complete firmware analysis.
- Controlled ECU programming, backup and recovery workflows.
- SBOM, dependency-license inventory and signed public release.
