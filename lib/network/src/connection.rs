use std::io;

use packets::framing::{FrameLen, frame_len};
use packets::packets::{
    Packet, PacketCaLogin, PacketCzAckStorePassword, PacketCzPing, PacketCzRequestTime,
    PacketZcNotifyTime,
};
use packets::{Direction, parse_server_packet};
use ragnarok_profiling::debug::{self, PacketTrace};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};

const ZC_AID_PACKET_ID: u16 = 0x0283;

#[derive(Debug)]
pub enum ConnectionError {
    Io(io::Error),
    Disconnected,
}

impl From<io::Error> for ConnectionError {
    fn from(err: io::Error) -> Self {
        ConnectionError::Io(err)
    }
}

/// Periodic keepalive/time packets excluded from packet tracing regardless of mode.
fn is_muted_packet(packet: &dyn Packet) -> bool {
    let any = packet.as_any();
    any.is::<PacketCzRequestTime>() || any.is::<PacketCzPing>() || any.is::<PacketZcNotifyTime>()
}

/// Packets whose payload carries a password: traced by name and length only.
fn carries_secret(packet: &dyn Packet) -> bool {
    let any = packet.as_any();
    any.is::<PacketCaLogin>() || any.is::<PacketCzAckStorePassword>()
}

pub struct Connection {
    reader: OwnedReadHalf,
    writer: OwnedWriteHalf,
    recv_buffer: Vec<u8>,
    expect_aid_preamble: bool,
}

impl Connection {
    pub async fn connect(addr: &str, expect_aid_preamble: bool) -> io::Result<Self> {
        let stream = TcpStream::connect(addr).await?;
        let (reader, writer) = stream.into_split();
        Ok(Self {
            reader,
            writer,
            recv_buffer: Vec::with_capacity(4096),
            expect_aid_preamble,
        })
    }

    pub async fn send_packet(&mut self, data: &[u8]) -> io::Result<()> {
        if debug::packet_trace() == PacketTrace::All {
            match packets::parse_client_packet(data) {
                Ok(packet) if is_muted_packet(packet.as_ref()) => {}
                Ok(packet) if carries_secret(packet.as_ref()) => {
                    tracing::info!("send packet: {} ({} bytes)", packet.name(), data.len());
                }
                Ok(packet) => {
                    let preview: Vec<String> =
                        data.iter().take(16).map(|b| format!("{b:02x}")).collect();
                    tracing::info!(
                        "send packet: {} ({} bytes) [{}]",
                        packet.name(),
                        data.len(),
                        preview.join(" ")
                    );
                }
                Err(_) => {
                    tracing::info!("send packet: <undecodable> ({} bytes)", data.len());
                }
            }
        }
        self.writer.write_all(data).await
    }

    fn estimate_packet_len(data: &[u8]) -> usize {
        if data.len() >= 4 {
            let len = u16::from_le_bytes([data[2], data[3]]) as usize;
            if len >= 4 && len <= data.len() {
                return len;
            }
        }
        4.min(data.len())
    }

    pub async fn recv_packets(&mut self) -> Result<Vec<Box<dyn Packet>>, ConnectionError> {
        let mut buf = [0u8; 4096];
        let n = self.reader.read(&mut buf).await?;
        if n == 0 {
            return Err(ConnectionError::Disconnected);
        }
        self.recv_buffer.extend_from_slice(&buf[..n]);

        let trace = debug::packet_trace();

        if trace == PacketTrace::All {
            tracing::info!(
                "TCP read: {n} bytes, buffer_total={}, first_16={:02x?}",
                self.recv_buffer.len(),
                &buf[..n.min(16)]
            );
        }

        if self.expect_aid_preamble {
            if self.recv_buffer.len() < 4 {
                return Ok(Vec::new());
            }
            if let Some(aid) = Self::take_bare_aid_preamble(&mut self.recv_buffer)
                && trace == PacketTrace::All
            {
                tracing::info!("consumed account_id preamble: {aid}");
            }
            self.expect_aid_preamble = false;
        }

        let packets = Self::drain_packets(&mut self.recv_buffer, trace);
        Ok(packets)
    }

