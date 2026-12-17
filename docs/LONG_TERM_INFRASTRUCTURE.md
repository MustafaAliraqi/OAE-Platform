# OAE long-horizon automotive maintenance infrastructure

This document treats OAE as durable workshop infrastructure, not a short-lived diagnostic app. The planning horizon is approximately **2006–2056** from the 2026 project baseline: preserve useful information for vehicles already in service over the previous twenty years, while allowing new architectures, protocols and ECUs to be added over the next thirty years without rewriting the core.

A time horizon is not a claim that every vehicle or future technology is already supported. Coverage is added only from lawful source material and test evidence.

## 1. Core invariants for long life

1. Stable vehicle, ECU, network, signal, diagnostic, calibration, adapter and procedure identities must not depend on display names or file paths.
2. Every dataset is versioned and immutable once released. Corrections create a new revision with supersedes/derived-from links.
3. Preserve original source artifacts, upstream commit/release, cryptographic hash, license, acquisition date, parser version and transformation log.
4. Keep raw evidence separate from normalized interpretation. A parser upgrade must be able to reprocess original artifacts.
5. Store applicability as explicit ranges and conditions: make, platform, model, model year, market, powertrain, trim, network, ECU HW/SW identifiers and production breakpoints.
6. Unknown values stay unknown. Never infer a part number, pinout, memory address, security routine or compatibility from a filename.
7. Each operation (identify, read DTC, read DID, coding, adaptation, programming read/write) has its own evidence state.
8. Old records remain readable after schema changes through migrations and compatibility adapters. Never rewrite historic test evidence to match a newer schema.

## 2. Vehicle and ECU knowledge graph

The canonical model should connect these entities rather than store unrelated lists:

- Manufacturer → brand → vehicle platform → model → model year → market/variant → powertrain.
- Vehicle variant → network topology → bus/channel → connector/pinout → physical VCI capability.
- Vehicle variant → ECU instance/role → ECU manufacturer → HW number → SW number → calibration ID → bootloader identity.
- ECU variant → diagnostic protocol/addressing → session/security requirements → DID/DTC/routine definitions → evidence-backed operation capability.
- ECU variant → firmware family → memory region/flash layout → file format → checksum/signature rules → recovery strategy.
- VCI model → firmware/driver/API version → supported transport/protocol/features → operating system and tested hardware.
- Every edge has source, applicability, license, revision, confidence, evidence and validity interval.

A DBC is one source for CAN message/signal semantics; it is not an ECU catalog or UDS diagnostic definition. A2L describes measurement/calibration objects, ODX/PDX describes diagnostic data, S-record/Intel HEX/BIN are artifact formats, and OEM procedures are separate controlled sources.

## 3. Historical coverage (approximately 2006–2026)

The ingestion plan must handle legacy and transitional vehicle networks, not just modern CAN:

- OBD-II/EOBD, ISO 9141-2, ISO 14230 KWP2000 and SAE J1850 where legally documented.
- Classical CAN, 11-bit and 29-bit identifiers, multiple buses, gateway architectures and model-year-specific diagnostic addressing.
- Early UDS rollouts, legacy manufacturer-specific diagnostics and variant-coded ECUs.
- Older firmware artifacts and calibration formats with explicit sparse-address and checksum preservation.
- Legacy connector diagrams, pinouts and adapter compatibility only when sourced and verified.
- Diesel, gasoline, hybrid and early battery-electric platforms; market differences and production breakpoints.

Do not treat an OBD protocol year or a make/model label as proof that every ECU on that vehicle uses the same protocol.

## 4. Forward compatibility (approximately 2026–2056)

The core should be extensible for:

- CAN FD, ISO-TP over CAN FD, DoIP/automotive Ethernet, SOME/IP and future transport bindings.
- LIN, J1939, FlexRay and legacy networks when a concrete supported use case and lawful specification/source exist.
- EV high-voltage battery management, inverter, onboard charger, DC/DC, thermal management and isolation-monitoring diagnostics.
- ADAS/radar/camera/lidar calibration data with provenance and safety constraints.
- Secure diagnostics, authenticated sessions, signed firmware, secure boot, anti-rollback and vehicle cybersecurity lifecycle metadata.
- Software-defined vehicles, zonal controllers, central compute, OTA campaign metadata and versioned software-component inventories.
- New VCI interfaces through capability-negotiated adapters and versioned plugin APIs.

