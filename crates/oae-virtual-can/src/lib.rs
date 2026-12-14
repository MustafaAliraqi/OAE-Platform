#![forbid(unsafe_code)]

//! Deterministic in-memory CAN bus for protocol integration tests.
//!
//! This is a software test double, not a physical CAN interface. Time is
//! represented by monotonically increasing logical ticks; no wall clock,
//! thread scheduling, or operating-system timing is involved.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use oae_can::{CanFrame, CanFrameError};
use oae_transport::{CanChannel, TransportError};
use thiserror::Error;

/// A CAN identifier filter. A frame matches when (frame.id & mask) == (id & mask).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanFilter {
    pub id: u32,
    pub mask: u32,
    /// Optional CAN identifier format. None preserves identifier-only filtering.
    pub format: Option<oae_can::CanFormat>,
}

impl CanFilter {
    pub const fn new(id: u32, mask: u32) -> Self {
        Self {
            id,
            mask,
            format: None,
        }
    }

    pub const fn with_format(id: u32, mask: u32, format: oae_can::CanFormat) -> Self {
        Self {
            id,
            mask,
            format: Some(format),
        }
    }

    pub fn matches(&self, frame: &CanFrame) -> bool {
        self.format.map_or(true, |format| format == frame.format)
            && frame.id & self.mask == self.id & self.mask
    }
}

/// One-shot deterministic fault applied to the next transmitted frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FaultInjection {
    #[default]
    None,
    DropNext,
    DuplicateNext,
}

