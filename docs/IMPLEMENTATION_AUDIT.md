# OAE Platform implementation audit

This audit describes the Android/data follow-up on `feat/android-apk-and-current-data`, based on `main` commit `e23a28f` (PR #20). Local Rust, frontend, provenance, and configuration checks pass; the APK artifact itself remains unverified until the GitHub Actions workflow completes.

## Executive status

OAE is an experimental, read-only engineering workbench with a Rust workspace, a shared GUI API, a local web interface, and a Tauri native shell. Several protocol and data-analysis paths are implemented, but this is not a qualified vehicle diagnostics product:

- The Android application is a Tauri scaffold. An automated arm64 debug APK build is configured, using Tauri CLI 2.11.5/API 36 because CLI 2.13.1 requires the unavailable API 37 package. The APK artifact is available only after that workflow succeeds; there is no stable release APK.
- iOS IPA production is deferred; it requires macOS/Xcode and Apple signing assets.
- Windows, Linux and macOS native-shell CI checks compile the Rust shell. They do not prove an installable desktop package or hardware access.
- ELM327 serial OBD-II and Linux SocketCAN receive paths exist in software, but no physical VCI or vehicle has been qualified.
- No OEM ECU inventory or verified ECU-specific diagnostics pack is included. No ECU write, coding, unlock, flashing or recovery operation is exposed.

## Current feature boundary

| Area | Implemented | Not established |
|---|---|---|
| GUI | Arabic mobile-first web workbench; Rust local server and Tauri command bridge; VIN shape validation; manual standard DTC/PID decoding; DBC selection/decoding; Intel HEX inspection and binary comparison | A persistent online service, complete workshop workflow, signed desktop installer, or hardware-tested UI |
| OBD-II | Standard request/response path over serial ELM327, limited live PID reads, common PID decoders, DTC parsing, supported-PID bitmap parsing, separately licensed SAE J1979 definitions | Complete SAE PID/mode support, OEM enhanced diagnostics, tested adapters, or a tested vehicle |
| CAN/DBC | 58 pinned MIT OpenDBC files, DBC signal parser/decoder, Linux Classical CAN SocketCAN interface discovery and receive-only frame read | All-make coverage, exact ECU/trim compatibility, CAN FD, J2534, DoIP, or physical loopback qualification |
| Vehicle data | 374 upstream OpenDBC model/platform labels with pinned source-file Git blob IDs; versioned vehicle/ECU profile schema | The labels are not OAE support claims. No verified ECU part-number cross-reference, OEM DID catalogue, universal vehicle database, or real compatibility record |
| ISO-TP/UDS | Classical CAN normal-addressing ISO-TP software path, Flow Control, bounded reassembly and UDS P2/P2* transaction engine | CAN FD, alternate addressing, async/multi-ECU sessions, broad UDS services, DID dictionaries, and hardware/OEM conformance |
| Firmware | Read-only Intel HEX parser and binary comparison | S-record, calibrated memory maps, OEM firmware, write/flash/recovery behavior |
| Plugins | Manifest and permission validation | Plugin execution, sandbox enforcement, signing or distribution |
| Android | Native-shell assets and a CI workflow definition for a debug APK | A successful APK artifact is not confirmed until the workflow run passes; no stable release key or Play Store publishing |
| iOS/Desktop | Tauri source shell; Linux/Windows/macOS Rust checks | iOS IPA and signed/installable Tauri desktop artifacts |

## Open data provenance

- `data/automotive/opendbc/` contains 58 DBC files from `commaai/opendbc`, MIT-licensed at the pinned revision in its manifest. The validator checks each local file against its Git blob SHA.
- `mobile-app/assets/opendbc-vehicle-catalog.json` lists names explicitly stated in upstream `CarDocs` definitions. Each entry points to its pinned upstream file and blob ID. The catalogue does not say that OAE can diagnose, communicate with, or safely control the named model.
- `data/automotive/obdb/SAEJ1979/` is a distinct CC BY-SA 4.0 dataset. Its attribution, share-alike and pre-launch contact requirements remain applicable.
- Unknown ECU, trim, market and model-year applicability stays unknown. Do not convert a public model label or DBC filename into a compatibility guarantee.

## Rechecked pull-request and Actions history

The recent PRs are merged, and the previous failures are resolved in source:

- PR #17 fixed DBC multiplex decoding, ELM327 carriage-return response handling, and OBDb validation behavior.
- PR #18 fixed Rust 1.85 Clippy and cross-platform SocketCAN imports.
- PR #19 preserved pinned OBDb bytes on Windows and added native-shell build checks. Its Windows run then revealed the missing Windows `.ico`.
- PR #20 added the platform icon set. Its Rust CI run passed on Linux, Windows, macOS and the Rust 1.85 job.
- An older `feat/elm327-live-scan` run failed before PR #17/#18 fixes landed. Its multiplexing, Clippy and platform-conditional compile errors are fixed on current main; the branch itself is not a current release candidate.

The push workflow following PR #20 had Linux, Windows and MSRV succeed, while its macOS job was cancelled; that run's overall `failure` conclusion is due to the cancelled job, not a Linux/Windows compile failure. The separate PR #20 check run passed all four jobs. macOS packaging is not required for the current Android APK objective.

## Validation commands

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo fmt --manifest-path apps/native/Cargo.toml -- --check
cargo clippy --manifest-path apps/native/Cargo.toml --locked --all-targets -- -D warnings
cargo check --manifest-path apps/native/Cargo.toml --locked --all-targets
python scripts/validate_automotive_data.py
python scripts/validate_opendbc_bundle.py
python scripts/validate_opendbc_vehicle_catalog.py
python scripts/validate_obdb_saej1979.py
```

The Android workflow additionally initializes the Tauri Android project, builds an arm64 debug APK, and verifies its debug signature before artifact upload. A build result applies only to its exact commit SHA.

## Remaining work and external dependencies

1. Make a repeatable, debuggable Android APK artifact available through a successful Actions run; establish a controlled release-signing process before public distribution.
2. Defer IPA packaging until a macOS/Xcode runner and Apple signing assets are available.
3. Qualify named physical ELM327 and SocketCAN adapters on an isolated bench, recording model, firmware, driver, bitrate and exact tests. Do not claim compatibility without evidence.
4. Add vehicle/ECU records only from redistributable, traceable sources or authorized observations, with exact applicability and evidence level.
5. Continue completing read-only diagnostic coverage and the UI around supported operations; no generic ECU write path.
6. Add dependency license inventory, SBOM, advisory policy, pinned action policy, signed release provenance and stable artifact distribution.

External standards, OEM documentation, vehicle datasets, VCI hardware, drivers and signing credentials cannot be fabricated from source code. Review [`ROADMAP.md`](ROADMAP.md), [`HARDWARE_SUPPORT.md`](HARDWARE_SUPPORT.md), [`SAFETY.md`](SAFETY.md) and [`STANDARDS_AND_DATA_SOURCES.md`](STANDARDS_AND_DATA_SOURCES.md) before extending these boundaries.
