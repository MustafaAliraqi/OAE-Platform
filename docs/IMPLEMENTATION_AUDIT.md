# Engineering implementation audit

Audit baseline: the `main` tree inspected for this report, with the protocol-hardening branch changes listed separately in its pull request. This is a source inspection, not a hardware qualification report.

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
| OBD-II | Modes 01/03/07/0A, common RPM/speed/coolant decoders and basic DTC formatting | No complete SAE J1979 mode/PID catalogue, freeze-frame, clear-DTC, readiness, Mode 06/09/08 or multi-ECU arbitration |
| Firmware | Intel HEX parser and contiguous binary diff | No S-record, sparse image workspace, cryptographic integrity/signature, A2L/calibration model or ECU-specific memory layout |
| Vehicle DB | JSON profile schema and evidence-level validation | No persistent database, migrations, signing, trusted provenance, review service or real OEM/vehicle data set |
| Plugins | Manifest schema, SemVer and basic permission validation | No runtime, sandbox, capability enforcement, signature verification, distribution or compatibility negotiation |
| Simulator | Synthetic VirtualEcuNode over UdsChannel; VirtualCanNetwork provides CanChannel; end-to-end test covers UDS -> ISO-TP -> virtual CAN -> ECU and multi-frame VIN response | Synthetic fixture only; no OEM behavior, arbitration/electrical simulation or hardware qualification |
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
- STmin must be decoded as 0–127 ms or 100–900 microseconds for values 0xF1–0xF9; reserved values must be rejected. The audit branch adds a checked decoder and applies it to Flow Control parsing/encoding.
- A receiver must enforce declared length and sequence number. The current synchronous channel adapter implements N_Cr, automatic Flow Control (block size 0/STmin 0), bounded reassembly and Flow Control overflow handling. Cancellation, extended addressing, CAN FD, configurable receive block size and multi-ECU concurrency remain absent.
- The current transmitter/channel adapter waits for Flow Control after First Frame, obeys block size and STmin, handles WAIT/OVERFLOW and N_Bs, and checks monotonic logical time in the standalone transmitter state machine. This is Classical CAN normal addressing only.
- The channel adapter rechecks receive deadlines after driver calls, rejects zero-length Classical CAN Single Frames and empty outbound payloads, and uses a wider WAIT counter so the configured 255-frame limit cannot saturate and loop indefinitely. These are regression-tested software edge cases; they do not establish hardware conformance.

### UDS
- A response-pending negative response (NRC 0x78) is not a final transaction result. The transaction engine must continue waiting within the P2* policy rather than report it as an ordinary terminal negative response.
- P2/P2* timing and NRC 0x78 continuation are implemented in UdsClient. S3 session timeout, periodic TesterPresent scheduling, cancellation and multi-request serialization still need a session coordinator.
- ReadDTCInformation now rejects unsupported subfunctions and missing status masks; only subfunctions 0x01 and 0x02 are currently implemented. Additional subfunctions need typed parameter layouts and golden vectors.
- UdsClient validates response service correlation and selected DID, session, DTC-subfunction and TesterPresent echoes. Full service-specific lengths, data record codecs and OEM DID definitions remain absent.
- SecurityAccess, RequestDownload/TransferData/TransferExit and RoutineControl require authorized, ECU-specific implementations and safety review. No generic unlock or bypass behavior belongs in this foundation.

### OBD-II
- Mode 01 response correlation now checks the requested PID in the request-aware decoder. The decoder still needs a complete per-PID length and formula catalogue.
- The implemented RPM, speed and coolant decoders enforce exact data lengths; a complete per-PID length/formula catalogue remains absent.
- A four-byte supported-PID bitmap decoder exists; live bitmap discovery and a complete PID length/scaling catalogue remain absent.
- Implement legislated modes incrementally from licensed/authorized SAE J1979 data. Separate standardized PIDs from manufacturer-specific enhanced diagnostics.
- Multi-ECU replies must preserve source address and ECU identity; do not merge replies from different ECUs into one anonymous value.