/// A frame delivered to an endpoint, with deterministic logical time and source identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BusFrame {
    pub timestamp_ticks: u64,
    pub source_endpoint: usize,
    pub frame: CanFrame,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum VirtualBusError {
    #[error("endpoint index {0} does not exist")]
    InvalidEndpoint(usize),
    #[error("endpoint {0} is closed")]
    ClosedEndpoint(usize),
    #[error(transparent)]
    InvalidFrame(#[from] CanFrameError),
    #[error("endpoint {endpoint} receive queue is full (capacity {capacity})")]
    QueueFull { endpoint: usize, capacity: usize },
}

#[derive(Debug, Default)]
struct Endpoint {
    active: bool,
    filter: Option<CanFilter>,
    inbox: VecDeque<BusFrame>,
}

/// A deterministic, single-threaded virtual CAN bus.
///
/// Endpoints receive matching frames from all other endpoints. The sender
/// does not receive its own transmission.
#[derive(Debug)]
pub struct VirtualCanBus {
    endpoints: Vec<Endpoint>,
    next_tick: u64,
    fault: FaultInjection,
    queue_capacity: usize,
}

impl Default for VirtualCanBus {
    fn default() -> Self {
        Self {
            endpoints: Vec::new(),
            next_tick: 0,
            fault: FaultInjection::None,
            queue_capacity: 1024,
        }
    }
}

impl VirtualCanBus {
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a bus with a fixed per-endpoint receive queue capacity.
    /// Capacity zero intentionally prevents all successful deliveries.
    pub fn with_queue_capacity(queue_capacity: usize) -> Self {
        Self {
            queue_capacity,
            ..Self::default()
        }
    }

    pub fn queue_capacity(&self) -> usize {
        self.queue_capacity
    }

    /// Register an endpoint. None accepts every CAN identifier.
    pub fn register_endpoint(&mut self, filter: Option<CanFilter>) -> usize {
        let id = self.endpoints.len();
        self.endpoints.push(Endpoint {
            active: true,
            filter,
            inbox: VecDeque::new(),
        });
        id
    }

    /// Retire an endpoint without shifting the stable indices of other endpoints.
    /// Retired endpoint IDs are not reused.
    pub fn unregister_endpoint(&mut self, endpoint: usize) -> Result<(), VirtualBusError> {
        let entry = self
            .endpoints
            .get_mut(endpoint)
            .ok_or(VirtualBusError::InvalidEndpoint(endpoint))?;
        entry.active = false;
        entry.inbox.clear();
        Ok(())
    }

    /// Set a one-shot fault for the next valid transmission.
    pub fn inject_once(&mut self, fault: FaultInjection) {
        self.fault = fault;
    }

    /// Transmit a frame to every matching peer endpoint.
    /// Returns the number of copies delivered across all peer endpoints.
    pub fn send(&mut self, sender: usize, frame: CanFrame) -> Result<usize, VirtualBusError> {
        let sender_endpoint = self
            .endpoints
            .get(sender)
            .ok_or(VirtualBusError::InvalidEndpoint(sender))?;
        if !sender_endpoint.active {
            return Err(VirtualBusError::ClosedEndpoint(sender));
        }
        frame.validate()?;

        let fault = self.fault;
        if fault == FaultInjection::DropNext {
            self.fault = FaultInjection::None;
            return Ok(0);
        }

        let copies = if fault == FaultInjection::DuplicateNext {
            2
        } else {
            1
        };
        for (index, endpoint) in self.endpoints.iter().enumerate() {
            if index != sender
                && endpoint.active
                && endpoint
                    .filter
                    .map_or(true, |filter| filter.matches(&frame))
                && endpoint.inbox.len().saturating_add(copies) > self.queue_capacity
            {
                return Err(VirtualBusError::QueueFull {
                    endpoint: index,
                    capacity: self.queue_capacity,
                });
            }
        }

        self.fault = FaultInjection::None;
        let mut delivered = 0;

        for _ in 0..copies {
            let timestamp_ticks = self.next_tick;
            self.next_tick = self.next_tick.saturating_add(1);
            let packet = BusFrame {
                timestamp_ticks,
                source_endpoint: sender,
                frame: frame.clone(),
            };

            for (index, endpoint) in self.endpoints.iter_mut().enumerate() {
                if index != sender
                    && endpoint.active
                    && endpoint
                        .filter
                        .map_or(true, |filter| filter.matches(&packet.frame))
                {
                    endpoint.inbox.push_back(packet.clone());
                    delivered += 1;
                }
            }
        }
        Ok(delivered)
    }

    /// Receive the next queued frame for an endpoint.
    pub fn receive(&mut self, endpoint: usize) -> Result<Option<BusFrame>, VirtualBusError> {
        let entry = self
            .endpoints
            .get_mut(endpoint)
            .ok_or(VirtualBusError::InvalidEndpoint(endpoint))?;
        if !entry.active {
            return Err(VirtualBusError::ClosedEndpoint(endpoint));
        }
        Ok(entry.inbox.pop_front())
    }

    pub fn pending(&self, endpoint: usize) -> Result<usize, VirtualBusError> {
        let entry = self
            .endpoints
            .get(endpoint)
            .ok_or(VirtualBusError::InvalidEndpoint(endpoint))?;
        if !entry.active {
            return Err(VirtualBusError::ClosedEndpoint(endpoint));
        }
        Ok(entry.inbox.len())
    }

    /// Number of currently active endpoints. Retired endpoint slots remain
    /// allocated so endpoint IDs held by other channels never change.
    pub fn endpoint_count(&self) -> usize {
        self.endpoints.iter().filter(|entry| entry.active).count()
    }
}

/// Shared virtual CAN network. Each connected channel owns one bus endpoint.
#[derive(Debug, Clone)]
pub struct VirtualCanNetwork {
    bus: Arc<Mutex<VirtualCanBus>>,
}

impl Default for VirtualCanNetwork {
    fn default() -> Self {
        Self::new()
    }
}

impl VirtualCanNetwork {
    pub fn new() -> Self {
        Self::with_queue_capacity(1024)
    }

    pub fn with_queue_capacity(queue_capacity: usize) -> Self {
        Self {
            bus: Arc::new(Mutex::new(VirtualCanBus::with_queue_capacity(
                queue_capacity,
            ))),
        }
    }

    pub fn connect(&self, filter: Option<CanFilter>) -> Result<VirtualCanChannel, TransportError> {
        let endpoint = self
            .bus
            .lock()
            .map_err(|_| TransportError::Adapter("virtual CAN bus lock poisoned".into()))?
            .register_endpoint(filter);
        Ok(VirtualCanChannel {
            bus: Arc::clone(&self.bus),
            endpoint,
            closed: false,
        })
    }
}

/// CanChannel implementation backed by the in-memory VirtualCanBus.
pub struct VirtualCanChannel {
    bus: Arc<Mutex<VirtualCanBus>>,
    endpoint: usize,
    closed: bool,
}

impl CanChannel for VirtualCanChannel {
    fn send(&mut self, frame: &CanFrame) -> Result<(), TransportError> {
        if self.closed {
            return Err(TransportError::NotConnected);
        }
        self.bus
            .lock()
            .map_err(|_| TransportError::Adapter("virtual CAN bus lock poisoned".into()))?
            .send(self.endpoint, frame.clone())
            .map_err(|error| TransportError::Adapter(error.to_string()))?;
        Ok(())
    }

    fn receive(&mut self, timeout: Duration) -> Result<Option<CanFrame>, TransportError> {
        if self.closed {
            return Err(TransportError::NotConnected);
        }
        let deadline = Instant::now().checked_add(timeout).ok_or_else(|| {
            TransportError::InvalidConfiguration("receive timeout is too large".into())
        })?;

        loop {
            let received = self
                .bus
                .lock()
                .map_err(|_| TransportError::Adapter("virtual CAN bus lock poisoned".into()))?
                .receive(self.endpoint)
                .map_err(|error| TransportError::Adapter(error.to_string()))?;
            if let Some(packet) = received {
                return Ok(Some(packet.frame));
            }

            let now = Instant::now();
            if now >= deadline {
                return Ok(None);
            }
            thread::sleep(Duration::from_millis(1).min(deadline.saturating_duration_since(now)));
        }
    }

    fn close(&mut self) -> Result<(), TransportError> {
        self.deactivate()
    }
}

impl VirtualCanChannel {
    fn deactivate(&mut self) -> Result<(), TransportError> {
        if self.closed {
            return Ok(());
        }
        let mut bus = self
            .bus
            .lock()
            .map_err(|_| TransportError::Adapter("virtual CAN bus lock poisoned".into()))?;
        bus.unregister_endpoint(self.endpoint)
            .map_err(|error| TransportError::Adapter(error.to_string()))?;
        self.closed = true;
        Ok(())
    }
}

impl Drop for VirtualCanChannel {
    fn drop(&mut self) {
        let _ = self.deactivate();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oae_can::CanFormat;

    fn frame(id: u32) -> CanFrame {
        CanFrame {
            id,
            format: CanFormat::Standard,
            is_fd: false,
            bitrate_switch: false,
            data: vec![0x02, 0x01, 0x0C],
        }
    }

    #[test]
    fn routes_frames_only_to_matching_peer_endpoints() {
        let mut bus = VirtualCanBus::new();
        let tester = bus.register_endpoint(None);
        let engine = bus.register_endpoint(Some(CanFilter::new(0x7E8, 0x7F8)));
        let body = bus.register_endpoint(Some(CanFilter::new(0x700, 0x7F8)));

        assert_eq!(bus.send(tester, frame(0x7E8)).unwrap(), 1);
        assert_eq!(bus.pending(engine).unwrap(), 1);
        assert_eq!(bus.pending(body).unwrap(), 0);
        let received = bus.receive(engine).unwrap().unwrap();
        assert_eq!(received.source_endpoint, tester);
        assert_eq!(received.timestamp_ticks, 0);
        assert_eq!(received.frame.id, 0x7E8);
    }

    #[test]
    fn sender_does_not_receive_its_own_frame() {
        let mut bus = VirtualCanBus::new();
        let endpoint = bus.register_endpoint(None);
        assert_eq!(bus.send(endpoint, frame(0x123)).unwrap(), 0);
        assert_eq!(bus.pending(endpoint).unwrap(), 0);
    }

    #[test]
    fn drop_and_duplicate_faults_are_one_shot_and_deterministic() {
        let mut bus = VirtualCanBus::new();
        let sender = bus.register_endpoint(None);
        let receiver = bus.register_endpoint(None);

        bus.inject_once(FaultInjection::DropNext);
        assert_eq!(bus.send(sender, frame(0x123)).unwrap(), 0);
        assert_eq!(bus.pending(receiver).unwrap(), 0);

        bus.inject_once(FaultInjection::DuplicateNext);
        assert_eq!(bus.send(sender, frame(0x123)).unwrap(), 2);
        let first = bus.receive(receiver).unwrap().unwrap();
        let second = bus.receive(receiver).unwrap().unwrap();
        assert_eq!(first.frame, second.frame);
        assert_eq!(first.timestamp_ticks, 0);
        assert_eq!(second.timestamp_ticks, 1);
    }

    #[test]
    fn rejects_invalid_frames_and_endpoint_ids() {
        let mut bus = VirtualCanBus::new();
        let endpoint = bus.register_endpoint(None);
        assert!(matches!(
            bus.send(endpoint, frame(0x800)),
            Err(VirtualBusError::InvalidFrame(_))
        ));
        assert_eq!(bus.receive(99), Err(VirtualBusError::InvalidEndpoint(99)));
    }

    #[test]
    fn bounded_queue_rejects_overflow_without_partial_delivery() {
        let mut bus = VirtualCanBus::with_queue_capacity(1);
        let sender = bus.register_endpoint(None);
        let first = bus.register_endpoint(None);
        let second = bus.register_endpoint(None);

        assert_eq!(bus.send(sender, frame(0x123)).unwrap(), 2);
        assert_eq!(
            bus.send(sender, frame(0x124)),
            Err(VirtualBusError::QueueFull {
                endpoint: first,
                capacity: 1,
            })
        );
        assert_eq!(bus.pending(first).unwrap(), 1);
        assert_eq!(bus.pending(second).unwrap(), 1);
        assert_eq!(bus.receive(first).unwrap().unwrap().frame.id, 0x123);
    }

    #[test]
    fn duplicate_fault_is_preserved_when_queue_capacity_rejects_send() {
        let mut bus = VirtualCanBus::with_queue_capacity(2);
        let sender = bus.register_endpoint(None);
        let receiver = bus.register_endpoint(None);
        bus.send(sender, frame(0x123)).unwrap();
        bus.inject_once(FaultInjection::DuplicateNext);
        assert!(matches!(
            bus.send(sender, frame(0x124)),
            Err(VirtualBusError::QueueFull { .. })
        ));
        bus.receive(receiver).unwrap();
        assert_eq!(bus.send(sender, frame(0x124)).unwrap(), 2);
        assert_eq!(bus.pending(receiver).unwrap(), 2);
    }

    #[test]
    fn virtual_channels_implement_can_channel_and_route_frames() {
        let network = VirtualCanNetwork::new();
        let mut sender = network.connect(None).unwrap();
        let mut receiver = network.connect(Some(CanFilter::new(0x7E8, 0x7F8))).unwrap();
        let outgoing = frame(0x7E8);

        sender.send(&outgoing).unwrap();
        assert_eq!(
            receiver.receive(Duration::from_millis(10)).unwrap(),
            Some(outgoing)
        );
    }

    #[test]
    fn virtual_channel_receive_obeys_timeout_and_close_state() {
        let network = VirtualCanNetwork::new();
        let mut channel = network.connect(None).unwrap();
        assert_eq!(channel.receive(Duration::from_millis(2)).unwrap(), None);
        channel.close().unwrap();
        assert!(matches!(
            channel.receive(Duration::from_millis(1)),
            Err(TransportError::NotConnected)
        ));
    }

    #[test]
    fn closing_or_dropping_a_channel_retires_its_endpoint() {
        let network = VirtualCanNetwork::with_queue_capacity(1);
        let mut sender = network.connect(None).unwrap();
        let mut explicitly_closed = network.connect(None).unwrap();
        explicitly_closed.close().unwrap();
        let dropped = network.connect(None).unwrap();
        drop(dropped);

        // Stale closed endpoints must not accumulate frames or block live peers.
        sender.send(&frame(0x123)).unwrap();
        sender.send(&frame(0x124)).unwrap();
        assert_eq!(network.bus.lock().unwrap().endpoint_count(), 1);
    }

    #[test]
    fn retired_endpoint_ids_are_stable_and_cannot_transmit() {
        let mut bus = VirtualCanBus::new();
        let first = bus.register_endpoint(None);
        let second = bus.register_endpoint(None);
        let third = bus.register_endpoint(None);

        bus.unregister_endpoint(second).unwrap();
        assert_eq!(bus.endpoint_count(), 2);
        assert_eq!(
            bus.send(second, frame(0x123)),
            Err(VirtualBusError::ClosedEndpoint(second))
        );
        assert_eq!(bus.send(first, frame(0x124)).unwrap(), 1);
        assert_eq!(bus.receive(third).unwrap().unwrap().frame.id, 0x124);
    }

    #[test]
    fn filters_can_distinguish_standard_and_extended_identifiers() {
        let standard_filter =
            CanFilter::with_format(0x7E8, 0x7FF, CanFormat::Standard);
        let standard = frame(0x7E8);
        let extended = CanFrame {
            format: CanFormat::Extended,
            ..standard.clone()
        };

        assert!(standard_filter.matches(&standard));
        assert!(!standard_filter.matches(&extended));
    }

    #[test]
    fn filters_use_identifier_masks() {
        let filter = CanFilter::new(0x7E8, 0x7F8);
        assert!(filter.matches(&frame(0x7E8)));
        assert!(filter.matches(&frame(0x7EF)));
        assert!(!filter.matches(&frame(0x7F0)));
    }
}
