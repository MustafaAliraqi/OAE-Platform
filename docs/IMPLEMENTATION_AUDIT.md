# Engineering implementation audit

Audit baseline: the current source revision on the deep-quality-and-safety audit branch, based on the merged PR #7 state of `main`. This is a source inspection and CI review, not a hardware qualification report.

## Executive finding

OAE is an early Rust workspace and a useful starting architecture. It is not yet a working multi-VCI automotive diagnostic product. The repository contains protocol codecs, validation primitives, a small simulator and CLI. It now contains a software connection path from a supplied CanChannel through Classical CAN normal-addressing ISO-TP into UDS transactions, but no physical adapter driver, no OEM data pack and no tested vehicle profile.

Do not infer support for a make, model, ECU, VCI or programming operation from a schema entry, protocol enum, example JSON file or simulator response.

## Evidence labels used in this audit

| Label | Meaning |
|---|---|
| Implemented | Source code exists and repository tests exercise it. |
| CI-verified | The exact commit passed the relevant automated workflow. |
| Simulated | Exercised only against the repository's virtual ECU. |
| Hardware-tested | Tested with an identified physical adapter and driver. |
| Vehicle-tested | Tested against an identified vehicle and ECU hardware/software variant. |
| OEM-validated | Supported by authorized OEM procedure or conformance evidence. |

A capability must be labelled independently for each operation. For example, reading DTCs does not prove coding or programming support.

## Current source inventory

| Area | Present in source | Actual boundary |
|---|---|---|
| CAN | Identifier, payload and basic CAN FD length validation | No bus I/O, timestamps, error/remote frame model, bus state, arbitration scheduling or capture/replay |
| Transport | Adapter/channel traits and channel configuration validation | No SocketCAN, J2534, USB, serial, Bluetooth or Ethernet implementation |
| ISO-TP | Classical CAN parser, segmenter, reassembler, transmitter state machine and synchronous CanChannel adapter | Normal addressing only; no CAN FD, extended addressing, cancellation, async scheduling or multi-ECU demultiplexing |
| UDS | Session control, ReadDataByIdentifier, ReadDTCInformation and TesterPresent codecs; UdsClient with P2/P2*, NRC 0x78, pending bound and selected echo checks | No S3 scheduler, broad service codecs, DID dictionaries, routines, download/upload or OEM profile |
| OBD-II | Modes 01/03/07/0A, request-shape/PID-echo checks, supported-PID bitmap parsing, exact-length RPM/speed/coolant decoders and basic DTC formatting | No complete SAE J1979 mode/PID catalogue, freeze-frame, clear-DTC, readiness, Mode 06/09/08 or multi-ECU arbitration |
| Firmware | Intel HEX parser and contiguous binary diff | No S-record, sparse image workspace, cryptographic integrity/signature, A2L/calibration model or ECU-specific memory layout |
| Vehicle DB | JSON profile schema and evidence-level validation | No persistent database, migrations, signing, trusted provenance, review service or real OEM/vehicle data set |
| Plugins | Manifest schema, SemVer and basic permission validation | No runtime, sandbox, capability enforcement, signature verification, distribution or compatibility negotiation |
| Simulator | Synthetic VirtualEcuNode over UdsChannel; VirtualCanNetwork provides CanChannel; end-to-end test covers UDS -> ISO-TP -> virtual CAN -> ECU and multi-frame VIN response; endpoint close/drop retires its queue | Synthetic fixture only; no OEM behavior, arbitration/electrical simulation or hardware qualification |
| CLI | About, simulator, safety check, profile/manifest validation, HEX inspection and binary diff | No workshop workflow, device discovery, scan/report, logs or UI |
| Safety | Default-deny decision prerequisites | Boolean assertions are not sensor evidence; no voltage monitor, verified backup service, signed authorization or recovery validation |

## Confirmed defects and hardening work

### CI and release pipeline
- Earlier intermediate ISO-TP commits had formatting failures; those were corrected before PR #6 was merged. Always verify CI against the current main SHA rather than relying on historical runs.
- The release workflow originally merged artifacts with duplicate filenames: Linux and macOS both produced `oae`. The later platform-specific rename prevents one executable overwriting the other.
- The release workflow must run quality checks before building release assets; the audit branch adds this gate.
- No committed `Cargo.lock` was present in the inspected tree. Add and review one before reproducible application releases.
- The repository now carries MIT for original project code. This does not license third-party dependencies, standards, OEM data, firmware or vendor SDKs. A dependency license inventory and SBOM are still absent.
- No SBOM, dependency-license report, signed binaries, provenance attestation or release signature is currently published.

