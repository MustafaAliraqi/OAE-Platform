# Roadmap

A phase is complete only when its acceptance tests pass and the supported scope is documented. Checkboxes describe repository implementation, not real-vehicle validation.

## Phase 0 — Repository foundation
- [x] Detailed source audit and standards/data acquisition register
- [ ] Commit Cargo.lock and dependency/license inventory
- [x] Rust workspace and crate boundaries
- [x] Shared domain types and capability model
- [x] CAN frame validation
- [x] Basic UDS request/response primitives
- [x] Deterministic virtual ECU
- [x] CLI smoke commands
- [x] Cross-platform CI workflow
- [x] Select and commit MIT for original project code
- [ ] Publish dependency license inventory and SBOM

## Phase 1 — CAN and adapter contracts
- [x] Validate ISO-TP STmin encodings and reject reserved values
- [x] Abort receive reassembly after sequence-number errors
- [x] Hardware-independent CAN adapter and channel contracts
- [x] Classical CAN ISO-TP frame parsing and segmentation primitives
- [x] Classical CAN ISO-TP receive reassembly with sequence validation and reset
- [x] Classical CAN normal-addressing ISO-TP transmit/receive adapter with block-size, STmin, N_Bs/N_Cr and Flow Control
- [ ] CAN FD / extended addressing / cancellable async ISO-TP sessions
- [x] Virtual CAN bus with logical ordering, bounded queues, filters and fault injection (not physical timing/arbitration)
- [ ] SocketCAN adapter (Linux)
- [ ] J2534 adapter (Windows, dynamically loaded vendor DLL)
- [ ] Device discovery and adapter capability conformance tests
- [ ] CAN capture format, recorder and deterministic replay
- Acceptance: protocol vectors, virtual-bus fault tests, then named adapter loopback tests.

## Phase 2 — Diagnostic transport and workflows
- [x] Correlate Mode 01 OBD responses with the requested PID
- [x] OBD-II mode request primitives
- [x] Common OBD-II PID decoders and standardized DTC decoding
- [x] UDS P2/P2* transaction timing, NRC 0x78 continuation and response correlation
- [ ] S3 session keep-alive, cancellation and multi-request serialization
- [x] Classical CAN ISO-TP integration with UDS over CanChannel
- [ ] Complete OBD-II PID catalogue, live supported-PID discovery, readiness and Mode 06/09 decoders
- [ ] Multi-ECU response arbitration and diagnostic session recording/replay
- [ ] DTC metadata and manufacturer-specific definitions with provenance
- [ ] DID codecs and versioned data dictionaries
- [ ] DoIP (ISO 13400), KWP2000 and SAE J1939 modules
- Acceptance: standards-derived golden vectors plus bench tests against identified ECUs.

## Phase 3 — Vehicle knowledge base and plugins
- [x] Evidence-backed vehicle/ECU profile schema and validation
- [x] Plugin manifest schema and permission validation
- [ ] Persistent profile repository, migrations and versioned imports
- [ ] Profile signing, provenance verification and revocation
- [ ] Sandboxed WASM plugin runtime and resource limits
- [ ] Plugin compatibility negotiation and capability-scoped permissions
- [ ] Community contribution, review and signed distribution service
- Acceptance: invalid, unsigned, incompatible and over-permissioned packages are rejected.

## Phase 4 — Engineering tools
- [x] Validate Intel HEX control-record address fields
- [x] Read-only Intel HEX parser with record/checksum validation
- [x] Contiguous binary image diff
- [ ] Streaming binary workspace, hashes and metadata
- [ ] Motorola S-record parser
- [ ] A2L parser subject to specification and licensing review
- [ ] Calibration axis/map model and visualization
- [ ] CAN log decoding, DBC support and signal analysis
- [ ] Fuzzing and corpus regression suite for all untrusted parsers
- Acceptance: corpus-backed tests, bounded memory behavior and no-mutation guarantees.

## Phase 5 — Controlled programming workflows
- [ ] Explicit, capability-scoped programming policy model
- [ ] ECU / hardware / software / bootloader / firmware compatibility evidence
- [ ] Stable-power and voltage-monitor integration
- [ ] Verified read-back backup and restore validation
- [ ] Signed workflow manifests, operator authorization and append-only audit trail
- [ ] Bench-only qualification and interruption/recovery testing
- [ ] Independent safety review for each supported ECU family
- Acceptance: a per-variant safety case and repeatable recovery evidence. No universal flashing claim.

## Phase 6 — Product surfaces and ecosystem
- [ ] Desktop UI and device/session management
- [ ] Native adapter process isolation and crash containment
- [ ] External API and automation interface with scoped credentials
- [ ] Installer/package matrix, signed binaries and update channel
- [ ] Release provenance, checksums, SBOM and dependency/license notices
- [ ] Stable API policy and supported hardware/vehicle matrix
- Acceptance: third-party integration adds a tested adapter/profile without core changes.

## Explicitly out of scope without separate authorization and review
- Immobilizer / anti-theft bypass, odometer falsification, emissions defeat, and disabling safety systems.
- Unverified ECU writes or generic flashing sequences presented as universally safe.
- Redistribution of OEM documents, proprietary definitions, firmware or vendor SDKs without rights.
