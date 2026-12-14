# Architecture

## Architectural style
OAE uses a layered, capability-driven architecture. The initial workspace is library-first; desktop UI and physical VCI adapters are separate deliverables, not implied by the current abstractions.

## Layers
1. Application: CLI, future desktop UI, workshop workflows and external API.
2. Vehicle domain: vehicle/ECU identities, variants, topology and evidence-backed profiles.
3. Domain engines: diagnostics, programming orchestration, calibration and firmware analysis.
4. Protocol: UDS, OBD-II, KWP2000, J1939, DoIP and OEM-specific behavior.
5. Transport: Classical CAN ISO-TP session adapter, CAN/CAN FD, K-Line and Ethernet.
6. Hardware abstraction: J2534, SocketCAN, vendor SDK adapters, serial and network interfaces.
7. Physical hardware: VCI adapters, bench interfaces, vehicle networks and ECUs.

## Dependency direction
Higher-level workflows may depend on lower-level contracts. Transport and protocol crates must not depend on GUI code or OEM database implementations. OEM profiles describe behavior and data; they do not own hardware I/O.

## Core contracts
- Adapter discovery returns stable device IDs and declared capabilities.
- A transport session exposes bounded send/receive operations, cancellation and explicit timeouts.
- Protocol codecs are deterministic and transport-independent.
- OEM profiles are versioned data with provenance, licensing and evidence.
- Every diagnostic result records vehicle/ECU identity, adapter, profile version, timestamp and test context.
- Programming is a separate workflow with policy gates, not a generic side effect of UDS transport.
- Firmware parsers are read-only and preserve sparse address semantics while validating source checksums.
- Vehicle support claims are per-operation and require evidence metadata.
- Plugin manifests declare API compatibility and permissions; runtime isolation must enforce them.

## Error model
Preserve layer context (adapter, transport, protocol, profile and policy). Timeouts, malformed frames, unsupported capabilities, negative UDS responses, cancellation and policy denials must remain distinguishable.

## Concurrency
A physical adapter should have one owner for each channel. Requests are serialized according to protocol/session rules. Parallelism across ECUs is permitted only when topology and OEM procedure allow it. ISO-TP reassembly state must be scoped to a specific channel and addressing tuple; do not share one reassembler across unrelated ECUs.

## Data flow
Vehicle Profile -> ECU Profile -> Required Capabilities -> Adapter Selection -> Transport -> Protocol -> Workflow -> Evidence-backed Result

## Trust boundaries
- VCI drivers and native plugins are untrusted process boundaries.
- Vehicle profiles and firmware/log files are untrusted input.
- Dataset provenance and license metadata are required before publishing contributed profiles.
- Sensor readings, user confirmation and profile metadata must remain distinct evidence types.
- A schema validator is not a signature verifier; a permission declaration is not runtime enforcement.

## Current implementation boundary
The workspace currently includes shared domain types, CAN frame validation, adapter traits, a Classical CAN normal-addressing ISO-TP adapter over CanChannel with N_Bs/N_Cr and Flow Control, a UDS P2/P2* transaction manager, a synthetic VirtualEcuNode, a VirtualCanNetwork CanChannel implementation, OBD-II primitives, read-only Intel HEX parsing, binary diffing, stronger evidence/profile validation, plugin manifest validation and a CLI. It still does not include a physical CAN socket, J2534 DLL loader, CAN FD ISO-TP, extended ISO-TP addressing, cancellation, S3 session scheduler, plugin runtime/sandbox, OEM profile repository, desktop UI, A2L parser or physical programming.