### CAN and ISO-TP
- `CanFrame` is a useful basic frame value but does not model all CAN/CAN FD frame flags or bus/error state. It cannot yet be used as a complete capture interchange type.
- Classical CAN ISO-TP is limited to the 12-bit First Frame length form. CAN FD single-frame escape length, extended 32-bit First Frame length, normal/extended/mixed addressing, padding policy and addressing byte are not implemented.
- STmin is decoded as 0–127 ms or 100–900 microseconds for values 0xF1–0xF9; reserved values are rejected during Flow Control parsing/encoding.
- A receiver must enforce declared length and sequence number. The current synchronous channel adapter implements N_Cr, automatic Flow Control (block size 0/STmin 0), bounded reassembly and Flow Control overflow handling. Cancellation, extended addressing, CAN FD, configurable receive block size and multi-ECU concurrency remain absent.
- The current transmitter/channel adapter waits for Flow Control after First Frame, obeys block size and STmin, handles WAIT/OVERFLOW and N_Bs, and checks monotonic logical time in the standalone transmitter state machine. This is Classical CAN normal addressing only.
- The channel adapter rechecks receive deadlines after driver calls, rejects zero-length Classical CAN Single Frames and empty outbound payloads, and uses a wider WAIT counter so the configured 255-frame limit cannot saturate and loop indefinitely. These are regression-tested software edge cases; they do not establish hardware conformance.
- UdsClient rejects zero P2/P2* deadlines before sending a response-bearing request, rejects zero server-negotiated timing without overwriting the prior valid timing, and checks the pending-response limit before incrementing its u16 counter so a maximum setting of 65535 cannot saturate.

### UDS
- A response-pending negative response (NRC 0x78) is not a final transaction result. The transaction engine must continue waiting within the P2* policy rather than report it as an ordinary terminal negative response.
- P2/P2* timing and NRC 0x78 continuation are implemented in UdsClient. S3 session timeout, periodic TesterPresent scheduling, cancellation and multi-request serialization still need a session coordinator.
- ReadDTCInformation now rejects unsupported subfunctions and missing status masks; only subfunctions 0x01 and 0x02 are currently implemented. Additional subfunctions need typed parameter layouts and golden vectors.
- UdsClient validates response service correlation and selected DID, session, DTC-subfunction and TesterPresent echoes. Full service-specific lengths, data record codecs and OEM DID definitions remain absent.
- SecurityAccess, RequestDownload/TransferData/TransferExit and RoutineControl require authorized, ECU-specific implementations and safety review. No generic unlock or bypass behavior belongs in this foundation.

### OBD-II
- Mode 01 response correlation now checks the requested PID in the request-aware decoder. The four-byte supported-PID bitmap decoder validates aligned range bases and preserves the terminal 0x100 continuation marker as u16. The decoder set still needs a complete per-PID length and formula catalogue.
- The implemented RPM, speed and coolant decoders enforce exact data lengths and reject both truncated and overlong payloads; a complete per-PID length/formula catalogue remains absent.
- A four-byte supported-PID bitmap decoder exists; live bitmap discovery and a complete PID length/scaling catalogue remain absent.
- Implement legislated modes incrementally from licensed/authorized SAE J1979 data. Separate standardized PIDs from manufacturer-specific enhanced diagnostics.
- Multi-ECU replies must preserve source address and ECU identity; do not merge replies from different ECUs into one anonymous value.

### Firmware and profile data
- Intel HEX control records (02, 03, 04 and 05) require a zero record address. The audit branch adds this validation.
- Add test vectors for extended segment/linear addressing, start linear/segment address, identical overlaps, conflicting overlaps, boundary overflow, malformed record counts and trailing data after EOF.
- Sparse addresses must remain sparse. Never silently fill gaps or infer an ECU memory map.
- Binary comparison should be supplemented with SHA-256, image metadata, region labels only when backed by an ECU-specific memory map, and read-only guarantees.
- Intel HEX parsing now rejects non-ASCII record lines before byte-indexed slicing; this prevents malformed Unicode input from causing a UTF-8 string-boundary panic. The regression test exercises that malformed-input case.
- Vehicle profile validation now checks duplicate evidence IDs/protocols, non-empty variant and ECU identity fields, real YYYY-MM-DD dates, reviewer metadata for Reviewed claims, simulator/code commit metadata for Simulated claims, and adapter/ECU/method/date metadata for HardwareTested/VehicleTested claims. This validates schema completeness, not truth or cryptographic authenticity; profile signing and trusted review history remain absent.
- The example vehicle profile is intentionally illustrative; it is not evidence for a real make/model.

