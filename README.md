# OAE Platform

**Open Automotive Engineering Platform** — an extensible platform for automotive diagnostics, vehicle-network analysis, ECU data engineering and (only where explicitly validated) programming workflows.

> Status: early foundation / experimental. This is not a universal vehicle diagnostic or ECU flashing product. Hardware support and vehicle coverage are capability-based and must be proven by repeatable tests.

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
      oae-isotp/      Classical CAN ISO-TP frame primitives and reassembly
      oae-uds/        UDS request/response primitives (ISO 14229)
      oae-obd/        OBD-II modes, DTC parsing and common PID decoders
      oae-firmware/   Read-only Intel HEX parser and binary diff
      oae-vehicle-db/ Evidence-backed vehicle and ECU profile schema
      oae-plugin-api/ Plugin manifest and permission validation
      oae-simulator/  Deterministic virtual ECU for development and tests
      oae-cli/        Initial command-line entry point

## Current implementation boundary

The workspace includes shared domain types, CAN frame validation, hardware-independent adapter traits, Classical CAN ISO-TP parsing/segmentation/reassembly, basic UDS request/response codecs, OBD-II request and common PID/DTC decoders, read-only Intel HEX parsing and binary comparison, evidence-backed profile validation, plugin manifest validation, a minimal virtual ECU and a CLI.

The ISO-TP implementation is not a complete timed session: flow-control scheduling, block-size handling, N_Bs/N_Cr timeouts, addressing modes, CAN FD and physical transport integration are not implemented. UDS does not yet provide a transaction manager, P2/P2* lifecycle, S3 keep-alive, complete service codecs or OEM-specific behavior. Plugin manifests are validated, but plugin loading and sandbox enforcement are not implemented. No physical VCI driver or physical ECU programming workflow exists.

The CLI validates vehicle profiles and plugin manifests, inspects Intel HEX files, compares binary files, shows policy prerequisites and exercises a virtual ECU. Simulator success is not evidence of hardware or vehicle compatibility.

## Quick start

Requirements: Rust stable toolchain.

    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    cargo run -p oae-cli -- about
    cargo run -p oae-cli -- simulate-vin
    cargo run -p oae-cli -- validate-vehicle-profile examples/profiles/example-vehicle.json
    cargo run -p oae-cli -- validate-plugin-manifest examples/plugins/example-parser.json

## Engineering principles

1. **Evidence over claims:** support is recorded per operation and exact ECU/software variant.
2. **Capabilities over assumptions:** query adapter capabilities instead of assuming every VCI supports every bus or feature.
3. **Layer separation:** transport, protocol, OEM behavior, diagnostic workflows and programming policy remain separate.
4. **Safe by default:** no physical write operation is exposed by this foundation. Future programming requires exact compatibility, explicit authorization, monitored power, verified backup/recovery and bench validation.
5. **Open interfaces, replaceable implementations:** integrations use versioned contracts.
6. **Respect data rights:** OEM documents, calibration definitions, firmware and vendor SDKs must be used only under appropriate rights.
7. **Unknown stays unknown:** missing ECU IDs, addresses, DID definitions, pinouts and compatibility data must not be filled with guesses.

## Documentation

- [Architecture](docs/ARCHITECTURE.md)
- [Roadmap](docs/ROADMAP.md)
- [Detailed implementation audit and missing-work register](docs/IMPLEMENTATION_AUDIT.md)
- [Standards and data-source register](docs/STANDARDS_AND_DATA_SOURCES.md)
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

The repository currently has no committed LICENSE file and GitHub reports no repository license metadata. The project owner's selected license must be added verbatim before redistribution terms can be stated. Do not infer a license from the repository name or source headers.
