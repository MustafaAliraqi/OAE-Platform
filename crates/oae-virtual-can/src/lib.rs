#![forbid(unsafe_code)]

//! Deterministic in-memory CAN bus for protocol integration tests.
//!
//! This is a software test double, not a physical CAN interface. Time is
//! represented by monotonically increasing logical ticks; no wall clock,
//! thread scheduling, or operating-system timing is involved.

use std::collections::VecDeque;

use oae_can::{CanFrame, CanFrameError};
use thiserror::Error;

/// A CAN identifier filter. A frame matches when (frame.id & mask) == (id & mask).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanFilter {
    pub id: u32,
    pub mask: u32,
}

impl CanFilter {
    pub const fn new(id: u32, mask: u32) -> Self {
        Self { id, mask }
    }

    pub fn matches(&self, frame: &CanFrame) -> bool {
        frame.id & self.mask == self.id & self.mask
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
    #[error(transparent)]
    InvalidFrame(#[from] CanFrameError),
    #[error("endpoint {endpoint} receive queue is full (capacity {capacity})")]
    QueueFull { endpoint: usize, capacity: usize },
}

#[derive(Debug, Default)]
struct Endpoint {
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
            filter,
            inbox: VecDeque::new(),
        });
        id
    }

    /// Set a one-shot fault for the next valid transmission.
    pub fn inject_once(&mut self, fault: FaultInjection) {
        self.fault = fault;
    }

    /// Transmit a frame to every matching peer endpoint.
    /// Returns the number of copies delivered across all peer endpoints.
    pub fn send(&mut self, sender: usize, frame: CanFrame) -> Result<usize, VirtualBusError> {
        if sender >= self.endpoints.len() {
            return Err(VirtualBusError::InvalidEndpoint(sender));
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
        self.endpoints
            .get_mut(endpoint)
            .map(|entry| entry.inbox.pop_front())
            .ok_or(VirtualBusError::InvalidEndpoint(endpoint))
    }

    pub fn pending(&self, endpoint: usize) -> Result<usize, VirtualBusError> {
        self.endpoints
            .get(endpoint)
            .map(|entry| entry.inbox.len())
            .ok_or(VirtualBusError::InvalidEndpoint(endpoint))
    }

    pub fn endpoint_count(&self) -> usize {
        self.endpoints.len()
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
        let mut bus = VirtualCanBus::with_queue_capacity(1);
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
    fn filters_use_identifier_masks() {
        let filter = CanFilter::new(0x7E8, 0x7F8);
        assert!(filter.matches(&frame(0x7E8)));
        assert!(filter.matches(&frame(0x7EF)));
        assert!(!filter.matches(&frame(0x7F0)));
    }
}