### Safety and plugins
- The current safety decision accepts booleans supplied by the caller. Future workflows must bind critical facts to evidence records and sensor/device readings, with freshness and provenance.
- Configuration/coding changes can be destructive too. The audit branch requires backup and recovery prerequisites for both Configuration and Programming.
- A backup flag must not be accepted as proof: verify the read-back artifact, identity, hash, completeness and a tested restore path for the exact ECU.
- A manifest permission list is not a sandbox. WASM execution needs fuel/time/memory limits, denied-by-default host imports, bounded input/output and no implicit filesystem/network access.
- Native driver plugins execute with process privileges and need a separate trusted installation path, signature checks, process isolation and explicit OS-level permission policy.

## Missing datasets and acquisition plan

| Dataset | Required fields | Authoritative acquisition path | Rights / validation |
|---|---|---|---|
| Vehicle catalogue | Make, platform, model, year, market, engine/transmission/trim variants, VIN/WMI coverage | Licensed vehicle-data provider; public government WMI/recall datasets only for their stated scope | Check redistribution terms; do not equate WMI decoding with exact build data |
| ECU inventory | ECU logical name, supplier, hardware/software/calibration/boot IDs, topology, gateway path | Bench/vehicle observations, authorized service data and licensed provider data | Record exact source and observation; never fabricate unknown identifiers |
| Diagnostic addressing | CAN IDs, addressing mode, DoIP logical addresses, functional/physical addressing, baud rates | ISO/SAE standards plus authorized OEM documentation and bench captures | OEM-specific values require rights and per-variant verification |
| UDS DID dictionary | DID, byte length, codec, units, scaling, endian, session/security prerequisites, applicability | ISO 14229 baseline plus licensed OEM diagnostic definitions and measured evidence | Store source, version, license and confidence for each DID |
| DTC catalogue | DTC, status semantics, subsystem, description, OEM extension, applicable ECU variants | SAE J2012 / J2012-DA and licensed OEM datasets | Do not present generic descriptions as exact OEM diagnostic guidance |
| OBD PID catalogue | Mode/PID, request/response lengths, formula, units, support bitmap behavior | SAE J1979 / J1979-DA and applicable regulations | Verify edition, jurisdiction and redistribution permission |
| VCI compatibility | Vendor/model, firmware, driver, API version, buses, CAN FD, DoIP, voltage sensing, OS | Manufacturer SDKs/manuals and repeatable adapter conformance tests | SDK redistribution may be prohibited; prefer user-installed drivers where required |
| Firmware formats | Intel HEX/S-record syntax, sparse regions, checksums, signatures, container metadata | Format specifications and authorized tool/vendor documentation | Format parsing does not prove ECU compatibility |
| Calibration definitions | A2L objects, measurement/characteristic metadata, conversion methods, memory segments | ASAM MCD-2 MC (ASAP2) and licensed project files | A2L files are often project-confidential; do not bundle without permission |
| Network databases | DBC/ARXML/LDF signals, frames, scaling, multiplexing, nodes | Licensed OEM/supplier exports or user-provided authorized files | Preserve license, provenance and project scope |
| Recovery procedures | ECU-specific boot/recovery mode, prerequisites, verified image, interruption behavior | OEM-authorized service procedures and bench validation | No generic recovery claims; require exact hardware/software match |

No public data source can honestly provide a complete, current, legal, universal database of every OEM ECU, DID, DTC extension, security policy, calibration map and recovery sequence. Build the data layer as provenance-bearing contributions with licensing metadata, not as scraped or guessed constants.

## Standards and implementation references

These are source-of-truth identifiers to procure/check against the current edition before implementing conformance. This list is a standards map, not a claim that the repository conforms to them.

- ISO 11898-1 — CAN data link layer and physical coding.
- ISO 15765-2 — DoCAN transport/network layer (ISO-TP).
- ISO 14229-1 and ISO 14229-2 — UDS application and session layers.
- ISO 13400 series — Diagnostics over IP (DoIP).
- SAE J1979 and J1979-DA — legislated OBD diagnostic services and data definitions.
- SAE J2012 and J2012-DA — diagnostic trouble-code definitions.
- SAE J2534 — Pass-Thru vehicle programming interface.
- SAE J1939 series — heavy-duty vehicle network/application layers.
- ISO 9141-2 and ISO 14230-4 — legacy K-Line diagnostic communication.
- ASAM MCD-2 MC (ASAP2) — measurement and calibration description.
- Intel HEX and Motorola S-record format specifications — read-only image ingestion.

Useful implementation/documentation entry points:
- ISO catalogue: https://www.iso.org/search.html
- SAE standards catalogue: https://www.sae.org/standards/
- Linux SocketCAN documentation: https://docs.kernel.org/networking/can.html
- ASAM standards: https://www.asam.net/standards/
- RustSec advisory database: https://rustsec.org/
- GitHub dependency review: https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/about-dependency-review

