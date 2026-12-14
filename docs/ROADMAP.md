# Roadmap

A phase is complete only when acceptance tests pass and the supported scope is documented.

## Phase 0 — Repository foundation
- [x] Rust workspace and crate boundaries
- [x] Shared domain types and capability model
- [x] CAN frame validation
- [x] Basic UDS request/response primitives
- [x] Deterministic virtual ECU
- [x] CLI smoke commands
- [x] CI workflow
- [ ] Confirm and commit the project owner's selected license
- [ ] Add release/versioning policy

## Phase 1 — CAN and adapter contracts
- [x] Hardware-independent CAN adapter and channel contracts
- [x] Classical CAN ISO-TP frame parsing and segmentation primitives
- [ ] Virtual CAN bus with deterministic timing
- [ ] SocketCAN adapter (Linux)
- [ ] J2534 adapter (Windows, dynamically loaded vendor DLL)
- [ ] Device discovery and capability conformance tests
- [ ] CAN capture format and recorder
- Acceptance: loopback and hardware tests for each declared adapter capability.

## Phase 2 — Diagnostic transport
- [x] OBD-II mode request primitives
- [x] Common OBD-II PID decoders and DTC decoding
- [ ] ISO-TP session state machine, reassembly, flow-control handling and timing
- [ ] UDS timing/session manager
- [ ] Full OBD-II PID catalogue and monitor coverage
- [ ] DTC metadata and manufacturer-specific definitions
- [ ] DID codecs and data dictionary
- [ ] Diagnostic session recorder/replay
- Acceptance: protocol test vectors plus tests against identified ECUs.

## Phase 3 — Vehicle knowledge base and plugins
- [x] Evidence-backed vehicle/ECU profile schema and validation
- [x] Plugin manifest and permission validation
- [ ] Persistent profile repository and versioned imports
- [ ] Profile signing and provenance verification
- [ ] Plugin runtime, sandbox and compatibility negotiation
- [ ] Community contribution/review service
- Acceptance: invalid/unsupported profiles and plugin permissions are rejected before use.

## Phase 4 — Engineering tools
- [x] Read-only Intel HEX parser with record/checksum validation
- [x] Contiguous binary image diff
- [ ] General binary file workspace and hashing
- [ ] Motorola S-record parser
- [ ] A2L parser subject to specification and licensing review
- [ ] Calibration table model and visualization
- [ ] CAN log analysis and signal tooling
- Acceptance: corpus-based parser tests and no-mutation guarantees.

## Phase 5 — Controlled programming workflows
- [ ] Explicit programming capability model
- [ ] ECU/firmware compatibility rules
- [ ] Power-state and voltage monitoring integration
- [ ] Verified backup and recovery plans
- [ ] Signed workflow manifests and audit trail
- [ ] Bench-only qualification before vehicle testing
- Acceptance: per-ECU safety case, repeatable recovery test and independent review. No universal flashing claim.

## Phase 6 — Product surfaces and ecosystem
- [ ] Desktop UI
- [ ] Sandboxed WASM plugin runtime
- [ ] Native adapter process isolation
- [ ] External API and CLI automation
- [ ] Documentation, packaging and stable releases
- Acceptance: a third-party plugin adds a tested adapter/profile without core changes.