### Firmware and profile data
- Intel HEX control records (02, 03, 04 and 05) require a zero record address. The audit branch adds this validation.
- Add test vectors for extended segment/linear addressing, start linear/segment address, identical overlaps, conflicting overlaps, boundary overflow, malformed record counts and trailing data after EOF.
- Sparse addresses must remain sparse. Never silently fill gaps or infer an ECU memory map.
- Binary comparison should be supplemented with SHA-256, image metadata, region labels only when backed by an ECU-specific memory map, and read-only guarantees.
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

## Priority order and acceptance gates

### P0 — Make the current baseline trustworthy
- Fix formatting and get a complete green CI run on all three OSes.
- Commit Cargo.lock and dependency policy.
- Add parser boundary/property/fuzz tests.
- Correct protocol documentation and examples.
- Commit the owner's actual license; publish no binary before then.

### P1 — Build an end-to-end read-only diagnostic path
- Implement a virtual CAN bus with deterministic clock, frame filters and fault injection.
- Implement ISO-TP transmit/receive session state machines with STmin, block size, WAIT/OVERFLOW, timeouts and addressing configuration.
- Implement UDS transaction manager with P2/P2*, NRC 0x78, S3 and cancellation.
- Connect simulator -> transport -> ISO-TP -> UDS -> result model.
- Add session traces with timestamps and ECU source identity.
- Acceptance: deterministic golden vectors, property tests and fault injection; still simulator-only.

### P2 — Add real read-only adapters
- SocketCAN Linux adapter with interface configuration, filters, error reporting and loopback tests.
- J2534 Windows adapter with runtime DLL loading, API version negotiation, device/channel lifecycle, status mapping and vendor-driver compatibility tests.
- Adapter conformance suite; never infer capabilities from marketing names.
- Acceptance: exact adapter model, firmware, driver, OS and test logs recorded. No write capability.

### P3 — Complete standardized diagnostics and vehicle data
- OBD-II modes/PIDs and support bitmap discovery.
- UDS service-specific codecs and session handling.
- Versioned DID/DTC/profile data packs with provenance and license metadata.
- Multi-ECU topology and gateway-aware addressing.
- Acceptance: standards vectors and identified ECU bench evidence; OEM extensions remain separate.

### P4 — Secure data and plugin ecosystem
- Persistent profile store, schema migrations, signatures, provenance and revocation.
- WASM runtime with explicit host capability grants and resource limits.
- Native adapter isolation and signed plugin packages.
- Fuzz all untrusted parsers and manifests.
- Acceptance: malicious, malformed, unsigned and overprivileged test packages are rejected.

### P5 — Engineering analysis
- Motorola S-record, sparse image container and digest metadata.
- DBC/ARXML/LDF ingestion with source/licensing checks.
- A2L model and calibration visualization using authorized files.
- CAN capture, decode, search, replay and signal analysis.
- Acceptance: known corpus, round-trip tests where applicable, no silent data loss.

### P6 — Controlled programming (separate safety case)
- Do not begin generic flashing.
- First build immutable artifact provenance, exact ECU compatibility matching, stable power telemetry, verified backup and signed per-operation authorization.
- Add only bench-qualified ECU families with tested interruption/recovery paths.
- Acceptance: independent safety review and evidence per hardware/software variant.

### P7 — Productization
- Desktop UI, device/session manager, reports and update mechanism.
- Signed multi-platform binaries, SBOM, license notices, provenance and release signatures.
- Public compatibility matrix and support lifecycle.
- Acceptance: clean install/update/uninstall tests and reproducible release evidence.

## Audit branch changes

