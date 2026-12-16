# Graphical application API

## Purpose

`oae-app-api` is the first shared application boundary for the planned native clients. It keeps UI code independent from Rust domain crates and defines a versioned JSON request/response contract suitable for a desktop/mobile IPC bridge.

## API v1 commands

- `get_status`: returns product/API version and explicit availability flags.
- `validate_vin`: checks VIN character/length shape only; it does not identify a vehicle or validate the check digit.
- `inspect_intel_hex`: validates Intel HEX and returns sparse address bounds and byte count.
- `compare_binary_hex`: compares byte arrays represented as hex and returns changed regions.
- `simulate_virtual_ecu_vin`: returns a clearly labelled synthetic simulator response.

The JSON boundary has bounded input sizes. Errors are returned to the caller; malformed input is not silently repaired.

## Security and product boundary

All operations in API v1 are read-only. No command opens a physical adapter, transmits on a vehicle bus, changes ECU configuration, clears diagnostic trouble codes or programs firmware. The simulator response is never evidence of a real vehicle identity.

## Native client architecture

The intended clients are separate Android and iOS application targets (including iPad layouts) and desktop targets for Windows, Linux and macOS. They must share the same API contract and core Rust services, while keeping OS-specific device integrations behind platform adapters. A responsive interface is not a substitute for platform-specific USB/Bluetooth permissions, signing, driver installation or device validation.

## Acceptance

A command is complete only when its contract is documented, bounded, covered by Rust tests and connected to a UI action with visible success/error states. Each hardware and vehicle capability must retain its own evidence level.
