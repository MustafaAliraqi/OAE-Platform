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
      oae-dbc/        DBC parsing, signal extraction and pinned OpenDBC catalog
      oae-socketcan/  Linux Classical CAN raw SocketCAN adapter
      oae-knowledge/  Versioned SQLite automotive knowledge graph and evidence store
      oae-elm327/     Serial ELM327 standard OBD-II adapter
      oae-transport/  Hardware-independent VCI adapter contracts
      oae-virtual-can/ Deterministic in-memory CAN bus, fault injection and CanChannel adapter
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

The workspace includes shared domain types, CAN frame validation, a Rust DBC parser with 58 embedded OpenDBC databases, a Linux SocketCAN raw-frame adapter, a versioned SQLite knowledge store, hardware-independent adapter traits, a deterministic in-memory CAN bus with identifier filters, bounded endpoint queues, one-shot drop/duplicate fault injection, endpoint retirement on close/drop and a CanChannel wrapper, Classical CAN ISO-TP parsing/segmentation/reassembly, UDS request/response codecs and a P2/P2* transaction manager, OBD-II request and common PID/DTC decoders, including supported-PID bitmap parsing and exact-length checks for implemented RPM/speed/coolant PIDs, read-only Intel HEX parsing and binary comparison, evidence-backed profile validation, plugin manifest validation, a minimal virtual ECU and a CLI.

VirtualCanNetwork exposes the in-memory bus through CanChannel endpoints. Its logical ticks are not physical time, and the bus does not simulate arbitration, bus-off, electrical faults or controller behavior. The oae-diagnostic crate adapts a supplied CanChannel to Classical CAN normal-addressing ISO-TP, including Flow Control, block size, STmin, N_Bs, N_Cr and automatic receive Flow Control. UdsClient provides P2/P2* and NRC 0x78 handling. VirtualEcuNode can serve one decoded UDS request over a UdsChannel; an integration test exercises the full software path through VirtualCanNetwork and a multi-frame VIN response. These are software tests, not hardware or vehicle qualification. Remaining gaps include CAN FD/extended addressing, cancellation, async/multi-ECU sessions, S3 keep-alive scheduling, broad service codecs, OEM data and physical VCI drivers. Plugin manifests are validated, but plugin loading and sandbox enforcement are not implemented. No physical VCI driver or physical ECU programming workflow exists.

The CLI validates vehicle profiles and plugin manifests, inspects Intel HEX files, compares binary files, shows policy prerequisites and exercises a virtual ECU. Simulator success is not evidence of hardware or vehicle compatibility.

## Quick start

Requirements: Rust stable toolchain.

    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    cargo run -p oae-app-server
    cargo run -p oae-cli -- about
    cargo run -p oae-cli -- simulate-vin
    cargo run -p oae-cli -- validate-vehicle-profile examples/profiles/example-vehicle.json
    cargo run -p oae-cli -- validate-plugin-manifest examples/plugins/example-parser.json

## Connected graphical interface

Run `cargo run -p oae-app-server` and open `http://127.0.0.1:8765`. The local Rust server embeds and serves the responsive Arabic GUI, then routes `/api/v1` requests directly into `oae-app-api`. The GUI currently uses the Rust engine for VIN shape validation, Intel HEX inspection, binary comparison, standard OBD-II DTC decoding, and the implemented RPM/speed/coolant PID decoders. The server binds only to loopback and rejects unexpected Host/Origin headers. It is a local browser GUI, not yet a native desktop window. The mobile PWA remains a web client; Android APK/iOS IPA packaging and native Rust FFI are not implemented.

The OBD-II decode panels accept manually supplied response bytes. They do not perform live vehicle reads. Physical VCI discovery/drivers, ECU-specific definitions, and ECU programming remain unavailable.

## Engineering principles

