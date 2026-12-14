# Testing strategy

## Test layers

1. **Unit tests:** parsers, codecs, validators and deterministic state transitions.
2. **Golden vectors:** standards-derived CAN, ISO-TP, UDS, OBD-II and firmware-format vectors. Do not copy proprietary OEM vectors or claim conformance from self-authored examples.
3. **Property tests:** frame length boundaries, malformed inputs, parser invariants, supported-PID bitmap boundaries and binary diff consistency.
4. **Fuzz tests:** untrusted CAN logs, protocol payloads, JSON profiles, plugin manifests and firmware files.
5. **Simulation:** VirtualCanNetwork channels, Classical CAN ISO-TP and VirtualEcuNode provide an end-to-end software test path. Regression coverage includes closed-endpoint retirement, queue-overflow atomicity, drop/duplicate injection, ISO-TP deadlines and WAIT limits, exact OBD PID payload lengths, VIN shape validation, and malformed Proposed-operation limitation rejection. The virtual bus does not model arbitration/electrical behavior, and the ECU fixture is synthetic.
6. **Hardware-in-the-loop:** named VCI models, driver versions and controlled ECU bench setups.
7. **Vehicle validation:** exact vehicle/ECU hardware/software identifiers and repeatable procedures.

## Evidence rules

A simulator result cannot be promoted to hardware-tested or vehicle-tested. Test reports must record the exact code commit, adapter and driver versions, ECU identifiers, test method, result and limitations.

## Safety-sensitive tests

Physical programming must remain disabled unless a dedicated test plan covers power loss, transport loss, invalid firmware, wrong ECU identity, interrupted transfer, recovery and post-programming verification for the exact ECU variant. Do not use customer vehicles as the first test environment.

## Current CI

GitHub Actions runs formatting, Clippy, unit tests, release CLI build, example profile validation, example plugin validation and a virtual ECU smoke test on Ubuntu, Windows and macOS. A separate Rust 1.85 MSRV job runs Clippy, tests and a CLI build on Ubuntu; formatting is checked with the stable toolchain in the cross-platform matrix. Release assets are gated on the full OS quality matrix and the Rust 1.85 MSRV job. Hardware-in-the-loop and real-vehicle validation are not part of CI.
