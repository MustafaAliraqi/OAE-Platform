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

A Linux SocketCAN adapter crate now discovers Linux CAN network interfaces through sysfs and opens a Classical CAN raw socket through the audited `socketcan` 3.5 library. It supports standard/extended CAN data frames and bounded receive timeouts. It does not configure interface bitrate, CAN FD, controller listen-only mode, electrical state or bus recovery. The adapter's `listen_only` option is a software transmit guard only. No physical adapter/vehicle loopback has yet been qualified; do not treat the implementation as hardware-tested until a named interface, controller, bitrate and loopback test are recorded.

The `oae-diagnostic` crate adapts a supplied `CanChannel` to Classical CAN ISO-TP and UDS. Combining it with SocketCAN creates the software path to Linux CAN hardware, but it does not imply any VCI model is qualified. A serial ELM327-compatible OBD-II transport is implemented for standard PID/DTC request-response operations, but has not been tested on a physical adapter or vehicle. It does not expose raw CAN/J2534 or OEM enhanced diagnostics. J2534, CAN FD and DoIP drivers remain unimplemented.