Before using any external code or dataset, record its exact URL/revision, license, attribution obligations and whether it permits redistribution. A standards identifier is not permission to republish its copyrighted text.

## Current integrated diagnostic path

The current source contains a software path from a supplied `CanChannel` through `IsoTpCanChannel` into `UdsClient`. It supports Classical CAN, normal addressing and synchronous single-channel operation. On transmit it handles Single/First/Consecutive Frames, receiver Flow Control CTS/WAIT/OVERFLOW, block size, STmin and N_Bs. On receive it reassembles Single/Multi-Frame payloads, sends automatic Flow Control with block size 0 and STmin 0, and enforces N_Cr. It does not provide a physical adapter, CAN FD ISO-TP, alternate addressing modes, cancellation, async scheduling or multi-ECU demultiplexing.

The virtual end-to-end test connects tester and synthetic ECU channels through VirtualCanNetwork and exercises UDS ReadDataByIdentifier with a multi-frame VIN-shaped response. The fixture value is synthetic and the test is not a real VIN identity, OEM response or vehicle qualification.

## Deep-audit corrections in the current branch

- ISO-TP receive logic rechecks the deadline after a channel read returns, so a late driver response is not accepted as timely.
- Classical CAN ISO-TP decoding rejects zero-length Single Frames, and segmentation rejects empty UDS payloads.
- The ISO-TP Flow Control WAIT counter uses a wider type; a configured limit of 255 no longer saturates the counter and permits an endless wait loop.
- OBD PID 0x05, 0x0C and 0x0D decoders enforce exact payload lengths. Request-aware decoding also rejects malformed request shapes before correlating the response PID.
- VIN shape validation requires 17 uppercase ASCII characters, excludes I/O/Q, and still does not authenticate or decode a vehicle.
- VirtualCanBus retires endpoints when a VirtualCanChannel is closed or dropped. Retired receive queues are cleared and removed from delivery/capacity checks; endpoint indices are not shifted or reused while existing channels may refer to them.
- Roadmap, protocol, virtual-bus, testing and changelog documentation have been reconciled with the source boundaries.

These are source changes with regression tests. They are not hardware or OEM conformance evidence. The exact head of this branch must pass CI on Linux, Windows, macOS and the declared Rust 1.85 minimum-version job before merge.

## Remaining high-risk gaps

1. **No physical adapters:** SocketCAN, J2534, DoIP and other VCI drivers, device discovery, hardware lifecycle and real loopback/conformance evidence are absent.
2. **No real vehicle data:** no licensed OEM DID/DTC/security/addressing packs or tested vehicle/ECU profiles are included. Example profiles remain illustrative.
3. **UDS session gaps:** no S3 session coordinator, periodic TesterPresent scheduler, request cancellation, concurrency/serialization policy or broad service-specific response codecs.
4. **OBD coverage gaps:** the implemented subset is small; no complete jurisdiction/edition-pinned PID catalogue, live ECU discovery, readiness/monitor or multi-ECU response aggregation.
5. **Firmware tools are read-only and incomplete:** no S-record, streaming image workspace, hashes/signatures, A2L or ECU-specific memory layout; no code writes firmware to a vehicle.
6. **Plugin runtime is absent:** manifest validation is not code execution, a sandbox or enforcement. WASM limits and native process isolation remain future work.
7. **Safety evidence is not enforced by hardware:** SafetyContext currently receives caller-supplied booleans. It has no live voltage sensor, cryptographic proof, verified backup artifact, tested restore or signed authorization service.
8. **Reproducibility/supply chain is incomplete:** Cargo.lock is absent, dependency licenses have not been inventoried, SBOM is not published, and binaries are not signed or provenance-attested.
9. **No product UI:** the CLI is a small developer tool, not a technician-ready workshop application.

## Validation and release status

- A workflow result applies only to the exact commit SHA shown by GitHub Actions. Results from earlier commits must not be reused as proof for later changes.
- The current CI workflow runs formatting, Clippy, tests, CLI build and example/simulator smoke checks on Linux, Windows and macOS; the deep-audit branch adds an explicit Rust 1.85 MSRV job.
- The release workflow is being changed to require the full Linux/Windows/macOS quality matrix before building platform assets.
- No public release should be described as vehicle-ready. No physical ECU write capability exists.
- A green build is necessary but not sufficient: hardware, vehicle and OEM labels require separate test evidence.

See [ROADMAP.md](ROADMAP.md) for the ordered remaining work and [STANDARDS_AND_DATA_SOURCES.md](STANDARDS_AND_DATA_SOURCES.md) for licensing/provenance requirements.
