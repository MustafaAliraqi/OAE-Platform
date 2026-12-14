# OAE Platform

**Open Automotive Engineering Platform** — an extensible, open platform for automotive diagnostics, vehicle-network analysis, ECU data engineering, and (only where explicitly validated) programming workflows.

> Status: early foundation / experimental. This repository is not yet a universal vehicle diagnostic or ECU flashing product. Hardware support and vehicle coverage are capability-based and must be proven by repeatable tests.

## Project goals

- One consistent architecture for multiple VCI adapters and operating systems.
- Reusable transport and protocol engines, independent from OEM-specific behavior.
- Diagnostic workflows with traceable results.
- Safe analysis of CAN captures and ECU binary files.
- A versioned vehicle/ECU knowledge base with evidence and confidence metadata.
- A plugin system that does not require changing the core for every new adapter or vehicle profile.
- Simulation-first development, followed by hardware-in-the-loop and real-vehicle validation.

## Repository layout

    crates/
      oae-core/       Shared domain types, capabilities, and safety decisions
      oae-can/        CAN frame model and validation
      oae-transport/  Hardware-independent VCI adapter contracts
      oae-isotp/      Classical CAN ISO-TP framing and receive reassembly
      oae-uds/        UDS request/response primitives (ISO 14229)
      oae-obd/        OBD-II modes, DTC parsing and common PID decoders
      oae-firmware/   Read-only Intel HEX parser and binary diff
      oae-vehicle-db/ Evidence-backed vehicle and ECU profile schema
      oae-plugin-api/ Plugin manifest and permission validation
      oae-simulator/  Deterministic virtual ECU for development and tests
      oae-cli/        Initial command-line entry point
    docs/
      ARCHITECTURE.md
      ROADMAP.md
      PROTOCOL_SUPPORT.md
      HARDWARE_SUPPORT.md
      SAFETY.md
      DATA_MODEL.md
      TESTING.md
      RELEASE.md

## Current foundation

The initial implementation establishes typed domain models, CAN frame validation, a hardware-independent adapter contract, Classical CAN ISO-TP frame primitives and receive reassembly, UDS request/response primitives, OBD-II request and common PID/DTC decoders, read-only Intel HEX parsing and binary comparison, evidence-backed vehicle/ECU profile validation, plugin manifest permission validation, a deterministic virtual ECU, and a CLI demonstration.

The CLI also validates vehicle profiles and plugin manifests, inspects Intel HEX files, compares binary files, and exercises a virtual ECU. It intentionally does not implement physical ECU flashing, security-access bypasses, immobilizer operations, or safety-system modification. ISO-TP includes Classical CAN frame parsing, segmentation and receive-side reassembly with sequence checking. Timed sessions, flow-control scheduling, timeout handling and physical transport integration remain unimplemented. Plugin manifests are validated, but plugin loading and sandbox enforcement are not implemented.

## Quick start

Requirements: Rust stable toolchain.

    cargo fmt --all -- --check
    cargo test --workspace
    cargo run -p oae-cli -- about
    cargo run -p oae-cli -- simulate-vin
    cargo run -p oae-cli -- validate-vehicle-profile examples/profiles/example-vehicle.json
    cargo run -p oae-cli -- validate-plugin-manifest examples/plugins/example-parser.json

## Design principles

1. **Evidence over claims:** a vehicle or function is supported only when its exact ECU/software variant and test evidence are recorded.
2. **Capabilities over assumptions:** the application queries adapter capabilities instead of assuming every VCI supports every bus or feature.
3. **Layer separation:** transport, protocol, OEM behavior, diagnostic workflows, and programming policy are separate concerns.
4. **Safe by default:** no write operation is exposed by this foundation. Future programming work requires compatibility checks, explicit authorization, stable-power checks, backup/recovery planning, and hardware validation.
5. **Open interfaces, replaceable implementations:** integrations are behind traits and versioned contracts.
6. **Respect data rights:** OEM documents, calibration definitions, firmware, and vendor SDKs must be used only under appropriate rights.

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Roadmap](docs/ROADMAP.md)
- [Protocol support policy](docs/PROTOCOL_SUPPORT.md)
- [Hardware support policy](docs/HARDWARE_SUPPORT.md)
- [Safety model](docs/SAFETY.md)
- [Vehicle and ECU data model](docs/DATA_MODEL.md)
- [Testing strategy](docs/TESTING.md)
- [Release policy](docs/RELEASE.md)
- [Changelog](CHANGELOG.md)
- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)

## License

The repository currently has no committed LICENSE file and GitHub reports no repository license metadata. The project owner's previously selected license must be added verbatim before redistribution terms can be stated. Do not infer a license from the repository name or source headers.
