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

The Rust CI matrix checks formatting, Clippy and compilation of this shell on Linux, Windows and macOS. A separate Android workflow builds and signature-checks a debug APK; neither workflow produces signed release installers or tests hardware compatibility. iOS packaging is deferred.

Platform icon assets are generated from `mobile-app/assets/oae-icon.svg`. To regenerate them, run `cargo tauri icon ../../mobile-app/assets/oae-icon.svg --output icons` from this directory.

## Android debug APK

The `Android APK` workflow initializes the Android project, builds one arm64 debug APK and verifies its debug signature. A successful run publishes a 30-day GitHub Actions artifact. The APK is signed with that run's temporary debug key; it is for testing only and cannot serve as a stable Play Store release or update channel.

```sh
rustup target add aarch64-linux-android
cd apps/native
npx --yes @tauri-apps/cli@2.13.1 android init --ci
npx --yes @tauri-apps/cli@2.13.1 android dev
npx --yes @tauri-apps/cli@2.13.1 android build --ci --debug --apk --target aarch64
```

Android builds require JDK 17+, Android SDK platform/build tools and the NDK. No iOS IPA is built; iOS packaging is deferred until a macOS/Xcode environment and Apple signing assets are available. USB/Bluetooth VCI access is not implemented.

## API and permissions

The native shell exposes only one application command, `dispatch_api`, which dispatches the same versioned, read-only API used by the local desktop server. Device access permissions must be added only alongside a concrete adapter implementation and least-privilege platform capability declarations. No ECU write/programming operation is exposed.
