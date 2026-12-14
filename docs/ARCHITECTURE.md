# Architecture

## Architectural style

OAE uses a layered, capability-driven architecture. The initial workspace is library-first; the desktop application and physical VCI adapters are deliberately deferred until their contracts and tests are established.

## Layers

1. Application: CLI, future desktop UI, workshop workflows and external API.
2. Vehicle domain: vehicle/ECU identities, variants, topology and evidence-backed profiles.
3. Domain engines: diagnostics, programming orchestration, calibration and firmware analysis.
4. Protocol: UDS, OBD-II, KWP2000, J1939, DoIP and OEM-specific behavior.
5. Transport: ISO-TP, CAN/CAN FD, K-Line and Ethernet.
6. Hardware abstraction: J2534, SocketCAN, vendor SDK adapters, serial and network interfaces.
7. Physical hardware: VCI adapters, bench interfaces, vehicle networks and ECUs.

## Dependency direction

Higher-level workflows may depend on lower-level contracts. Transport and protocol crates must not depend on GUI code or OEM database implementations. OEM profiles describe behavior and data; they do not own hardware I/O.

## Core contracts

- Adapter discovery returns stable device IDs and declared capabilities.
- A transport session exposes bounded send/receive operations and explicit timeouts.
- Protocol codecs are deterministic and transport-independent.
- OEM profiles are versioned data with provenance.
- Every diagnostic result records vehicle/ECU identity, adapter, profile version, timestamp and test context.
- Programming is a separate workflow with policy gates, not a generic side effect of UDS transport.
- Firmware parsers are read-only and must preserve sparse address semantics and validate source checksums.
- Vehicle support claims are per-operation and require evidence metadata.
- Plugin manifests declare API compatibility and permissions; runtime isolation must enforce those permissions.

## Error model

Preserve layer context (adapter, transport, protocol, profile and policy). Timeouts, malformed frames, unsupported capabilities, negative UDS responses and policy denials must remain distinguishable.

## Concurrency

A physical adapter should have one owner for each channel. Requests are serialized according to protocol/session rules. Parallelism across ECUs is permitted only when topology and OEM procedure allow it.

## Data flow

Vehicle Profile -> ECU Profile -> Required Capabilities -> Adapter Selection -> Transport -> Protocol -> Workflow -> Evidence-backed Result

## Current implementation boundary

The workspace includes shared domain types, CAN frame validation, adapter traits, Classical CAN ISO-TP frame primitives, basic UDS and OBD-II codecs, read-only Intel HEX parsing, binary diffing, evidence-backed vehicle profile validation, plugin manifest validation, a deterministic virtual ECU and a CLI. It does not yet include a physical CAN socket, J2534 DLL loader, ISO-TP session timing/flow-control engine, plugin runtime/sandbox, OEM profile repository service, desktop UI, A2L parser or physical programming.