Future protocol names in this list are architectural extension targets, not implemented support claims.

## 5. Data formats and compatibility policy

- Keep canonical records in versioned JSON schemas initially, with a normalized relational store (SQLite for offline/single-user; PostgreSQL for shared workshop/service deployments) and optional content-addressed object storage for large source artifacts.
- Use stable UUID/URN identifiers, explicit units, physical quantity types, endian/signedness, addressing, and exact protocol/profile revisions.
- Use append-only provenance and evidence events; keep source blobs immutable and hash-addressed.
- Define schema migrations and import/export compatibility tests before changing a released schema.
- Keep standards-specific parsers in independent crates. Preserve source dialect and unknown attributes so newer upstream syntax does not silently disappear.
- Store DBC, ODX/PDX, A2L, ARXML, LDF, MDF, S-record, Intel HEX, binary images, capture files and PDF service documents as distinct artifact classes.
- A schema validates shape; it does not prove truth, legal redistribution, authenticity or vehicle applicability.

## 6. Diagnostics, safety and programming boundaries

The diagnostic engine must distinguish transport failure, timeout, negative response, unsupported service, unsupported variant, stale data and policy denial. Every result should record VIN (when verified), ECU HW/SW, adapter/driver, network/addressing, profile revision, timestamp and evidence.

Read-only operations are the first supported milestone. Any future write/coding/flash operation requires a separate reviewed safety case, exact ECU and file compatibility, source/license rights, verified backup, stable monitored power, authenticated authorization, interruption recovery, post-write verification and controlled bench/vehicle qualification. Never expose a generic write button merely because a UDS service codec exists.

High-voltage systems require dedicated training, isolation controls and procedures; software must not present itself as a substitute for those controls.

## 7. Product architecture required for a 30-year horizon

- Rust core libraries remain UI-agnostic and protocol-agnostic.
- Stable versioned application API shared by desktop, Android and iOS clients.
- Native shells own OS permissions, USB/Bluetooth/serial access, updates and secure storage; protocol behavior stays in Rust.
- VCI adapters are separate implementations with capability declarations, driver provenance and conformance suites.
- Offline-first local database and signed, reviewable dataset packs; optional sync must be conflict-aware and preserve source revisions.
- Plugin runtime must enforce permissions and process isolation, verify signatures, pin dependencies and provide an API compatibility contract.
- Export all workshop records in documented, non-proprietary formats so the shop is not locked into OAE.
- Maintain reproducible builds, SBOMs, dependency policy, backups, schema migrations and a long-term release/support policy.

## 8. Missing foundations to track

- Persistent vehicle/ECU knowledge graph and importer pipeline for OBDb and other lawful datasets.
- DBC parser/decoder for the 58 pinned OpenDBC files is implemented in Rust and exposed in the GUI; exact vehicle applicability and coverage expansion remain open work.
- ODX/PDX, A2L, ARXML, LDF and MDF readers, each with independent licensing and conformance review.
- SocketCAN and J2534 adapter drivers; serial/Bluetooth ELM327 is a limited OBD adapter, not a universal VCI.
- CAN capture/replay, trace annotations, bus topology and gateway routing model.
- Native desktop/mobile shells, signed distribution and OS-level device permissions.
- Secure plugin runtime, update channel and dataset pack manager.
- Hardware-in-the-loop labs, vehicle test fixtures, safety evidence and regression corpus.
- Shop workflows: vehicle history, inspection reports, DTC snapshots, live data logs, freeze frames, service procedures, work orders and auditable customer exports.

## 9. Acceptance rule

A feature is not “supported” because a schema field or GUI panel exists. It must have parser/unit tests, provenance, documented scope, applicable integration tests, and the appropriate level of evidence. Hardware and vehicle claims require named adapter/driver and exact vehicle/ECU variants. OEM-validated claims require authorized documentation or conformance evidence.
