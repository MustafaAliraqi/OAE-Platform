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

The Release workflow builds native Tauri installers from this shell: Windows MSI/NSIS, Linux DEB/AppImage, and macOS DMG. The GUI dispatches to the shared Rust API in-process. These are software packages only; physical adapter and vehicle compatibility remain unqualified.

Platform icon assets are generated from `mobile-app/assets/oae-icon.svg`. To regenerate them, run `cargo tauri icon ../../mobile-app/assets/oae-icon.svg --output icons` from this directory.

## Mobile release signing

The Android debug workflow produces a temporary arm64 test APK. For signed Android APK/AAB release artifacts, configure the repository Actions secrets `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, and `ANDROID_KEY_PASSWORD`, then set the repository Actions variable `ENABLE_ANDROID_RELEASE=true`.

For a signed iOS IPA, configure `APPLE_CERTIFICATE` (base64 password-protected Apple Distribution P12), `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, and `APPLE_PROVISIONING_PROFILE` (base64 provisioning profile), then set `ENABLE_IOS_RELEASE=true`. The provisioning profile must match bundle identifier `com.oaeplatform.workbench`. Apple Developer account access and signing assets must be supplied by the app owner; the repository cannot create those credentials.

Mobile release jobs are skipped unless their enable variable is set to `true`. Do not commit signing files, passwords, or private keys. Signed package builds do not constitute App Store / Play Store submission or vehicle-hardware qualification.

## Local development

Install Tauri prerequisites for the host OS, then run `cargo tauri dev` from this directory. Build a native desktop bundle locally with `cargo tauri build`.

## API and permissions

The native shell exposes only one application command, `dispatch_api`, which dispatches the same versioned, read-only API used by the local desktop server. Device access permissions must be added only alongside a concrete adapter implementation and least-privilege platform capability declarations. No ECU write/programming operation is exposed.
