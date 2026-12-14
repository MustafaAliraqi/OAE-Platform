#![forbid(unsafe_code)]

//! Classical CAN ISO-TP channel adapter and UDS integration.
//! This joins a CanChannel implementation to ISO-TP and the UDS transaction
//! manager. It does not provide a physical VCI driver.

use std::thread;
use std::time::{Duration, Instant};

use oae_can::{CanFormat, CanFrame, CanFrameError};
use oae_isotp::{
    decode_frame, encode_flow_control, segment_classic, st_min_duration, IsoTpError, IsoTpFrame,
    IsoTpReassembler, ReassemblyError,
};
use oae_transport::CanChannel;
use oae_uds::UdsChannel;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum IsoTpCanError {
    #[error(transparent)]
    CanFrame(#[from] CanFrameError),
    #[error(transparent)]
    IsoTp(#[from] IsoTpError),
    #[error(transparent)]
    Reassembly(#[from] ReassemblyError),
    #[error("CAN channel operation failed: {0}")]
    Channel(String),
    #[error("ISO-TP flow-control wait timed out (N_Bs)")]
    FlowControlTimeout,
    #[error("ISO-TP consecutive-frame wait timed out (N_Cr)")]
    ConsecutiveFrameTimeout,
    #[error("receiver sent Flow Control OVERFLOW")]
    ReceiverOverflow,
    #[error("maximum Flow Control WAIT count exceeded")]
    WaitFrameLimitExceeded,
    #[error("unexpected ISO-TP frame while waiting for Flow Control")]
    ExpectedFlowControl,
    #[error("unexpected ISO-TP frame while receiving a response")]
    UnexpectedResponseFrame,
    #[error("received CAN FD frame on a Classical CAN ISO-TP channel")]
    CanFdUnsupported,
    #[error("CAN frame format does not match the configured channel format")]
    CanFormatMismatch,
    #[error("configured timeout is outside the supported clock range")]
    InvalidTimeout,
    #[error("N_Bs and N_Cr must be non-zero")]
    ZeroTimeout,
}

pub struct IsoTpCanChannel<C> {
    channel: C,
    tx_id: u32,
    rx_id: u32,
    format: CanFormat,
    n_bs: Duration,
    n_cr: Duration,
    max_wait_frames: u8,
}

impl<C: CanChannel> IsoTpCanChannel<C> {
    pub fn new(
        channel: C,
        tx_id: u32,
        rx_id: u32,
        format: CanFormat,
        n_bs: Duration,
        n_cr: Duration,
        max_wait_frames: u8,
    ) -> Result<Self, IsoTpCanError> {
        if n_bs.is_zero() || n_cr.is_zero() {
            return Err(IsoTpCanError::ZeroTimeout);
        }
        CanFrame {
            id: tx_id,
            format,
            is_fd: false,
            bitrate_switch: false,
            data: Vec::new(),
        }
        .validate()?;
        CanFrame {
            id: rx_id,
            format,
            is_fd: false,
            bitrate_switch: false,
            data: Vec::new(),
        }
        .validate()?;

        Ok(Self {
            channel,
            tx_id,
            rx_id,
            format,
            n_bs,
            n_cr,
            max_wait_frames,
        })
    }

    pub fn channel(&self) -> &C {
        &self.channel
    }

    pub fn channel_mut(&mut self) -> &mut C {
        &mut self.channel
    }

    pub fn into_inner(self) -> C {
        self.channel
    }

    fn send_can_payload(&mut self, data: &[u8]) -> Result<(), IsoTpCanError> {
        let frame = CanFrame {
            id: self.tx_id,
            format: self.format,
            is_fd: false,
            bitrate_switch: false,
            data: data.to_vec(),
        };
        frame.validate()?;
        self.channel
            .send(&frame)
            .map_err(|error| IsoTpCanError::Channel(error.to_string()))
    }

    fn receive_matching_until(
        &mut self,
        deadline: Instant,
    ) -> Result<Option<CanFrame>, IsoTpCanError> {
        loop {
            let now = Instant::now();
            if now >= deadline {
                return Ok(None);
            }
            let timeout = deadline.saturating_duration_since(now);
            let Some(frame) = self
                .channel
                .receive(timeout)
                .map_err(|error| IsoTpCanError::Channel(error.to_string()))?
            else {
                return Ok(None);
            };

            // A driver may return after its requested timeout. Do not accept a
            // frame that arrived after the ISO-TP deadline.
            if Instant::now() >= deadline {
                return Ok(None);
            }

            if frame.id != self.rx_id {
                continue;
            }
            frame.validate()?;
            if frame.format != self.format {
                return Err(IsoTpCanError::CanFormatMismatch);
            }
            if frame.is_fd {
                return Err(IsoTpCanError::CanFdUnsupported);
            }
            return Ok(Some(frame));
        }
    }

    fn wait_for_flow_control(&mut self) -> Result<(u8, Duration), IsoTpCanError> {
        let mut deadline = Instant::now()
            .checked_add(self.n_bs)
            .ok_or(IsoTpCanError::InvalidTimeout)?;
        let mut wait_count = 0u16;

        loop {
            let Some(frame) = self.receive_matching_until(deadline)? else {
                return Err(IsoTpCanError::FlowControlTimeout);
            };
            let decoded = decode_frame(&frame.data)?;
            let IsoTpFrame::FlowControl {
                status,
                block_size,
                st_min,
            } = decoded
            else {
                return Err(IsoTpCanError::ExpectedFlowControl);
            };

            match status {
                0 => return Ok((block_size, st_min_duration(st_min)?)),
                1 => {
                    wait_count += 1;
                    if wait_count > u16::from(self.max_wait_frames) {
                        return Err(IsoTpCanError::WaitFrameLimitExceeded);
                    }
                    deadline = Instant::now()
                        .checked_add(self.n_bs)
                        .ok_or(IsoTpCanError::InvalidTimeout)?;
                }
                2 => return Err(IsoTpCanError::ReceiverOverflow),
                _ => return Err(IsoTpCanError::ExpectedFlowControl),
            }
        }
    }

    pub fn send_payload(&mut self, payload: &[u8]) -> Result<(), IsoTpCanError> {
        let frames = segment_classic(payload)?;
        if frames.len() == 1 {
            return self.send_can_payload(&frames[0]);
        }

        self.send_can_payload(&frames[0])?;
        let mut next_frame = 1usize;
        let mut last_consecutive_sent: Option<Instant> = None;

        while next_frame < frames.len() {
            let (block_size, st_min) = self.wait_for_flow_control()?;
            let mut sent_in_block = 0u16;

            while next_frame < frames.len()
                && (block_size == 0 || sent_in_block < u16::from(block_size))
            {
                if let Some(last_sent) = last_consecutive_sent {
                    let earliest = last_sent
                        .checked_add(st_min)
                        .ok_or(IsoTpCanError::InvalidTimeout)?;
                    let now = Instant::now();
                    if now < earliest {
                        thread::sleep(earliest.duration_since(now));
                    }
                }

                self.send_can_payload(&frames[next_frame])?;
                last_consecutive_sent = Some(Instant::now());
                next_frame += 1;
                sent_in_block = sent_in_block.saturating_add(1);
            }
        }
        Ok(())
    }

    pub fn receive_payload(&mut self, timeout: Duration) -> Result<Option<Vec<u8>>, IsoTpCanError> {
        let deadline = Instant::now()
            .checked_add(timeout)
            .ok_or(IsoTpCanError::InvalidTimeout)?;
        let Some(first_frame) = self.receive_matching_until(deadline)? else {
            return Ok(None);
        };

        match decode_frame(&first_frame.data)? {
            IsoTpFrame::Single { payload } => Ok(Some(payload)),
            first @ IsoTpFrame::First { .. } => {
                let mut reassembler = IsoTpReassembler::new();
                reassembler.push(first)?;
                let flow_control = encode_flow_control(0, 0, 0)?;
                self.send_can_payload(&flow_control)?;

                loop {
                    let deadline = Instant::now()
                        .checked_add(self.n_cr)
                        .ok_or(IsoTpCanError::InvalidTimeout)?;
                    let Some(frame) = self.receive_matching_until(deadline)? else {
                        return Err(IsoTpCanError::ConsecutiveFrameTimeout);
                    };
                    let decoded = decode_frame(&frame.data)?;
                    match decoded {
                        consecutive @ IsoTpFrame::Consecutive { .. } => {
                            if let Some(payload) = reassembler.push(consecutive)? {
                                return Ok(Some(payload));
                            }
                        }
                        _ => return Err(IsoTpCanError::UnexpectedResponseFrame),
                    }
                }
            }
            IsoTpFrame::Consecutive { .. } | IsoTpFrame::FlowControl { .. } => {
                Err(IsoTpCanError::UnexpectedResponseFrame)
            }
        }
    }
}

impl<C: CanChannel> UdsChannel for IsoTpCanChannel<C> {
    fn send(&mut self, payload: &[u8]) -> Result<(), String> {
        self.send_payload(payload)
            .map_err(|error| error.to_string())
    }

    fn receive(&mut self, timeout: Duration) -> Result<Option<Vec<u8>>, String> {
        self.receive_payload(timeout)
            .map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oae_simulator::VirtualEcuNode;
    use oae_transport::TransportError;
    use oae_uds::{UdsClient, UdsRequest, UdsResponse, UdsTiming};
    use oae_virtual_can::VirtualCanNetwork;
    use std::collections::VecDeque;

    const TX_ID: u32 = 0x7E0;
    const RX_ID: u32 = 0x7E8;

    #[derive(Default)]
    struct MockCan {
        incoming: VecDeque<CanFrame>,
        sent: Vec<CanFrame>,
        receive_delay: Duration,
    }

    impl CanChannel for MockCan {
        fn send(&mut self, frame: &CanFrame) -> Result<(), TransportError> {
            self.sent.push(frame.clone());
            Ok(())
        }

        fn receive(&mut self, _timeout: Duration) -> Result<Option<CanFrame>, TransportError> {
            if !self.receive_delay.is_zero() {
                thread::sleep(self.receive_delay);
            }
            Ok(self.incoming.pop_front())
        }

        fn close(&mut self) -> Result<(), TransportError> {
            Ok(())
        }
    }

    fn can_frame(id: u32, data: &[u8]) -> CanFrame {
        CanFrame {
            id,
            format: CanFormat::Standard,
            is_fd: false,
            bitrate_switch: false,
            data: data.to_vec(),
        }
    }

    fn channel(mock: MockCan) -> IsoTpCanChannel<MockCan> {
        IsoTpCanChannel::new(
            mock,
            TX_ID,
            RX_ID,
            CanFormat::Standard,
            Duration::from_millis(100),
            Duration::from_millis(100),
            2,
        )
        .unwrap()
    }

    #[test]
    fn sends_single_frame_uds_payload() {
        let mut channel = channel(MockCan::default());
        channel.send_payload(&[0x22, 0xF1, 0x90]).unwrap();
        assert_eq!(
            channel.channel().sent,
            vec![can_frame(TX_ID, &[0x03, 0x22, 0xF1, 0x90])]
        );
    }

    #[test]
    fn wait_frame_limit_does_not_wrap_at_u8_maximum() {
        let mut mock = MockCan::default();
        mock.incoming.extend(
            (0..256).map(|_| can_frame(RX_ID, &[0x31, 0x00, 0x00])),
        );
        let mut channel = IsoTpCanChannel::new(
            mock,
            TX_ID,
            RX_ID,
            CanFormat::Standard,
            Duration::from_millis(100),
            Duration::from_millis(100),
            u8::MAX,
        )
        .unwrap();

        assert!(matches!(
            channel.send_payload(&[0x55; 20]),
            Err(IsoTpCanError::WaitFrameLimitExceeded)
        ));
    }

    #[test]
    fn sends_multiframe_payload_only_after_flow_control() {
        let mut mock = MockCan::default();
        mock.incoming
            .push_back(can_frame(RX_ID, &[0x30, 0x00, 0x00]));
        let mut channel = channel(mock);
        let payload: Vec<u8> = (0..20).collect();
        channel.send_payload(&payload).unwrap();

        let sent = &channel.channel().sent;
        assert_eq!(sent.len(), 3);
        assert_eq!(&sent[0].data[..2], &[0x10, 0x14]);
        assert_eq!(sent[1].data[0], 0x21);
        assert_eq!(sent[2].data[0], 0x22);
    }

    #[test]
    fn respects_flow_control_block_size() {
        let mut mock = MockCan::default();
        mock.incoming
            .push_back(can_frame(RX_ID, &[0x30, 0x01, 0x00]));
        mock.incoming
            .push_back(can_frame(RX_ID, &[0x30, 0x00, 0x00]));
        let mut channel = channel(mock);
        channel.send_payload(&(0..30).collect::<Vec<u8>>()).unwrap();
        assert_eq!(channel.channel().sent.len(), 5);
        assert_eq!(channel.channel().sent[1].data[0], 0x21);
        assert_eq!(channel.channel().sent[2].data[0], 0x22);
        assert_eq!(channel.channel().sent[3].data[0], 0x23);
        assert_eq!(channel.channel().sent[4].data[0], 0x24);
    }

    #[test]
    fn aborts_transmission_on_flow_control_overflow() {
        let mut mock = MockCan::default();
        mock.incoming
            .push_back(can_frame(RX_ID, &[0x32, 0x00, 0x00]));
        let mut channel = channel(mock);
        assert!(matches!(
            channel.send_payload(&(0..20).collect::<Vec<u8>>()),
            Err(IsoTpCanError::ReceiverOverflow)
        ));
        assert_eq!(channel.channel().sent.len(), 1);
    }

    #[test]
    fn rejects_a_frame_returned_after_the_receive_deadline() {
        let mut mock = MockCan::default();
        mock.incoming
            .push_back(can_frame(RX_ID, &[0x03, 0x62, 0xF1, 0x90]));
        mock.receive_delay = Duration::from_millis(10);
        let mut channel = channel(mock);

        assert_eq!(
            channel.receive_payload(Duration::from_millis(1)).unwrap(),
            None
        );
    }

    #[test]
    fn receives_single_frame_and_ignores_other_can_ids() {
        let mut mock = MockCan::default();
        mock.incoming.push_back(can_frame(0x123, &[0x01, 0xAA]));
        mock.incoming
            .push_back(can_frame(RX_ID, &[0x03, 0x62, 0xF1, 0x90]));
        let mut channel = channel(mock);
        assert_eq!(
            channel.receive_payload(Duration::from_secs(1)).unwrap(),
            Some(vec![0x62, 0xF1, 0x90])
        );
    }

    #[test]
    fn receives_multiframe_response_and_sends_flow_control() {
        let mut mock = MockCan::default();
        mock.incoming.push_back(can_frame(
            RX_ID,
            &[0x10, 0x08, 0x62, 0xF1, 0x90, 0x12, 0x34, 0x56],
        ));
        mock.incoming
            .push_back(can_frame(RX_ID, &[0x21, 0x78, 0x9A]));
        let mut channel = channel(mock);
        assert_eq!(
            channel.receive_payload(Duration::from_secs(1)).unwrap(),
            Some(vec![0x62, 0xF1, 0x90, 0x12, 0x34, 0x56, 0x78, 0x9A])
        );
        assert_eq!(
            channel.channel().sent,
            vec![can_frame(TX_ID, &[0x30, 0x00, 0x00])]
        );
    }

    #[test]
    fn end_to_end_uds_transaction_over_virtual_can_and_multiframe_isotp() {
        let network = VirtualCanNetwork::new();
        let tester_can = network.connect(None).unwrap();
        let ecu_can = network.connect(None).unwrap();

        let ecu_channel = IsoTpCanChannel::new(
            ecu_can,
            RX_ID,
            TX_ID,
            CanFormat::Standard,
            Duration::from_secs(1),
            Duration::from_secs(1),
            2,
        )
        .unwrap();
        let ecu = std::thread::spawn(move || {
            let mut node = VirtualEcuNode::new(ecu_channel);
            assert!(node.serve_once(Duration::from_secs(2)).unwrap());
        });

        let tester_channel = IsoTpCanChannel::new(
            tester_can,
            TX_ID,
            RX_ID,
            CanFormat::Standard,
            Duration::from_secs(1),
            Duration::from_secs(1),
            2,
        )
        .unwrap();
        let mut uds = UdsClient::new(
            tester_channel,
            UdsTiming::new(Duration::from_secs(2), Duration::from_secs(3), 2),
        );

        let response = uds
            .execute(&UdsRequest::ReadDataByIdentifier { did: 0xF190 })
            .unwrap();
        ecu.join().unwrap();

        assert_eq!(
            response,
            Some(UdsResponse::Positive {
                service: 0x62,
                payload: [vec![0xF1, 0x90], b"00000000000000000".to_vec()].concat(),
            })
        );
    }

    #[test]
    fn joins_can_isotp_and_uds_transaction_layers() {
        let mut mock = MockCan::default();
        mock.incoming.push_back(can_frame(
            RX_ID,
            &[0x06, 0x62, 0xF1, 0x90, b'V', b'I', b'N'],
        ));
        let iso_tp = channel(mock);
        let mut uds = UdsClient::new(
            iso_tp,
            UdsTiming::new(Duration::from_secs(1), Duration::from_secs(2), 2),
        );
        assert_eq!(
            uds.execute(&UdsRequest::ReadDataByIdentifier { did: 0xF190 })
                .unwrap(),
            Some(UdsResponse::Positive {
                service: 0x62,
                payload: vec![0xF1, 0x90, b'V', b'I', b'N'],
            })
        );
        assert_eq!(
            uds.channel().channel().sent,
            vec![can_frame(TX_ID, &[0x03, 0x22, 0xF1, 0x90])]
        );
    }
}
