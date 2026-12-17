# OAE Platform roadmap

This roadmap describes repository work, not a promise of vehicle coverage. A checkbox is complete only when the implementation exists, its tests pass on the exact commit, and its limitations are documented. Simulator evidence must never be promoted to hardware, vehicle or OEM evidence.

## Product boundary

OAE is being built as a modular automotive engineering platform: diagnostic communication, vehicle-network analysis, ECU data engineering and, only after a separate safety case, controlled programming workflows.

The present repository is an experimental software foundation. It has no physical VCI driver, no verified OEM vehicle database, no validated real-vehicle profile and no physical ECU write path. A passing virtual-ECU test proves only the software test path.

## Evidence states

- **Implemented:** source exists and has relevant tests.
- **CI-verified:** the exact commit passed the required CI matrix.
- **Simulated:** tested only against an identified software simulator.
- **Hardware-tested:** tested using a named physical adapter, driver and controlled setup.
- **Vehicle-tested:** tested against an identified vehicle and exact ECU hardware/software variant.
- **OEM-validated:** supported by authorized OEM procedure or applicable conformance evidence.

Each operation receives its own evidence state. Support for reading DTCs does not imply support for coding, adaptation or programming.

## Phase 0 — Make the repository reproducible and auditable

### Present
- [x] Rust workspace and crate boundaries.
- [x] Shared domain types, capability declarations and default-deny safety prerequisites.
- [x] CAN frame validation for the current CAN/CAN FD data-frame model.
- [x] Hardware-independent adapter and channel contracts.
- [x] MIT license for original repository code, with third-party rights explicitly separate.
- [x] Cross-platform GitHub Actions workflow definition.
- [x] Architecture, protocol, hardware, safety, data-source, testing and implementation-audit documents.

### Completed and remaining
- [x] Commit workspace and native-shell Cargo.lock files; native-shell CI uses `--locked`.
- [x] Verify the declared Rust 1.85 workspace MSRV in CI; keep the check mandatory as dependencies change.
- [ ] Generate a dependency/license inventory from the resolved dependency graph; review every license and exception.
- [ ] Add an SBOM and publish it with each release.
- [ ] Add dependency vulnerability/advisory checks and define how exceptions are reviewed.
- [ ] Pin or otherwise review third-party GitHub Actions and document the update policy.
- [x] Make the release quality gate require the Linux/Windows/macOS stable matrix and MSRV job.
- [ ] Publish checksums, build provenance and signed release artifacts.

### Acceptance
A clean checkout builds reproducibly with the committed lockfile; CI tests the declared MSRV and supported stable targets; dependency licenses and advisories are reviewed; release artifacts have a traceable source commit, SBOM and verifiable checksums/signatures.

## Phase 1 — CAN model, virtual bus and transport adapters

### Present
- [x] CAN identifier and payload-length validation for the implemented frame model.
- [x] CanAdapter and CanChannel interfaces with configuration validation.
- [x] Classical CAN ISO-TP frame parsing, segmentation and bounded reassembly.
- [x] Sequence-number validation, declared-length handling and reassembly reset on invalid consecutive frames.
- [x] STmin decoding for millisecond and 100-microsecond encodings; reserved encodings rejected.
- [x] ISO-TP transmitter state machine with CTS/WAIT/OVERFLOW, block size, STmin pacing and N_Bs checks.
- [x] Synchronous Classical CAN normal-addressing ISO-TP adapter over an existing CanChannel, including incoming N_Cr handling.
- [x] Virtual CAN bus with identifier filters, bounded endpoint queues, atomic overflow rejection, logical ordering and one-shot drop/duplicate faults.
- [x] VirtualCanChannel adapter; closed endpoints are retired on close/drop without shifting other endpoint IDs or leaving stale receive queues.

### Remaining
- [ ] Add the missing CAN frame semantics needed for reliable capture/replay: error and remote frames, flags, controller/bus state and timestamp metadata.
- [x] Implement Linux SocketCAN interface discovery and Classical CAN raw-frame channel (software implementation).
- [ ] Validate SocketCAN link state, physical controller behavior, error reporting and hardware loopback tests.
- [ ] Implement a Windows J2534 adapter using the documented vendor API; isolate vendor DLL calls and avoid redistributing restricted SDK files.
- [ ] Add adapter discovery, capability conformance tests and explicit driver/firmware compatibility records.
- [ ] Add capture recording, filtering, deterministic replay and privacy controls.
- [ ] Add CAN FD ISO-TP support, escape single-frame lengths and extended first-frame lengths.
- [ ] Add normal-fixed, extended and mixed addressing with explicit addressing configuration.
- [ ] Add cancellable/asynchronous transport scheduling and multi-channel ownership.
- [ ] Add real hardware loopback and fault tests before labelling any adapter supported.

