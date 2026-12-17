# Local Rust-backed GUI runtime

## Start

Install the stable Rust toolchain, then run from the repository root:

```sh
cargo run -p oae-app-server
```

Open `http://127.0.0.1:8765`. The server embeds the current `mobile-app` files at compile time, so the GUI and engine API are shipped as one executable. The process must remain running while using the local GUI.

## API

The browser posts JSON commands to `POST /api/v1`. The server forwards them to `oae_app_api::dispatch_json` and returns the engine response. `GET /health` is a local health check.

Implemented commands:

- `get_status`: reports experimental read-only mode and unavailable physical VCI/programming.
- `validate_vin`: validates VIN shape only; it does not resolve vehicle identity or validate the check digit.
- `inspect_intel_hex`: invokes the Rust Intel HEX parser.
- `compare_binary_hex`: invokes the Rust binary diff implementation.
- `decode_obd_trouble_codes`: decodes standard OBD-II DTC bytes supplied by the user.
- `decode_obd_pid`: decodes standard PID 0x05, 0x0C and 0x0D response bytes.
- `simulate_virtual_ecu_vin`: returns synthetic simulator data and must never be represented as a real vehicle response.

## Security and limitations

The HTTP listener binds to `127.0.0.1:8765`, accepts only loopback Host/Origin values, limits request bodies, and serves only embedded static paths. It does not expose a network listener to other devices.

This is a local browser GUI backed by Rust, not yet a native desktop window. The mobile PWA can still be deployed as a web shell, but the local API is not hosted by GitHub Pages. Android/iOS native targets, APK/IPA builds, JNI/FFI integration, physical VCI drivers, and live vehicle sessions are not part of this change. No ECU write/programming command is exposed.
