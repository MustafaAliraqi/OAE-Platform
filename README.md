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
      oae-virtual-can/ Deterministic in-memory CAN bus and fault injection
      oae-isotp/      Classical CAN ISO-TP frame primitives and reassembly
      oae-uds/        UDS codecs and P2/P2* transaction manager (ISO 14229)
      oae-diagnostic/ Classical CAN ISO-TP adapter over CanChannel, integrated with UDS
      oae-obd/        OBD-II modes, DTC parsing and common PID decoders
      oae-firmware/   Read-only Intel HEX parser and binary diff
      oae-vehicle-db/ Evidence-backed vehicle and ECU profile schema
      oae-plugin-api/ Plugin manifest and permission validation
      oae-simulator/  Deterministic virtual ECU for development and tests
      oae-cli/        Initial command-line entry point

## Current implementation boundary

The workspace includes shared domain types, CAN frame validation, hardware-independent adapter traits, a deterministic in-memory CAN bus with identifier filters, bounded endpoint queues and one-shot drop/duplicate fault injection, Classical CAN ISO-TP parsing/segmentation/reassembly, UDS request/response codecs and a P2/P2* transaction manager, OBD-II request and common PID/DTC decoders, including supported-PID bitmap parsing, read-only Intel HEX parsing and binary comparison, evidence-backed profile validation, plugin manifest validation, a minimal virtual ECU and a CLI.

The virtual CAN bus uses logical ticks only. It does not simulate bit timing, arbitration, bus-off, physical errors or electrical behavior. ISO-TP now has a caller-driven transmit state machine for Flow Control, block size, STmin, WAIT/OVERFLOW and N_Bs checks, plus receive-side reassembly. It is not yet an integrated bidirectional session: receive-side N_Cr timing, automatic flow-control transmission, cancellation, addressing modes and physical transport integration remain incomplete. UDS now provides a caller-channel transaction manager with P2/P2* response timing, NRC 0x78 continuation, bounded pending responses and basic DID/session/subfunction echo checks. It does not provide S3 keep-alive scheduling, an integrated ISO-TP/CAN channel, complete service codecs or OEM-specific behavior. Plugin manifests are validated, but plugin loading and sandbox enforcement are not implemented. No physical VCI driver or physical ECU programming workflow exists.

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
- [Virtual CAN bus](docs/VIRTUAL_CAN.md)
- [Safety model](docs/SAFETY.md)
- [Vehicle and ECU data model](docs/DATA_MODEL.md)
- [Testing strategy](docs/TESTING.md)
- [Release policy](docs/RELEASE.md)
- [Changelog](CHANGELOG.md)
- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)

## License

This project is licensed under the MIT License; see [LICENSE](LICENSE). Third-party components and datasets retain their own licenses and attribution requirements. The MIT license for this repository does not relicense third-party dependencies or grant rights to OEM standards, firmware, calibration files, vendor SDKs, or vehicle data.