### Acceptance
Protocol vectors and property tests pass; simulator fault tests cover queue pressure, drop, duplication, closure and malformed frames; physical adapters pass named loopback/conformance tests with recorded hardware and driver versions.

## Phase 2 — Read-only diagnostics and session management

### Present
- [x] UDS codecs for DiagnosticSessionControl, ReadDataByIdentifier, ReadDTCInformation subfunctions 0x01/0x02 and TesterPresent.
- [x] UDS request/response service correlation and selected DID, session, DTC-subfunction and TesterPresent echo checks.
- [x] P2/P2* transaction timing, bounded NRC 0x78 continuation and timing negotiation from a valid session response.
- [x] UDS over Classical CAN normal-addressing ISO-TP and the existing CanChannel contract.
- [x] OBD request encoding for modes 01, 03, 07 and 0A.
- [x] Standard two-byte DTC formatting and supported-PID bitmap parsing.
- [x] Common PID 0x05, 0x0C and 0x0D decoding with exact payload lengths.
- [x] Request-aware OBD response decoding validates the request shape and PID echo.

### Remaining
- [ ] Add a session coordinator for S3 timing, TesterPresent scheduling, cancellation, serialization and session-state transitions.
- [ ] Complete service-specific UDS codecs only with standard-derived vectors and exact payload validation.
- [ ] Add versioned DID and DTC dictionaries with source, edition, license, ECU applicability, units, scaling and confidence.
- [ ] Implement live OBD supported-PID discovery and a complete, edition-pinned PID length/scaling catalogue.
- [ ] Add the applicable OBD modes, freeze-frame, readiness/monitor results and legislated service coverage for the selected jurisdiction.
- [ ] Preserve ECU source address and identity; add multi-ECU reply collection without merging responses from different modules.
- [ ] Add diagnostic session recording, replay, structured reports and redaction of VIN/personal information.
- [ ] Add DoIP, KWP2000 and SAE J1939 as separate transport/protocol modules when their requirements and test hardware are available.

### Acceptance
Standards-derived golden vectors, malformed-response tests, timeout/cancellation tests and simulator end-to-end tests pass. Hardware/vehicle claims require separate named evidence; a generic DID or DTC label is not OEM truth.

## Phase 3 — Vehicle and ECU knowledge base

### Present
- [x] Versioned JSON schema for vehicle, ECU and operation capability profiles.
- [x] Duplicate identifiers/protocol checks, calendar-date validation and evidence metadata checks.
- [x] Evidence levels separated by operation, with explicit limitations.

### Remaining
- [ ] Add persistent storage, migrations, import/export versioning and schema compatibility tests.
- [ ] Add signed profile packages and verification of source identity, signatures, revocation and review history.
- [ ] Define immutable provenance records: original source artifact, hash, revision/edition, retrieval date, license and allowed use.
- [ ] Add variant matching that requires exact available ECU hardware/software identifiers and returns unknown rather than guessing.
- [ ] Create a review and contribution workflow with moderation, conflict resolution and change history.
- [ ] Populate initial vehicle/ECU data only from licensed providers, authorized documentation or repeatable observations.

### Acceptance
Invalid, unsigned, stale, incompatible and unlicensed records are rejected or clearly quarantined. Every supported operation resolves to evidence for the exact ECU/variant; no model-year-only inference is accepted as proof.

## Phase 4 — Firmware and engineering data tools

### Present
- [x] Read-only Intel HEX parsing with record-length, checksum, EOF, control-record and address validation.
- [x] Sparse address preservation and conflicting-overlap rejection.
- [x] Contiguous binary difference reporting.

### Remaining
- [ ] Add cryptographic hashes, file metadata, format identification and explicit sparse-region handling.
- [ ] Add Motorola S-record parsing with independent test vectors.
- [ ] Add bounded streaming file/image handling; do not load untrusted large images without limits.
- [ ] Add fuzz/property/corpus regression tests for Intel HEX, S-record, DBC/ARXML and all imported untrusted formats.
- [ ] Add A2L parsing only after the relevant ASAM specification and data licensing have been reviewed.
- [ ] Add calibration axis/map models and visualisation without inferring memory regions or scaling.
- [ ] Add DBC and ARXML ingestion and CAN signal analysis with provenance and license metadata.
- [ ] Keep every firmware tool read-only until separate programming safety gates are approved.

### Acceptance
Malformed and adversarial files fail safely; parsers have bounded resource use; hashes are reproducible; sparse regions remain sparse; no parser infers an ECU memory map or compatibility.

## Phase 5 — Plugin runtime and integration boundary

### Present
- [x] Plugin manifest schema, SemVer validation and basic permission declarations.
- [x] WASM data plugins are forbidden from requesting hardware or process-execution permissions.
- [x] Native driver manifests must request hardware access.