    /// Drops the headerless account id a server may greet with. Zone servers
    /// greet with `ZC_AID` instead, which the parser handles.
    fn take_bare_aid_preamble(buffer: &mut Vec<u8>) -> Option<u32> {
        if u16::from_le_bytes([buffer[0], buffer[1]]) == ZC_AID_PACKET_ID {
            return None;
        }
        let aid = u32::from_le_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]);
        buffer.drain(..4);
        Some(aid)
    }

    fn drain_packets(buffer: &mut Vec<u8>, trace: PacketTrace) -> Vec<Box<dyn Packet>> {
        let mut packets = Vec::new();
        let mut offset = 0;

        while offset < buffer.len() {
            let remaining = &buffer[offset..];
            let expected = match frame_len(remaining, Direction::ServerToClient) {
                FrameLen::Known(len) => len,
                FrameLen::Incomplete => {
                    if trace == PacketTrace::All {
                        tracing::info!("partial header ({} bytes), awaiting more", remaining.len());
                    }
                    break;
                }
                FrameLen::Unusable => {
                    let skip = Self::estimate_packet_len(remaining);
                    tracing::info!(
                        "skipping unknown packet 0x{:02x}{:02x} ({skip} bytes), buffer_remaining={}",
                        remaining[0],
                        remaining.get(1).copied().unwrap_or(0),
                        remaining.len()
                    );
                    if trace == PacketTrace::All {
                        tracing::debug!("unknown packet dump: {:02x?}", &remaining[..skip]);
                    }
                    offset += skip;
                    continue;
                }
            };
            if expected > remaining.len() {
                if trace == PacketTrace::All {
                    tracing::info!(
                        "packet 0x{:02x}{:02x} needs {expected} bytes, have {} — awaiting more",
                        remaining[0],
                        remaining[1],
                        remaining.len()
                    );
                }
                break;
            }

            let parse_buf = &remaining[..expected];
            match parse_server_packet(parse_buf) {
                Ok(packet) => {
                    if trace == PacketTrace::All && !is_muted_packet(packet.as_ref()) {
                        tracing::info!(
                            "recv {} (0x{:02x}{:02x}, {expected} bytes, remaining={})",
                            packet.name(),
                            parse_buf[1],
                            parse_buf[0],
                            remaining.len()
                        );
                    }
                    packets.push(packet);
                }
                Err(err) => {
                    tracing::warn!(
                        "dropping undecodable packet 0x{:02x}{:02x} ({expected} bytes): {err:?}",
                        parse_buf[0],
                        parse_buf[1]
                    );
                }
            }
            offset += expected;
        }

        buffer.drain(..offset);
        packets
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use packets::packets::{
        PacketHcNotifyZoneSvr, PacketZcAcceptEnter, PacketZcAid, PacketZcCameraView,
        PacketZcMobStatus, PacketZcNotifyPlayerChat, PacketZcNotifyTime, PacketZcReqWearEquipAck,
    };
    use std::net::Ipv4Addr;

    fn greeting_stream(aid_bytes: &[u8]) -> Vec<u8> {
        let mut enter = PacketZcAcceptEnter::new();
        enter.set_x_size(5);
        enter.set_y_size(5);
        enter.fill_raw();
        let mut stream = aid_bytes.to_vec();
        stream.extend_from_slice(&enter.raw);
        stream
    }

    #[test]
    fn zone_greeting_frames_whatever_form_the_aid_takes() {
        let mut aid = PacketZcAid::new();
        aid.set_aid(2000000);
        aid.fill_raw();

        let mut buffer = greeting_stream(&aid.raw);
        assert!(Connection::take_bare_aid_preamble(&mut buffer).is_none());
        let framed = Connection::drain_packets(&mut buffer, PacketTrace::None);
        assert_eq!(framed.len(), 2);
        assert_eq!(
            framed[0]
                .as_any()
                .downcast_ref::<PacketZcAid>()
                .unwrap()
                .aid,
            2000000
        );
        assert!(framed[1].as_any().is::<PacketZcAcceptEnter>());
        assert!(buffer.is_empty());

        let mut buffer = greeting_stream(&2000000u32.to_le_bytes());
        assert_eq!(
            Connection::take_bare_aid_preamble(&mut buffer),
            Some(2000000)
        );
        let framed = Connection::drain_packets(&mut buffer, PacketTrace::None);
        assert_eq!(framed.len(), 1);
        assert!(framed[0].as_any().is::<PacketZcAcceptEnter>());
        assert!(buffer.is_empty());
    }

    #[test]
    fn server_packet_framer_handles_split_and_unknown() {
        let mut fixed = PacketZcNotifyTime::new();
        fixed.set_time(1234);
        fixed.fill_raw();

        let mut variable = PacketZcNotifyPlayerChat::new();
        variable.set_msg("hello\0".to_string());
        variable.fill_raw();

        for stream in [fixed.raw.clone(), variable.raw.clone()] {
            for split in 1..stream.len() {
                let mut buffer = stream[..split].to_vec();
                let framed = Connection::drain_packets(&mut buffer, PacketTrace::None);
                assert!(
                    framed.is_empty(),
                    "parsed a packet from {split} of {} bytes",
                    stream.len()
                );
                assert_eq!(buffer.len(), split, "dropped bytes of an incomplete packet");

                buffer.extend_from_slice(&stream[split..]);
                let framed = Connection::drain_packets(&mut buffer, PacketTrace::None);
                assert_eq!(framed.len(), 1, "split at {split} did not reassemble");
                assert_eq!(framed[0].raw(), &stream);
                assert!(buffer.is_empty());
            }
        }

        let unknown_then_time = [vec![0xa7, 0x00, 0x00, 0x00], fixed.raw.clone()].concat();
        let mut buffer = unknown_then_time;
        let framed = Connection::drain_packets(&mut buffer, PacketTrace::None);
        assert_eq!(framed.len(), 1);
        assert!(framed[0].as_any().is::<PacketZcNotifyTime>());
        assert!(buffer.is_empty());
    }

    #[test]
    fn truncated_camera_view_does_not_panic() {
        let mut view = PacketZcCameraView::new();
        view.set_outdoor_distance(34567);
        view.fill_raw();
        assert_eq!(view.raw.len(), 26);

        for split in 1..view.raw.len() {
            let mut buffer = view.raw[..split].to_vec();
            let framed = Connection::drain_packets(&mut buffer, PacketTrace::None);
            assert!(framed.is_empty(), "parsed a camera view from {split} bytes");
            assert_eq!(buffer.len(), split);
        }
        let mut buffer = view.raw.clone();
        let framed = Connection::drain_packets(&mut buffer, PacketTrace::None);
        assert_eq!(framed.len(), 1);
    }

    #[test]
    fn zc_mob_status_truncated_does_not_panic() {
        let mut status = PacketZcMobStatus::new();
        status.set_gid(110_000_005);
        status.fill_raw();
        assert_eq!(status.raw.len(), 16);

        for split in 1..status.raw.len() {
            let mut buffer = status.raw[..split].to_vec();
            let framed = Connection::drain_packets(&mut buffer, PacketTrace::None);
            assert!(framed.is_empty(), "parsed a mob status from {split} bytes");
            assert_eq!(buffer.len(), split);
        }
        let mut buffer = status.raw.clone();
        let framed = Connection::drain_packets(&mut buffer, PacketTrace::None);
        assert_eq!(framed.len(), 1);
    }

    #[test]
    fn frame_len_matches_what_parsing_consumes() {
        let mut ack = PacketZcReqWearEquipAck::new();
        ack.set_index(3);
        ack.fill_raw();

        let expected = match frame_len(&ack.raw, Direction::ServerToClient) {
            FrameLen::Known(len) => len,
            _ => panic!("no framing length"),
        };
        assert_eq!(expected, ack.raw.len());
        assert_eq!(expected, PacketZcReqWearEquipAck::BASE_LEN);
    }

    /// A packet ending in a nested struct is longer than the fields before it, and
    /// must be framed at its full length rather than parsed short.
    #[test]
    fn a_packet_ending_in_a_nested_struct_is_framed_whole() {
        let mut stream = vec![0x71, 0x00];
        stream.extend_from_slice(&150000u32.to_le_bytes());
        stream.extend_from_slice(b"new_1-1.gat\0\0\0\0\0");
        stream.extend_from_slice(&u32::from(Ipv4Addr::new(127, 0, 0, 1)).to_be_bytes());
        stream.extend_from_slice(&6121i16.to_le_bytes());

        let expected = match frame_len(&stream, Direction::ServerToClient) {
            FrameLen::Known(len) => len,
            _ => panic!("no framing length"),
        };
        assert_eq!(expected, stream.len());

        let mut short = stream[..stream.len() - 6].to_vec();
        assert!(Connection::drain_packets(&mut short, PacketTrace::None).is_empty());

        let mut buffer = stream.clone();
        let framed = Connection::drain_packets(&mut buffer, PacketTrace::None);
        assert_eq!(framed.len(), 1);
        let zonesvr = framed[0]
            .as_any()
            .downcast_ref::<PacketHcNotifyZoneSvr>()
            .unwrap();
        assert_eq!(zonesvr.gid, 150000);
        assert_eq!(zonesvr.addr.port, 6121);
        assert!(buffer.is_empty());
    }

    /// A packet split mid-stream must not stall the packets that precede it.
    #[test]
    fn a_trailing_partial_packet_does_not_hold_back_the_complete_ones() {
        let mut time = PacketZcNotifyTime::new();
        time.set_time(7);
        time.fill_raw();

        let mut buffer = time.raw.clone();
        buffer.extend_from_slice(&time.raw[..3]);

        let framed = Connection::drain_packets(&mut buffer, PacketTrace::None);
        assert_eq!(framed.len(), 1);
        assert_eq!(buffer, time.raw[..3]);
    }

    #[test]
    fn carries_secret_matches_password_packets_by_type() {
        use packets::packets::{PacketCaLogin, PacketCzAckStorePassword, PacketCzRequestMove};
        assert!(carries_secret(&PacketCaLogin::new()));
        assert!(carries_secret(&PacketCzAckStorePassword::new()));
        assert!(!carries_secret(&PacketCzRequestMove::new()));
    }

    #[test]
    fn is_muted_packet_matches_by_type() {
        use packets::packets::{PacketCzPing, PacketCzRequestTime, PacketZcNotifyChat};
        assert!(is_muted_packet(&PacketCzRequestTime::new()));
        assert!(is_muted_packet(&PacketCzPing::new()));
        assert!(is_muted_packet(&PacketZcNotifyTime::new()));
        assert!(!is_muted_packet(&PacketZcNotifyChat::new()));
    }
}