1. **Evidence over claims:** support is recorded per operation and exact ECU/software variant.
2. **Capabilities over assumptions:** query adapter capabilities instead of assuming every VCI supports every bus or feature.
3. **Layer separation:** transport, protocol, OEM behavior, diagnostic workflows and programming policy remain separate.
4. **Safe by default:** no physical write operation is exposed by this foundation. Future programming requires exact compatibility, explicit authorization, monitored power, verified backup/recovery and bench validation.
5. **Open interfaces, replaceable implementations:** integrations use versioned contracts.
6. **Respect data rights:** OEM documents, calibration definitions, firmware and vendor SDKs must be used only under appropriate rights.
7. **Unknown stays unknown:** missing ECU IDs, addresses, DID definitions, pinouts and compatibility data must not be filled with guesses.

## Documentation

- [Long-horizon automotive infrastructure (2006–2056)](docs/LONG_TERM_INFRASTRUCTURE.md)
- [DBC engine and OpenDBC integration](docs/DBC_ENGINE.md)
- [Persistent automotive knowledge database](docs/KNOWLEDGE_DATABASE.md)
- [ELM327 and standard OBD-II support](docs/ELM327_OBD.md)
- [OBDb SAE J1979 data pack](data/automotive/obdb/SAEJ1979/README.md)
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


## Run the desktop application

Download the latest **portable desktop package** from [GitHub Releases](https://github.com/MustafaAliraqi/OAE-Platform/releases), extract it, then open the launcher inside the extracted folder:

- **Windows:** double-click `OAE-Platform.bat`.
- **macOS:** double-click `OAE-Platform.command`. If macOS blocks the first launch, use the Gatekeeper/Open Anyway flow for an app downloaded from the internet.
- **Linux:** run `./OAE-Platform.sh` from the extracted folder.

The launcher opens an interactive menu. Choose a tool by number; file-based tools ask for the required file paths. The portable packages include the compiled program, so Rust is not required to run them. The command-line options remain available for scripts and advanced use. This is a terminal application, not a graphical window or browser application.

A portable desktop package is published when a `vX.Y.Z` tag is pushed. The release workflow builds Windows x86-64, Linux x86-64 and macOS packages.

### Native desktop and mobile shells

A Tauri 2 native application shell now lives in `apps/native/`. It reuses the shared Arabic workbench and calls the Rust application API in-process; it is designed to generate native desktop, Android and iOS projects. The shell is a source scaffold, not a published binary: Android APK/AAB and iOS IPA artifacts have not yet been built or signed, and physical VCI USB/Bluetooth permissions/drivers are not implemented. See [native app build instructions](apps/native/README.md).

The local desktop server remains available at `cargo run -p oae-app-server`. Native packaging requires each platform's SDK, build tools and signing configuration.

### Publish the first release without using Git commands

Open the repository's **Actions** tab, select **Release**, click **Run workflow**, choose the `main` branch, enter a version such as `v0.1.0`, then click **Run workflow**. After the quality checks and desktop builds succeed, GitHub publishes the Windows, macOS and Linux portable packages under [Releases](https://github.com/MustafaAliraqi/OAE-Platform/releases). Future releases can also be triggered by pushing a matching version tag.


## Mobile interface (PWA)

A mobile-first Arabic interface is available in `mobile-app/`. It is an installable Progressive Web App (PWA) for Android and iPhone browsers, with an offline app shell. It is currently a UI prototype: it does not connect to a physical vehicle/VCI and does not yet call the Rust diagnostic engines. The Firmware workspace now includes browser-local, read-only Intel HEX structural/checksum inspection and binary comparison with SHA-256; these tools run on selected files in the browser and are not a bridge to the Rust engine.

The `Deploy mobile web app` GitHub Actions workflow publishes the folder to GitHub Pages when Pages is configured to use **GitHub Actions**. Once deployed, open the Pages URL on Android Chrome and use **Install app / Add to Home screen**; on iPhone, open the URL in Safari, tap **Share**, then **Add to Home Screen**. The iOS PWA is not an App Store IPA. A signed IPA requires a native iOS wrapper, Apple signing assets and an appropriate Apple Developer account. Android APK packaging can be added with a Capacitor/Android wrapper after the web UI and native integration are ready.