### Remaining
- [ ] Implement a WASM runtime with denied-by-default host imports, memory/fuel/time limits and bounded inputs/outputs.
- [ ] Enforce permissions at runtime; manifest validation alone is not a sandbox.
- [ ] Add plugin signature and provenance validation, compatibility negotiation and versioned APIs.
- [ ] Run native drivers in a separate process with explicit IPC, OS-level permissions and crash containment.
- [ ] Add plugin compatibility tests and a signed distribution/revocation process.

### Acceptance
A plugin cannot obtain capabilities not explicitly granted; over-permissioned, unsigned, incompatible or resource-exhausting plugins are rejected or isolated.

## Phase 6 — Controlled programming workflows

**No ECU write or flashing operation is currently implemented. This phase is gated and must not be shortcut by adding generic transfer services.**

### Remaining
- [ ] Create a typed, capability-scoped operation policy; booleans supplied by a caller are not evidence.
- [ ] Confirm vehicle and ECU identity from live, fresh, traceable measurements.
- [ ] Verify firmware image integrity, source, exact hardware/software/bootloader/calibration compatibility and authorization.
- [ ] Integrate voltage and power monitoring with recorded measurements and threshold policy for the exact bench setup.
- [ ] Implement read-back backup with identity binding, hash, completeness checks and tested restoration.
- [ ] Add signed workflow manifests, per-operation user authorization and append-only audit records.
- [ ] Test transport/power interruption, wrong image, wrong ECU, partial transfer, rollback and recovery on the exact ECU variant.
- [ ] Perform independent safety review for each supported ECU family and each write operation.

### Acceptance
A per-variant safety case, independently reviewed procedure, tested backup/restore, power monitoring, repeatable interruption/recovery tests and post-operation verification are mandatory. No universal flashing support claim.

## Phase 7 — Product and operator experience

### Present
- [x] Arabic mobile-first web workbench connected to the shared Rust API through the local server and Tauri command bridge.
- [x] Read-only VIN shape check, manual standard DTC/PID decoding, live ELM327 PID request path, Linux SocketCAN single-frame receive, DBC frame decoding, Intel HEX inspection and binary comparison.
- [x] Searchable OpenDBC vehicle/platform label catalogue in the web/native UI, explicitly separated from OAE ECU compatibility claims.
- [x] Tauri native shell checked for compilation on Linux, Windows and macOS; a Linux `.deb` has been built locally.
- [x] Android arm64 debug-APK CI workflow definition with artifact upload and signature verification (the artifact is available only after a successful workflow run).

### Remaining
- [ ] Build and publish installable desktop Tauri bundles for each supported OS/architecture; CI compilation and a local Linux bundle are not release downloads.
- [ ] Produce a stable Android release APK/AAB signed with a controlled release key; the CI debug APK is not a production release.
- [ ] Build/sign iOS IPA on macOS with Apple signing assets; deferred for now.
- [ ] Structured job reports, logs, export and privacy-preserving redaction.
- [ ] External API/automation with scoped credentials, audit trail and explicit confirmation for state-changing work.
- [ ] Add persistent vehicle/ECU identity and operation-specific evidence viewer; current 374 OpenDBC labels are not OAE compatibility records.
- [ ] Publish a tested hardware/vehicle/operation support matrix and stable API policy.

### Acceptance
A technician can identify exactly which vehicle, ECU, adapter, driver, protocol and operation are supported, see the evidence and limitations, and export a reproducible report. Unsupported actions are visibly unavailable rather than guessed.

## External data and hardware dependencies

The following cannot be completed accurately from source code alone:

- Current ISO/SAE/ASAM editions and their permitted implementation/licensing terms.
- OEM-specific CAN addressing, DIDs, DTC extensions, security/session requirements, firmware compatibility and recovery procedures.
- Licensed vehicle catalogues, ECU inventory and calibration definitions.
- Physical VCI devices, vendor drivers/SDKs and identified non-safety-critical bench ECUs.
- Voltage/current measurement hardware and controlled bench power.
- Independent review and test evidence for each ECU-specific programming workflow.

Record exact source, revision, retrieval date, license/contract, hash, applicable vehicle/ECU variant, confidence and reviewer for every external data item. Forum posts, scraped tables and AI-generated values are not trusted sources.

## Explicitly out of scope without separate authorization and review

- Immobilizer or anti-theft bypass, secure-gateway circumvention, odometer falsification and emissions defeat.
- Disabling or modifying safety-critical restraint, braking or steering functionality.
- Generic, unverified ECU write sequences or recovery procedures presented as universally safe.
- Redistribution of proprietary OEM documents, firmware, calibration packs or vendor SDKs without rights.
