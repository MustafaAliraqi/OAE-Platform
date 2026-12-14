# Protocol support policy

## Implemented in source (not a complete diagnostic stack)

- CAN 2.0 / Classical CAN frame model with standard/extended identifier range checks and CAN FD payload-length validation.
- Classical CAN ISO-TP single, first, consecutive and flow-control frame parsing.
- Classical CAN ISO-TP payload segmentation and receive-side reassembly with sequence checking, bounded 12-bit length, reset and padding truncation.
- Deterministic Classical CAN ISO-TP transmit state machine: First Frame / Single Frame start, Flow Control CTS/WAIT/OVERFLOW, block-size enforcement, STmin pacing, WAIT-frame limits and N_Bs timeout checks. The caller supplies time and performs actual I/O.
- Bounded virtual CAN endpoint queues with atomic queue-overflow rejection and endpoint retirement on channel close/drop.
- ISO-TP STmin decoding for 0x00–0x7F milliseconds and 0xF1–0xF9 100-microsecond units; reserved values are rejected.
- UDS request encoding and decoding for the implemented DiagnosticSessionControl (0x10), ReadDataByIdentifier (0x22), ReadDtcInformation (0x19) and TesterPresent (0x3E) subset; positive/negative response decoding and encoding.
- Basic UDS positive/negative response decoding and response-service correlation; negative responses must have exactly three bytes.
- UDS transaction manager over a complete-payload channel: P2 timeout, P2* continuation for NRC 0x78, bounded response-pending count with pre-increment limit enforcement, non-zero P2/P2* validation, DID/subfunction/session echo validation, TesterPresent suppression, and P2/P2* learning from a valid DiagnosticSessionControl response.
- Classical CAN normal-addressing ISO-TP adapter over the existing CanChannel trait: outgoing segmentation, Flow Control CTS/WAIT/OVERFLOW, block-size and STmin enforcement, N_Bs timeout, incoming reassembly, automatic unlimited-block-size Flow Control and N_Cr timeout.
- VirtualCanNetwork/VirtualCanChannel adapter implementing CanChannel, plus a one-request-at-a-time synthetic VirtualEcuNode over UdsChannel. The integration test exercises UdsClient -> ISO-TP -> virtual CAN -> VirtualEcuNode and a multi-frame VIN response.
- Validated ReadDTCInformation request builder for supported subfunctions 0x01 and 0x02; missing status masks and unimplemented subfunctions are rejected.
- OBD-II request encoding for Mode 01, Mode 03, Mode 07 and Mode 0A; request-shape/PID-echo validation, standardized two-byte DTC formatting, four-byte supported-PID bitmap decoding for aligned 0x00–0xE0 bases, with the 0x100 continuation represented without u8 wraparound, and exact-length decoders for RPM, vehicle speed and coolant temperature.

The list above describes source functionality, not proof of full ISO/SAE conformance or support for a real ECU.

## Known protocol gaps

### CAN / CAN FD
- No physical CAN socket, bus state/error-frame model, timestamping, arbitration scheduling, bus-load metrics or capture/replay.
- No complete CAN FD ISO-TP payload handling or CAN FD escape-length support.

### ISO-TP (ISO 15765-2)
- The current CanChannel adapter is synchronous and single-channel; it has no cancellation token, async scheduler, multi-ECU demultiplexer or configurable receive Flow Control block-size policy.
- The adapter uses Classical CAN normal addressing only; normal-fixed, extended and mixed addressing, CAN FD escape-length frames and 32-bit First Frame lengths are absent.
- No per-channel multi-ECU transfer demultiplexing, padding policy or hardware integration.

### UDS (ISO 14229)
- No S3 session timeout management or periodic TesterPresent scheduler; the transaction manager handles only request/response timing and suppress-positive-response behavior.
- Only the implemented request types receive typed echo checks; most service-specific response lengths, DID codecs, and DTC status semantics remain undefined.
- No RoutineControl, CommunicationControl, Read/WriteMemoryByAddress, RequestDownload, TransferData, RequestTransferExit or OEM workflows.
- No security-access implementation. Do not infer support for protected services from the presence of a service ID or request encoder.

### OBD-II / SAE J1979
- No live supported-PID discovery workflow across ECUs or complete PID length/scaling catalogue. A four-byte bitmap decoder is implemented.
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
