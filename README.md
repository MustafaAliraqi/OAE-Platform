# OAE Platform

**Open Automotive Engineering Platform** is an experimental, read-only automotive software workbench. Its current focus is standards-based OBD-II, CAN/DBC analysis, a shared Rust API, and evidence-tracked open data. It is not a universal vehicle diagnostic product, and no ECU programming operation is exposed.

## Project stage

- **Core:** Rust workspace with DBC parsing, OBD-II and ELM327 serial support, Linux SocketCAN receive, Classical CAN ISO-TP/UDS, a virtual ECU, a SQLite knowledge store, and read-only firmware inspection.
- **GUI:** the Arabic mobile-first web workbench connects to the Rust API when served by `oae-app-server` or run in the Tauri shell. The GitHub Pages PWA is a static web client; it has no Rust backend and cannot access vehicle adapters.
- **Vehicles and data:** 58 pinned MIT OpenDBC CAN databases and a separately attributed catalogue of 374 upstream vehicle/platform labels. The labels are searchable but do **not** mean OAE diagnostics or ECU compatibility. SAE J1979 data is a separate CC BY-SA dataset with attribution and pre-launch contact obligations.
- **Desktop GUI:** the Tauri native shell packages the same Arabic workbench for Windows (MSI/NSIS), Linux (DEB/AppImage), and macOS (DMG) through the tagged native-release workflow. The GUI uses the in-process Rust API.
- **Android:** an arm64 debug APK is available as a temporary Actions artifact for testing. A signed APK/AAB release is built only after repository signing secrets and the `ENABLE_ANDROID_RELEASE=true` Actions variable are configured.
- **iOS:** the native Tauri shell and iOS project scaffolding are present. A signed IPA is built only after Apple signing secrets and the `ENABLE_IOS_RELEASE=true` Actions variable are configured; no IPA can be produced without the developer's Apple signing assets.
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

### Native platform releases and signing

Push a version tag such as `v0.1.0` or manually run the **Release** workflow to build desktop installers. The workflow runs workspace quality checks first and packages the Tauri GUI with its in-process Rust API:
- Windows x64: MSI and NSIS installers.
- Linux x64: DEB and AppImage.
- macOS: DMG.

The Android debug workflow remains available for debug-signed test-channel use. To publish signed Android APK/AAB packages in the Release workflow, create a dedicated Android upload keystore and add these GitHub Actions repository secrets:
- `ANDROID_KEYSTORE_BASE64`: base64-encoded JKS/PKCS12 keystore.
- `ANDROID_KEYSTORE_PASSWORD`
- `ANDROID_KEY_ALIAS`
- `ANDROID_KEY_PASSWORD`

Then set repository Actions variable `ENABLE_ANDROID_RELEASE` to `true`. Keep the keystore and passwords private; never commit them.

For iOS, use an Apple Distribution certificate exported as a password-protected `.p12` and an App Store provisioning profile for bundle identifier `com.oaeplatform.workbench`. Add these repository secrets:
- `APPLE_CERTIFICATE`: base64-encoded `.p12`.
- `APPLE_CERTIFICATE_PASSWORD`
- `APPLE_SIGNING_IDENTITY`: exact Apple Distribution identity name.
- `APPLE_PROVISIONING_PROFILE`: base64-encoded provisioning profile.

Then set repository Actions variable `ENABLE_IOS_RELEASE` to `true`. Apple Developer membership, certificate, profile, bundle-ID registration, and any App Store Connect submission remain the account owner's responsibility. The workflow exports an IPA; it does not submit the app to the App Store.

If either enable variable is not set to `true`, that mobile release job is intentionally skipped; desktop packages can still be published. The workflow's release notes/checksums identify the artifacts actually included.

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
