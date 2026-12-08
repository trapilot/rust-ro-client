use std::io;
use std::panic;

use packets::packets::Packet;
use packets::packets_parser;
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
fn is_muted_packet(name: &str) -> bool {
    matches!(
        name,
        "PacketCzRequestTime" | "PacketBiPing" | "PacketZcNotifyTime"
    )
}

/// Packets whose payload carries a password: traced by name and length only.
fn carries_secret(name: &str) -> bool {
    matches!(name, "PacketCaLogin" | "PacketCzAckStorePassword")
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

    pub async fn send_packet(&mut self, data: &[u8], packetver: u32) -> io::Result<()> {
        if debug::packet_trace() == PacketTrace::All {
            let name =
                panic::catch_unwind(|| packets_parser::parse(data, packetver).name().to_string())
                    .unwrap_or_else(|_| "<parse panic>".to_string());
            if !is_muted_packet(&name) {
                if carries_secret(&name) {
                    tracing::info!("send packet: {} ({} bytes)", name, data.len());
                } else {
                    let preview: Vec<String> =
                        data.iter().take(16).map(|b| format!("{b:02x}")).collect();
                    tracing::info!(
                        "send packet: {} ({} bytes) [{}]",
                        name,
                        data.len(),
                        preview.join(" ")
                    );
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

    pub async fn recv_packets(
        &mut self,
        packetver: u32,
    ) -> Result<Vec<Box<dyn Packet>>, ConnectionError> {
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

        let packets = Self::drain_packets(&mut self.recv_buffer, packetver, trace);
        Ok(packets)
    }

    /// Drops the headerless account id a server may greet with. Zone servers from
    /// packetver 20070521 greet with `ZC_AID` instead, which the parser handles.
    fn take_bare_aid_preamble(buffer: &mut Vec<u8>) -> Option<u32> {
        if u16::from_le_bytes([buffer[0], buffer[1]]) == ZC_AID_PACKET_ID {
            return None;
        }
        let aid = u32::from_le_bytes([buffer[0], buffer[1], buffer[2], buffer[3]]);
        buffer.drain(..4);
        Some(aid)
    }

    /// Total wire length of the packet at the head of `data`.
    fn frame_len(data: &[u8], packetver: u32) -> FrameLen {
        if data.len() < 2 {
            return FrameLen::Incomplete;
        }
        let id = [data[0], data[1]];
        if packets_parser::is_variable_length(id, packetver) {
            if data.len() < 4 {
                return FrameLen::Incomplete;
            }
            let declared = u16::from_le_bytes([data[2], data[3]]) as usize;
            if declared < 4 {
                return FrameLen::Unusable;
            }
            return FrameLen::Known(declared);
        }
        match packets_parser::packet_len(id, packetver) {
            Some(len) if len >= 2 => FrameLen::Known(len),
            _ => FrameLen::Unusable,
        }
    }

    fn drain_packets(
        buffer: &mut Vec<u8>,
        packetver: u32,
        trace: PacketTrace,
    ) -> Vec<Box<dyn Packet>> {
        let mut packets = Vec::new();
        let mut offset = 0;

        while offset < buffer.len() {
            let remaining = &buffer[offset..];
            let expected = match Self::frame_len(remaining, packetver) {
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
            match panic::catch_unwind(|| packets_parser::parse(parse_buf, packetver)) {
                Ok(packet) => {
                    if packet.name() == "Unknown" {
                        tracing::info!(
                            "skipping unparsed packet 0x{:02x}{:02x} ({expected} bytes)",
                            parse_buf[0],
                            parse_buf[1]
                        );
                    } else {
                        if trace == PacketTrace::All && !is_muted_packet(packet.name()) {
                            tracing::info!(
                                "recv {} ({expected} bytes, remaining={})",
                                packet.name(),
                                remaining.len()
                            );
                        }
                        packets.push(packet);
                    }
                }
                Err(_) => {
                    tracing::warn!(
                        "packet parse panic at offset {offset}, packet 0x{:02x}{:02x}, len {expected}",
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

enum FrameLen {
    Known(usize),
    /// Too few bytes to read the length: wait for the next read.
    Incomplete,
    /// No length to work from — unknown id, or a declared length below the header.
    Unusable,
}

#[cfg(test)]
mod tests {
    use super::*;
    use packets::packets::{
        PacketHcDeleteCharCancel, PacketHcNotifyZoneSvr, PacketZcAcceptEnter, PacketZcAid,
        PacketZcNotifyPlayerChat, PacketZcNotifyTime, PacketZcReqWearEquipAckLegacy,
    };
    use std::net::Ipv4Addr;

    fn greeting_stream(packetver: u32, aid_bytes: &[u8]) -> Vec<u8> {
        let mut enter = PacketZcAcceptEnter::new(packetver);
        enter.set_x_size(5);
        enter.set_y_size(5);
        enter.fill_raw_with_packetver(Some(packetver));
        let mut stream = aid_bytes.to_vec();
        stream.extend_from_slice(&enter.raw);
        stream
    }

    #[test]
    fn zone_greeting_frames_whatever_form_the_aid_takes() {
        let packetver = 20111102;
        let mut aid = PacketZcAid::new(packetver);
        aid.set_aid(2000000);
        aid.fill_raw_with_packetver(Some(packetver));

        let mut buffer = greeting_stream(packetver, &aid.raw);
        assert!(Connection::take_bare_aid_preamble(&mut buffer).is_none());
        let framed = Connection::drain_packets(&mut buffer, packetver, PacketTrace::None);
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

        let mut buffer = greeting_stream(packetver, &2000000u32.to_le_bytes());
        assert_eq!(
            Connection::take_bare_aid_preamble(&mut buffer),
            Some(2000000)
        );
        let framed = Connection::drain_packets(&mut buffer, packetver, PacketTrace::None);
        assert_eq!(framed.len(), 1);
        assert!(framed[0].as_any().is::<PacketZcAcceptEnter>());
        assert!(buffer.is_empty());
    }

    /// A packet arriving in two TCP reads must be held until complete, then
    /// parsed once — whether its length comes from a lookup or from its header.
    #[test]
    fn split_packets_are_held_until_complete() {
        let packetver = 20111102;

        let mut fixed = PacketZcNotifyTime::new(packetver);
        fixed.set_time(1234);
        fixed.fill_raw_with_packetver(Some(packetver));

        let mut variable = PacketZcNotifyPlayerChat::new(packetver);
        variable.set_msg("hello\0".to_string());
        variable.set_packet_length((PacketZcNotifyPlayerChat::base_len(packetver) + 6) as i16);
        variable.fill_raw_with_packetver(Some(packetver));

        for stream in [fixed.raw.clone(), variable.raw.clone()] {
            for split in 1..stream.len() {
                let mut buffer = stream[..split].to_vec();
                let framed = Connection::drain_packets(&mut buffer, packetver, PacketTrace::None);
                assert!(
                    framed.is_empty(),
                    "parsed a packet from {split} of {} bytes",
                    stream.len()
                );
                assert_eq!(buffer.len(), split, "dropped bytes of an incomplete packet");

                buffer.extend_from_slice(&stream[split..]);
                let framed = Connection::drain_packets(&mut buffer, packetver, PacketTrace::None);
                assert_eq!(framed.len(), 1, "split at {split} did not reassemble");
                assert_eq!(framed[0].raw(), &stream);
                assert!(buffer.is_empty());
            }
        }
    }

    /// The length framing advances by must equal the length parsing consumes,
    /// including for packets whose layout is packetver-gated.
    #[test]
    fn frame_len_matches_what_parsing_consumes() {
        for packetver in [20101122, 20101123, 20120307] {
            let mut ack = PacketZcReqWearEquipAckLegacy::new(packetver);
            ack.set_index(3);
            ack.fill_raw_with_packetver(Some(packetver));

            let expected = match Connection::frame_len(&ack.raw, packetver) {
                FrameLen::Known(len) => len,
                _ => panic!("no framing length at {packetver}"),
            };
            assert_eq!(expected, ack.raw.len());
            assert_eq!(expected, PacketZcReqWearEquipAckLegacy::base_len(packetver));
        }
    }

    #[test]
    fn mentorship_truncated_payload_does_not_panic() {
        use ragnarok_game::event::GameEvent;
        let mut invite = vec![0x08, 0x7a, 1, 0xf0, 0x49, 2, 0];
        invite.extend_from_slice(&[b'A'; 24]);
        let mut result = vec![0x09, 0x7a, 0];
        result.extend_from_slice(&[b'A'; 24]);
        let mut list = vec![0x0a, 0x7a, 68, 0];
        list.extend_from_slice(&[0; 64]);
        for packetver in [20111102, 20120307] {
            for wire in [&invite, &result, &list] {
                for length in 0..wire.len() {
                    let mut truncated = wire[..length].to_vec();
                    let framed =
                        Connection::drain_packets(&mut truncated, packetver, PacketTrace::None);
                    assert!(
                        framed.is_empty(),
                        "{packetver}: decoded from {length} bytes"
                    );
                    assert_eq!(truncated, wire[..length]);
                }
                let mut whole = wire.clone();
                let framed = Connection::drain_packets(&mut whole, packetver, PacketTrace::None);
                assert_eq!(framed.len(), 1, "{packetver}");
                let events = crate::handler::dispatch_packet(framed[0].as_ref(), packetver);
                assert_eq!(events.len(), 1, "{packetver}: {:02x?}", &wire[..2]);
            }
            for declared in 0..68u8 {
                let mut wire = list.clone();
                wire.truncate(usize::from(declared).max(4));
                wire[2] = declared;
                wire.extend_from_slice(&result);
                let framed = Connection::drain_packets(&mut wire, packetver, PacketTrace::None);
                let members: Vec<usize> = framed
                    .iter()
                    .flat_map(|p| crate::handler::dispatch_packet(p.as_ref(), packetver))
                    .filter_map(|event| match event {
                        GameEvent::MentorshipListReceived { members } => Some(members.len()),
                        _ => None,
                    })
                    .collect();
                assert!(
                    members
                        .iter()
                        .all(|count| *count <= usize::from(declared.saturating_sub(4)) / 32),
                    "{packetver}: declared {declared} gave {members:?}"
                );
            }
        }
    }

    #[test]
    fn posture_truncated_payload_does_not_panic() {
        for packetver in [20111102, 20120307] {
            let wire = vec![0x05, 0x7a, 0xf0, 0x49, 2, 0, 1];
            for length in 0..wire.len() {
                let mut truncated = wire[..length].to_vec();
                let framed =
                    Connection::drain_packets(&mut truncated, packetver, PacketTrace::None);
                assert!(
                    framed.is_empty(),
                    "{packetver}: decoded from {length} bytes"
                );
                assert_eq!(
                    truncated,
                    wire[..length],
                    "{packetver}: lost bytes at {length}"
                );
            }
            let mut whole = wire.clone();
            let framed = Connection::drain_packets(&mut whole, packetver, PacketTrace::None);
            assert_eq!(framed.len(), 1, "{packetver}");
            assert!(whole.is_empty(), "{packetver}");
        }
    }

    #[test]
    fn jx_move_mode_truncated_payload_does_not_panic() {
        for packetver in [20111102, 20120307] {
            let stamina = vec![0x02, 0x7a, 40, 0, 100, 0];
            let move_mode = vec![0x03, 0x7a, 0xf0, 0x49, 2, 0, 1, 1, 0, 30, 0];
            for mut wire in [stamina, move_mode] {
                for length in 0..wire.len() {
                    let mut truncated = wire[..length].to_vec();
                    let framed =
                        Connection::drain_packets(&mut truncated, packetver, PacketTrace::None);
                    assert!(
                        framed.is_empty(),
                        "{packetver}: decoded from {length} bytes"
                    );
                    assert_eq!(
                        truncated,
                        wire[..length],
                        "{packetver}: lost bytes at {length}"
                    );
                }
                let framed = Connection::drain_packets(&mut wire, packetver, PacketTrace::None);
                assert_eq!(framed.len(), 1, "{packetver}");
                assert!(wire.is_empty());
                let events = crate::handler::dispatch_packet(framed[0].as_ref(), packetver);
                assert_eq!(events.len(), 1, "{packetver}");
            }
        }
    }

    #[test]
    fn msg_state_change_truncated_no_panic() {
        for packetver in [20111102, 20120307] {
            let mut wire = vec![0x3f, 0x04, 13, 0];
            wire.extend_from_slice(&150000u32.to_le_bytes());
            wire.push(1);
            wire.extend_from_slice(&3000u32.to_le_bytes());
            for val in [-30i32, -10, 0] {
                wire.extend_from_slice(&val.to_le_bytes());
            }
            for length in 0..wire.len() {
                let mut truncated = wire[..length].to_vec();
                let framed =
                    Connection::drain_packets(&mut truncated, packetver, PacketTrace::None);
                assert!(
                    framed.is_empty(),
                    "{packetver}: decoded from {length} bytes"
                );
                assert_eq!(
                    truncated,
                    wire[..length],
                    "{packetver}: lost bytes at {length}"
                );
            }
            let framed = Connection::drain_packets(&mut wire, packetver, PacketTrace::None);
            assert_eq!(framed.len(), 1, "{packetver}");
            assert!(wire.is_empty());
        }
    }

    #[test]
    fn hc_delete_char_cancel_truncated_does_not_panic() {
        let packetver = 20120307;
        let mut wire = vec![0x2c, 0x08];
        wire.extend_from_slice(&150000u32.to_le_bytes());
        wire.extend_from_slice(&1i32.to_le_bytes());

        let mut truncated = wire[..4].to_vec();
        assert!(Connection::drain_packets(&mut truncated, packetver, PacketTrace::None).is_empty());
        assert_eq!(
            truncated.len(),
            4,
            "partial bytes are kept for the next read"
        );

        truncated.extend_from_slice(&wire[4..]);
        let framed = Connection::drain_packets(&mut truncated, packetver, PacketTrace::None);
        assert_eq!(framed.len(), 1);
        assert!(
            framed[0]
                .as_any()
                .downcast_ref::<PacketHcDeleteCharCancel>()
                .is_some()
        );
    }

    /// A packet ending in a nested struct is longer than the fields before it, and
    /// must be framed at its full length rather than parsed short.
    #[test]
    fn a_packet_ending_in_a_nested_struct_is_framed_whole() {
        let packetver = 20111102;
        let mut stream = vec![0x71, 0x00];
        stream.extend_from_slice(&150000u32.to_le_bytes());
        stream.extend_from_slice(b"new_1-1.gat\0\0\0\0\0");
        stream.extend_from_slice(&u32::from(Ipv4Addr::new(127, 0, 0, 1)).to_be_bytes());
        stream.extend_from_slice(&6121i16.to_le_bytes());

        let expected = match Connection::frame_len(&stream, packetver) {
            FrameLen::Known(len) => len,
            _ => panic!("no framing length"),
        };
        assert_eq!(expected, stream.len());

        let mut short = stream[..stream.len() - 6].to_vec();
        assert!(Connection::drain_packets(&mut short, packetver, PacketTrace::None).is_empty());

        let mut buffer = stream.clone();
        let framed = Connection::drain_packets(&mut buffer, packetver, PacketTrace::None);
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
        let packetver = 20111102;
        let mut time = PacketZcNotifyTime::new(packetver);
        time.set_time(7);
        time.fill_raw_with_packetver(Some(packetver));

        let mut buffer = time.raw.clone();
        buffer.extend_from_slice(&time.raw[..3]);

        let framed = Connection::drain_packets(&mut buffer, packetver, PacketTrace::None);
        assert_eq!(framed.len(), 1);
        assert_eq!(buffer, time.raw[..3]);
    }
}
