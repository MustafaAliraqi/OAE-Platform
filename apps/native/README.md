# OAE native application shell

This is the native Tauri 2 shell for the shared OAE workbench. It reuses the Arabic responsive UI in `mobile-app/` and calls the same Rust `oae-app-api` in-process through the `dispatch_api` command. It does not run a local HTTP server inside the native app.

The native shell currently requires Rust 1.92 or newer because of its resolved Tauri dependency graph. This is separate from the core workspace's Rust 1.85 minimum. On Linux, install the Tauri GTK/WebKitGTK 4.1 development prerequisites before building.

## Desktop development

Install the Tauri 2 prerequisites for your OS, then:

```sh
cargo install tauri-cli --version "^2"
cd apps/native
cargo tauri dev
```

Build a native desktop bundle with `cargo tauri build`.

The Rust CI matrix checks formatting, Clippy and compilation of this shell on Linux, Windows and macOS. It does not produce installable desktop bundles, nor does it test Android/iOS packaging, signing or hardware compatibility.

Platform icon assets are generated from `mobile-app/assets/oae-icon.svg`. To regenerate them, run `cargo tauri icon ../../mobile-app/assets/oae-icon.svg --output icons` from this directory.

## Android and iOS initialization

Tauri mobile project generation requires the Android SDK/NDK and JDK for Android, and Xcode on macOS for iOS:

```sh
cd apps/native
cargo tauri android init
cargo tauri android dev
cargo tauri android build

cargo tauri ios init
cargo tauri ios dev
cargo tauri ios build
```

An installable/signed Android APK/AAB or iOS IPA still requires platform SDKs, signing identities/profiles and platform-specific validation. This scaffold is not a claim that APK/IPA artifacts have been built or that USB/Bluetooth VCI access is implemented.

## API and permissions

The native shell exposes only one application command, `dispatch_api`, which dispatches the same versioned, read-only API used by the local desktop server. Device access permissions must be added only alongside a concrete adapter implementation and least-privilege platform capability declarations. No ECU write/programming operation is exposed.
