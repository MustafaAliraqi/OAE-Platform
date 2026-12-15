# Virtual CAN bus

`oae-virtual-can` provides a deterministic, in-memory CAN bus for unit and integration tests.

## Implemented behavior

- Register any number of logical endpoints.
- Optional identifier/mask filters per endpoint, with an optional Standard/Extended identifier-format constraint.
- Validate every transmitted frame using `oae-can`.
- Deliver frames to matching peer endpoints; a sender does not receive its own frame.
- Attach monotonically increasing logical timestamps and source endpoint IDs.
- Inject one-shot drop or duplicate faults.
- Inspect pending queue depth and receive frames in FIFO order.
- Retire endpoints on explicit close and channel drop; clear their pending queues and exclude retired endpoints from delivery and queue-capacity checks. Endpoint IDs remain stable and are not reused.
- Share the bus through VirtualCanNetwork; VirtualCanChannel implements the existing CanChannel trait and applies a receive timeout while polling the shared in-memory bus.
- Bound each endpoint receive queue (default 1024 frames); a send that would overflow any recipient fails atomically without partial delivery. The one-shot fault remains armed when a send is rejected by queue capacity.

## Determinism and limitations

VirtualCanBus itself is a single-threaded deterministic data structure and does not use wall-clock time. VirtualCanNetwork serializes access with a mutex and its channel wrapper uses wall-clock polling to honor CanChannel receive timeouts. Logical ticks order delivered copies; they are not milliseconds, bit times, or a simulation of arbitration latency. Concurrent send ordering depends on mutex acquisition order, so deterministic replay requires the caller to serialize concurrent transmissions. Closing or dropping a VirtualCanChannel retires its endpoint and clears queued frames. Retired endpoint IDs are not reused, preserving the IDs held by other channels; only the active endpoint count is reported. The current fault model does not model bit errors, bus-off, error frames, retransmission, arbitration, bandwidth, CAN ACK behavior, electrical faults, or controller-specific behavior. It is not a SocketCAN replacement and does not establish physical adapter compatibility.

The repository now includes a software integration test that connects two VirtualCanChannels through Classical CAN ISO-TP and UdsClient, with a VirtualEcuNode serving the synthetic VIN response. This validates the software path only; it does not model bus arbitration or prove physical VCI/vehicle compatibility.
