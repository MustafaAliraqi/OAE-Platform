# DBC engine and current automotive data capability

## What is implemented in this change

- A Rust `oae-dbc` crate parses DBC message (`BO_`) and signal (`SG_`) definitions.
- Decodes little-endian Intel and big-endian Motorola signals, signed/unsigned raw values, scaling, offsets, units, min/max metadata, message/signal comments, value tables, and simple multiplexed signals.
- Embeds the pinned 58-file OpenDBC snapshot as a searchable catalog in the Rust application.
- Exposes `list_can_databases` and `decode_can_frame` through the GUI application API.
- Adds an Arabic CAN workbench panel that selects a DBC database and decodes a supplied frame through Rust.
- Adds tests for bit extraction, signed values, multiplexing, all 58 DBC parser inputs, catalog metadata and a BYD Atto 3 wheel-speed message fixture.

## Explicit limitations

This is an offline DBC file parser and a decoder for supplied CAN frames. It does not open a physical CAN bus, select the correct network for a vehicle, establish OEM applicability, identify an ECU, read diagnostic trouble codes, or transmit CAN frames. The 58 files cover selected platforms/subsystems only. Multiplexing is supported for simple selector/value branches; advanced DBC constructs and all vendor-specific attributes are not yet guaranteed. The user must verify exact vehicle, model year, market, ECU and bus before interpreting a decoded signal.

DBC data is not equivalent to a diagnostic database. UDS DID definitions, ECU HW/SW numbers, security access, flash maps, firmware, pinouts and programming procedures remain separate data classes and require independent sources and evidence.

## Test plan

CI runs formatting, clippy, workspace tests, cross-platform builds, and the existing automotive provenance validators. The API test parses every embedded DBC source and decodes the BYD Atto 3 wheel-speed message fixture. A green CI run is software verification only, not hardware or vehicle validation.
