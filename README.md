# OAE Platform

**Open Automotive Engineering Platform** is an experimental, read-only automotive software workbench. Its current focus is standards-based OBD-II, CAN/DBC analysis, a shared Rust API, and evidence-tracked open data. It is not a universal vehicle diagnostic product, and no ECU programming operation is exposed.

## Project stage

- **Core:** Rust workspace with DBC parsing, OBD-II and ELM327 serial support, Linux SocketCAN receive, Classical CAN ISO-TP/UDS, a virtual ECU, a SQLite knowledge store, and read-only firmware inspection.
- **GUI:** the Arabic mobile-first web workbench connects to the Rust API when served by `oae-app-server` or run in the Tauri shell. The GitHub Pages PWA is a static web client; it has no Rust backend and cannot access vehicle adapters.
- **Vehicles and data:** 58 pinned MIT OpenDBC CAN databases and a separately attributed catalogue of 374 upstream vehicle/platform labels. The labels are searchable but do **not** mean OAE diagnostics or ECU compatibility. SAE J1979 data is a separate CC BY-SA dataset with attribution and pre-launch contact obligations.
- **Android:** the Android APK workflow builds an arm64 debug APK and publishes it as a 30-day GitHub Actions artifact when the workflow succeeds. It is for testing, not a Play Store release, and uses the ephemeral runner's debug signing key. It is not yet a stable release download.
- **iOS:** IPA packaging is deferred. It requires macOS/Xcode and Apple signing assets; no IPA is currently produced.
- **Hardware:** SocketCAN and ELM327 paths exist in software, but no physical VCI or vehicle has been qualified. J2534, CAN FD and OEM-enhanced diagnostics are not implemented.

**No real-vehicle compatibility, adapter qualification, OEM validation, or ECU write support is claimed.** Simulator and source-dataset evidence are not hardware/vehicle evidence.

## Build and run

Requirements: Rust stable; the native Tauri shell currently requires Rust 1.92 or newer.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p oae-cli -- about
cargo run -p oae-cli -- simulate-vin
cargo run -p oae-app-server
```

Open `http://127.0.0.1:8765` for the connected local web workbench. The server binds to loopback. Standard OBD-II live reads need a supported serial ELM327 adapter; CAN capture needs an already configured Linux SocketCAN interface. Neither path has physical hardware qualification.

The Tauri shell is in `apps/native/`. Install the Tauri prerequisites for the host OS, then run `cargo tauri dev` there. CI checks the shell on Windows, Linux and macOS; installable desktop bundles and signatures are not currently published.

### Android test APK

The **Android APK** GitHub Actions workflow initializes the Tauri Android project and builds an arm64 debug APK. After a successful run, download `oae-platform-android-arm64-debug-<commit>` from that run's **Artifacts** section. Artifacts expire after 30 days and are not Play Store builds; use a stable, organization-controlled signing key before distributing a release.

To build locally, install the Android SDK/NDK and Java 17+, then run:

```sh
rustup target add aarch64-linux-android
cargo install tauri-cli --version 2.11.5 --locked --force
cargo tauri android init --ci
cargo tauri android build --ci --debug --apk --target aarch64 --ignore-version-mismatches
```

The Android workflow temporarily uses Tauri CLI 2.11.5 with API 36 because CLI 2.13.x currently requires Android API 37, which is not yet available from Google's SDK repository. The native app still uses Tauri 2.13.1; the CLI version mismatch is explicitly ignored for Android scaffolding/build only. Re-align the CLI when API 37 becomes available.

### Mobile web app

`mobile-app/` is also an installable PWA. GitHub Pages publishes its static files; the offline shell and OpenDBC vehicle-label catalogue work there, but API-backed diagnostics require the local Rust server or native Tauri shell. Installing the PWA does not create an APK or IPA and does not grant native USB/Bluetooth access.

## Automotive data

- [`data/automotive/opendbc/`](data/automotive/opendbc/README.md) contains the pinned DBC snapshot and its MIT notice.
- [`mobile-app/assets/opendbc-vehicle-catalog.json`](mobile-app/assets/opendbc-vehicle-catalog.json) preserves 374 explicit model/platform labels from the same upstream revision, with source-file Git blob IDs.
- [`data/automotive/obdb/SAEJ1979/`](data/automotive/obdb/SAEJ1979/README.md) carries the separately licensed standard OBD-II data pack.
- [`docs/STANDARDS_AND_DATA_SOURCES.md`](docs/STANDARDS_AND_DATA_SOURCES.md) records sourcing and rights policy.

Run the automotive data checks with:

```sh
python scripts/validate_automotive_data.py
python scripts/validate_opendbc_bundle.py
python scripts/validate_opendbc_vehicle_catalog.py
python scripts/validate_obdb_saej1979.py
```

## Safety and evidence limits

Do not infer compatibility from a make/model/year label, DBC filename, example profile, schema, generic PID, or simulator response. Unknown vehicle/ECU identifiers remain unknown. All current firmware tools are read-only; there is no ECU unlock, coding, flashing, or recovery workflow. Review [`docs/ROADMAP.md`](docs/ROADMAP.md), [`docs/HARDWARE_SUPPORT.md`](docs/HARDWARE_SUPPORT.md), and [`docs/SAFETY.md`](docs/SAFETY.md) before extending diagnostic or adapter behavior.

## Repository map

| Path | Purpose |
|---|---|
| `crates/` | Rust protocol, diagnostic, data, simulator, API and CLI crates |
| `apps/native/` | Tauri desktop/mobile shell |
| `mobile-app/` | Arabic web/PWA workbench and searchable open vehicle-label catalogue |
| `data/automotive/` | Pinned, licensed datasets and provenance manifests |
| `docs/` | Architecture, support boundaries, safety and roadmap |

Original OAE code is MIT-licensed. Third-party datasets, standards, dependencies, OEM information and vendor SDKs retain their own rights and licenses; see [`LICENSE`](LICENSE) and each dataset's notice.
