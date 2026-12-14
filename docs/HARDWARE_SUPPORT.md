# Hardware support policy

## Adapter categories

- J2534 Pass-Thru devices (Windows vendor DLL interface).
- SocketCAN-compatible Linux adapters.
- Native USB/serial adapters with documented protocols.
- Ethernet/DoIP interfaces.
- Vendor SDK integrations where redistribution and use are permitted.

## Capability model

Each adapter declares only capabilities verified by implementation and tests: Classical CAN, CAN FD, channel count, ISO-TP offload, DoIP, K-Line, voltage monitoring, programmable pins and supported operating systems.

## Driver requirements

- Explicit connect/disconnect lifecycle.
- Stable device identity and useful diagnostics.
- Bounded timeouts and cancellation.
- No hidden retries for non-idempotent operations.
- Thread-safe ownership of channels.
- Clear distinction between unsupported capability and transient I/O failure.
- Adapter conformance tests and documented firmware/driver versions.

## Vendor SDKs

Vendor SDKs must not be copied into the repository unless redistribution is permitted. Prefer runtime integration with a user-installed vendor driver when redistribution is not permitted. Do not bypass device authentication or access controls.

## Current status

No physical adapter driver is implemented. The oae-diagnostic crate adapts an existing CanChannel to Classical CAN ISO-TP and UDS; it does not discover, open or drive a physical VCI. The simulator and mock-channel tests are not evidence of hardware compatibility.
