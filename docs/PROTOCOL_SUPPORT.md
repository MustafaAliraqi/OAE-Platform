# Protocol support policy

## Implemented in source (not a complete diagnostic stack)

- CAN 2.0 / Classical CAN frame model with standard/extended identifier range checks and CAN FD payload-length validation.
- Classical CAN ISO-TP single, first, consecutive and flow-control frame parsing.
- Classical CAN ISO-TP payload segmentation and receive-side reassembly with sequence checking, bounded 12-bit length, reset and padding truncation.
- Deterministic Classical CAN ISO-TP transmit state machine: First Frame / Single Frame start, Flow Control CTS/WAIT/OVERFLOW, block-size enforcement, STmin pacing, WAIT-frame limits and N_Bs timeout checks. The caller supplies time and performs actual I/O.
- Bounded virtual CAN endpoint queues with atomic queue-overflow rejection.
- ISO-TP STmin decoding for 0x00–0x7F milliseconds and 0xF1–0xF9 100-microsecond units; reserved values are rejected.
- UDS request encoding for DiagnosticSessionControl (0x10), ReadDataByIdentifier (0x22), ReadDtcInformation (0x19) and TesterPresent (0x3E).
- Basic UDS positive/negative response decoding and response-service correlation; negative responses must have exactly three bytes.
- UDS transaction manager over a complete-payload channel: P2 timeout, P2* continuation for NRC 0x78, bounded response-pending count, DID/subfunction/session echo validation, TesterPresent suppression, and P2/P2* learning from a valid DiagnosticSessionControl response.
- UDS transaction manager over a complete-payload channel: P2 timeout, P2* handling for NRC 0x78, bounded response-pending count, DID/subfunction echo validation, TesterPresent suppression, and P2/P2* learning from a valid DiagnosticSessionControl response.
- Validated ReadDTCInformation request builder for supported subfunctions 0x01 and 0x02; missing status masks and unimplemented subfunctions are rejected.
- OBD-II request encoding for Mode 01, Mode 03, Mode 07 and Mode 0A; standardized two-byte DTC formatting, supported-PID bitmap decoding for 0x00–0xE0 ranges, and strict-length decoders for RPM, vehicle speed and coolant temperature.

The list above describes source functionality, not proof of full ISO/SAE conformance or support for a real ECU.

## Known protocol gaps

### CAN / CAN FD
- No physical CAN socket, bus state/error-frame model, timestamping, arbitration scheduling, bus-load metrics or capture/replay.
- No complete CAN FD ISO-TP payload handling or CAN FD escape-length support.

### ISO-TP (ISO 15765-2)
- No integrated bidirectional timed session coordinating transmitter, receiver, transport I/O and cancellation.
- The transmit state machine returns frames to the caller; it does not send Flow Control or Consecutive Frames through a physical adapter.
- No receive-side N_Cr timeout, automatic Flow Control generation, cancellation token or wall-clock scheduler.
- No normal-fixed, extended or mixed addressing implementation.
- No extended 32-bit First Frame length form or complete CAN FD support.
- No per-channel multi-ECU transfer demultiplexing, padding policy or hardware integration.

### UDS (ISO 14229)
- No S3 session timeout management or periodic TesterPresent scheduler; the transaction manager handles only request/response timing and suppress-positive-response behavior.
- No integrated UDS-to-ISO-TP-to-CAN adapter implementation in the repository; UdsClient requires a caller-provided complete-payload channel.
- Only the implemented request types receive typed echo checks; most service-specific response lengths, DID codecs, and DTC status semantics remain undefined.
- No RoutineControl, CommunicationControl, Read/WriteMemoryByAddress, RequestDownload, TransferData, RequestTransferExit or OEM workflows.
- No security-access implementation. Do not infer support for protected services from the presence of a service ID or request encoder.

### OBD-II / SAE J1979
- No supported-PID bitmap discovery or complete PID length/scaling catalogue.
- No complete Mode 02 freeze-frame, Mode 04 clear-DTC, Mode 05, Mode 06, Mode 08, Mode 09 or other applicable legislated data coverage.
- No readiness/monitor results, multi-ECU arbitration or source-address preservation.
- No manufacturer-enhanced diagnostic data pack.

### Planned protocols
- KWP2000 / ISO 14230 for applicable legacy vehicles.
- DoIP / ISO 13400 for Ethernet diagnostics.
- SAE J1939 for heavy-duty vehicles.
- LIN where an identified hardware and product requirement justifies it.

## Implementation requirements before claiming support

1. Pin the applicable standard edition and jurisdiction.
2. Implement a stateful transport/session engine, not only frame encoders.
3. Add standard-derived golden vectors and malformed-input/property/fuzz tests.
4. Integrate with a simulator and deterministic fault injection.
5. Validate against identified adapter hardware and driver versions.
6. Validate against exact ECU hardware/software identifiers.
7. Publish per-operation evidence, limitations and data rights.

## Support labels

- Implemented: source exists and has relevant tests.
- CI-verified: exact commit passed the automated workflow.
- Simulated: tested against a project simulator only.
- Hardware-tested: tested with named hardware and documented setup.
- Vehicle-tested: tested against an identified vehicle and ECU software/hardware variant.
- OEM-validated: validated against authorized manufacturer procedures or conformance evidence.

Never label a protocol or vehicle fully supported merely because a parser, enum, schema or message encoder exists.