This audit branch:
- Adds checked ISO-TP STmin decoding (millisecond and microsecond encodings) and rejects reserved values.
- Tightens receive-side reassembly bounds and aborts a transfer after a sequence error.
- Adds request-aware OBD PID response correlation.
- Restricts UDS ReadDTCInformation encoding to explicitly validated subfunctions 0x01 and 0x02.
- Validates zero address fields on Intel HEX control records.
- Requires backup and recovery prerequisites for configuration changes as well as programming.
- Repairs the release workflow so it runs quality checks and emits uniquely named platform artifacts.

These changes still require CI to pass. They do not create physical VCI support or vehicle coverage.


## Follow-up audit: UDS transaction layer

The current implementation now includes a synchronous UdsClient over a caller-supplied complete-payload channel. It sends encoded requests, correlates response service IDs, continues after NRC 0x78 under P2*, bounds the number of pending responses, checks DID and selected subfunction/session echoes, and learns P2/P2* from a successful DiagnosticSessionControl response. Negative response payloads must contain exactly the three UDS bytes.

This is not an integrated diagnostic path. No implementation in the repository currently adapts CanChannel into an ISO-TP session that UdsClient can use. The client also does not own S3 session lifetime, periodic TesterPresent scheduling, cancellation, multi-client arbitration, or service-specific decoders beyond the implemented echo checks. The transaction manager uses the caller-supplied initial timing values; it does not assume one universal OEM timing profile.


## Follow-up audit: OBD-II parsing

The request-aware Mode 01 decoder checks the response PID against the requested PID. The implemented PID decoders now reject both truncated and overlong data fields rather than silently ignoring extra bytes. A supported-PID bitmap decoder interprets the four-byte bitmap for aligned ranges 0x00 through 0xE0 and avoids representing the out-of-range 0x100 bit as a u8 PID.

This remains a small subset: there is no complete J1979 PID length/formula catalogue, no live supported-PID discovery workflow across ECUs, no readiness/monitor decoder, and no multi-ECU source-address aggregation.


## Follow-up audit: integrated Classical CAN diagnostic path

A new oae-diagnostic crate now implements IsoTpCanChannel over the existing CanChannel contract and implements UdsChannel for that adapter. It sends Single/First/Consecutive Frames, waits for Flow Control, honors the receiver block size and STmin, handles WAIT/OVERFLOW and N_Bs, and receives Single/Multi-Frame responses with automatic Flow Control and N_Cr handling. A mock-channel integration test exercises UdsClient -> ISO-TP -> CAN-frame send/receive and DID echo correlation.

The adapter is synchronous, Classical CAN only, and normal-addressing only. Its receive Flow Control currently advertises block size zero and STmin zero. It does not implement CAN FD ISO-TP, normal-fixed/extended/mixed addressing, cancellation, multiple concurrent channels, physical hardware discovery, or a VCI driver. The mock test proves software behavior against a scripted channel, not hardware or vehicle compatibility.


## Follow-up audit: virtual network and ECU endpoint

VirtualCanNetwork now exposes VirtualCanBus endpoints through VirtualCanChannel, an implementation of the existing CanChannel contract. VirtualEcuNode decodes the implemented UDS request subset and returns encoded positive/negative responses over UdsChannel. The oae-diagnostic integration test connects tester and ECU endpoints through the virtual bus, sends a UDS ReadDataByIdentifier request, receives a multi-frame VIN response through ISO-TP and validates the DID echo.

This test establishes a software integration path only. VirtualCanBus does not model physical arbitration, bus load, ACK/error frames, electrical faults or controller behavior. VirtualEcuNode is a synthetic fixture, not an OEM ECU model. No physical VCI or vehicle compatibility is implied.


## Follow-up audit: profile evidence validation

Vehicle/ECU profile validation now rejects duplicate protocol declarations and evidence identifiers, blank optional identity fields, blank variants/limitations, impossible calendar dates, Reviewed claims without reviewer/date metadata, and Simulated claims without simulator identity/code commit/date/method. Existing hardware/vehicle evidence requirements remain. The validator is still not a trust service: it does not authenticate reviewers, verify source URLs, check Git commit existence, verify signatures, or establish that a claimed test actually occurred.
