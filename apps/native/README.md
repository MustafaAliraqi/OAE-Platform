# OAE native application shell

This is the native Tauri 2 shell for the shared OAE workbench. It reuses the Arabic responsive UI in `mobile-app/` and calls the same Rust `oae-app-api` in-process through the `dispatch_api` command. It does not run a local HTTP server inside the native app.

## Desktop development

Install the Tauri 2 prerequisites for your OS, then:

```sh
cargo install tauri-cli --version "^2"
cargo tauri dev --manifest-path apps/native/Cargo.toml
```

Build a native desktop bundle with `cargo tauri build --manifest-path apps/native/Cargo.toml`.

## Android and iOS initialization

Tauri mobile project generation requires the Android SDK/NDK and JDK for Android, and Xcode on macOS for iOS:

```sh
cargo tauri android init --manifest-path apps/native/Cargo.toml
cargo tauri android dev --manifest-path apps/native/Cargo.toml
cargo tauri android build --manifest-path apps/native/Cargo.toml

cargo tauri ios init --manifest-path apps/native/Cargo.toml
cargo tauri ios dev --manifest-path apps/native/Cargo.toml
cargo tauri ios build --manifest-path apps/native/Cargo.toml
```

An installable/signed Android APK/AAB or iOS IPA still requires platform SDKs, signing identities/profiles and platform-specific validation. This scaffold is not a claim that APK/IPA artifacts have been built or that USB/Bluetooth VCI access is implemented.

## API and permissions

The native shell exposes only one application command, `dispatch_api`, which dispatches the same versioned, read-only API used by the local desktop server. Device access permissions must be added only alongside a concrete adapter implementation and least-privilege platform capability declarations. No ECU write/programming operation is exposed.
