# Virtual CAN bus

`oae-virtual-can` provides a deterministic, in-memory CAN bus for unit and integration tests.

## Implemented behavior

- Register any number of logical endpoints.
- Optional identifier/mask filters per endpoint.
- Validate every transmitted frame using `oae-can`.
- Deliver frames to matching peer endpoints; a sender does not receive its own frame.
- Attach monotonically increasing logical timestamps and source endpoint IDs.
- Inject one-shot drop or duplicate faults.
- Inspect pending queue depth and receive frames in FIFO order.
- Bound each endpoint receive queue (default 1024 frames); a send that would overflow any recipient fails atomically without partial delivery. The one-shot fault remains armed when a send is rejected by queue capacity.

## Determinism and limitations

The bus is single-threaded and does not use wall-clock time. Logical ticks order deliveries; they are not milliseconds, bit times, or a simulation of arbitration latency. The current fault model does not model bit errors, bus-off, error frames, retransmission, arbitration, bandwidth, CAN ACK behavior, electrical faults, or controller-specific behavior. It is not a SocketCAN replacement and does not establish physical adapter compatibility.

The virtual bus is a foundation for connecting the existing ISO-TP, UDS, and simulator crates in subsequent integration work. It does not itself claim an end-to-end diagnostic transaction.
