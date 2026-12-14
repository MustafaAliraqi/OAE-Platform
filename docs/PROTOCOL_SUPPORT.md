# Protocol support policy

## Implemented in this repository

- UDS request encoding for DiagnosticSessionControl (0x10), ReadDataByIdentifier (0x22), ReadDtcInformation (0x19) and TesterPresent (0x3E).
- Basic positive/negative response decoding and service correlation.
- OBD-II request modes for current data and stored/pending/permanent trouble codes.
- OBD-II response parsing, standardized two-byte DTC decoding, and common PID decoders for RPM, vehicle speed and coolant temperature.
- Classical CAN ISO-TP single, first, consecutive and flow-control frame parsing.
- Classical CAN ISO-TP payload segmentation into frames.

These are protocol primitives and common decoders, not a complete diagnostic stack. ISO-TP does not yet implement a timed session, receive reassembly, flow-control scheduling, padding policy, extended/mixed addressing, or CAN FD escape-length formats. UDS does not yet implement timing, session keep-alive scheduling, security access, routine control, download/upload or OEM-specific behavior. OBD-II does not yet include the full PID catalogue, Mode 06/09 decoders, multi-ECU response arbitration or physical transport.

## Planned

- ISO-TP session state machine, reassembly, flow-control and timing.
- Classical CAN and CAN FD transport.
- Complete legislated OBD-II PID and monitor coverage.
- UDS workflow and timing layer.
- KWP2000 for applicable legacy vehicles.
- DoIP (ISO 13400).
- SAE J1939 for applicable commercial/heavy-duty platforms.
- LIN analysis where hardware and scope justify it.

## Support labels

- Implemented: code exists and has unit tests.
- Simulated: tested against a project simulator only.
- Hardware-tested: tested with named hardware and documented setup.
- Vehicle-tested: tested against an identified vehicle/ECU/software variant.
- OEM-validated: validated against authorized manufacturer procedures or conformance evidence.

Never label a protocol or vehicle fully supported merely because a parser or message encoder exists.
