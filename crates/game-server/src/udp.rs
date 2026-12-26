use std::collections::{BTreeMap, HashSet, VecDeque};
use std::time::{Duration, Instant};

use game_core::protocol::{ClientMessage, ServerMessage};
use serde::{Deserialize, Serialize};

/// Maximum UDP datagram buffer size in bytes (covers 6-player FFA snapshots and MatchStarted).
pub const MAX_UDP_PACKET_SIZE: usize = 16384;
/// Interval between client/server UDP keep-alive Ping packets.
pub const UDP_HEARTBEAT_INTERVAL_MS: u64 = 1000;
/// Peer inactivity duration before the server treats a UDP peer as disconnected.
pub const UDP_TIMEOUT_SECS: u64 = 10;
/// Retransmission interval for unacknowledged `UdpPacket::Reliable` packets.
pub const UDP_RETRANSMIT_MS: u64 = 120;
/// Maximum age before abandoning an unacknowledged reliable packet.
pub const UDP_MAX_RETRANSMIT_AGE_SECS: u64 = 8;

const DEDUP_WINDOW_SIZE: usize = 512;

/// Lightweight JSON-encoded UDP envelope shared between `game-server` and `game-client`.
///
/// - `Reliable`: ordered/retransmitted until `Ack { seq }` (lobby, join/create, match start,
///   combat events, round over, rematch, leave, error).
/// - `Unreliable`: fire-and-forget for 60Hz `Input` and `Snapshot` (zero head-of-line blocking).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "k", rename_all = "snake_case")]
pub enum UdpPacket<T> {
    Reliable { seq: u32, payload: T },
    Unreliable { payload: T },
    Ack { seq: u32 },
    Ping { ts_ms: u64 },
    Pong { ts_ms: u64 },
}

pub fn encode_packet<T: Serialize>(packet: &UdpPacket<T>) -> serde_json::Result<Vec<u8>> {
    serde_json::to_vec(packet)
}

pub fn decode_packet<T: for<'de> Deserialize<'de>>(bytes: &[u8]) -> serde_json::Result<UdpPacket<T>> {
    serde_json::from_slice(bytes)
}

/// Wraps an already-serialized JSON payload into a `UdpPacket::Reliable` datagram
/// without re-serializing the inner struct.
pub fn encode_reliable_raw(seq: u32, payload_json: &str) -> Vec<u8> {
    let mut out = String::with_capacity(payload_json.len() + 48);
    out.push_str("{\"k\":\"reliable\",\"seq\":");
    out.push_str(&seq.to_string());
    out.push_str(",\"payload\":");
    out.push_str(payload_json);
    out.push('}');
    out.into_bytes()
}

/// Wraps an already-serialized JSON payload into a `UdpPacket::Unreliable` datagram
/// without re-serializing the inner struct.
pub fn encode_unreliable_raw(payload_json: &str) -> Vec<u8> {
    let mut out = String::with_capacity(payload_json.len() + 32);
    out.push_str("{\"k\":\"unreliable\",\"payload\":");
    out.push_str(payload_json);
    out.push('}');
    out.into_bytes()
}

pub fn encode_ack(seq: u32) -> Vec<u8> {
    format!("{{\"k\":\"ack\",\"seq\":{seq}}}").into_bytes()
}

pub fn encode_ping(ts_ms: u64) -> Vec<u8> {
    format!("{{\"k\":\"ping\",\"ts_ms\":{ts_ms}}}").into_bytes()
}

pub fn encode_pong(ts_ms: u64) -> Vec<u8> {
    format!("{{\"k\":\"pong\",\"ts_ms\":{ts_ms}}}").into_bytes()
}

/// Returns true for `ClientMessage` variants that should use `UdpPacket::Reliable`.
pub const fn is_reliable_client_message(msg: &ClientMessage) -> bool {
    !matches!(msg, ClientMessage::Input { .. })
}

/// Returns true for `ServerMessage` variants that should use `UdpPacket::Reliable`.
pub const fn is_reliable_server_message(msg: &ServerMessage) -> bool {
    !matches!(msg, ServerMessage::Snapshot { .. })
}

/// Bounded sliding-window deduplicator for incoming `UdpPacket::Reliable` sequence numbers.
#[derive(Debug, Default)]
pub struct ReliableDeduper {
    seen: HashSet<u32>,
    order: VecDeque<u32>,
}

impl ReliableDeduper {
    pub fn new() -> Self {
        Self {
            seen: HashSet::with_capacity(DEDUP_WINDOW_SIZE),
            order: VecDeque::with_capacity(DEDUP_WINDOW_SIZE),
        }
    }

    /// Returns `true` if `seq` has not been processed yet; `false` for duplicate retransmissions.
    pub fn accept(&mut self, seq: u32) -> bool {
        if !self.seen.insert(seq) {
            return false;
        }
        self.order.push_back(seq);
        while self.order.len() > DEDUP_WINDOW_SIZE {
            if let Some(old) = self.order.pop_front() {
                self.seen.remove(&old);
            }
        }
        true
    }

    pub fn clear(&mut self) {
        self.seen.clear();
        self.order.clear();
    }
}

#[derive(Debug, Clone)]
struct PendingEntry {
    bytes: Vec<u8>,
    created_at: Instant,
    last_sent: Instant,
}

/// Tracks unacknowledged outbound `UdpPacket::Reliable` packets and produces due retransmissions.
#[derive(Debug)]
pub struct ReliableOutbox {
    next_seq: u32,
    pending: BTreeMap<u32, PendingEntry>,
}

impl Default for ReliableOutbox {
    fn default() -> Self {
        Self::new()
    }
}

impl ReliableOutbox {
    pub fn new() -> Self {
        Self {
            next_seq: 1,
            pending: BTreeMap::new(),
        }
    }

    fn alloc_seq(&mut self) -> u32 {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.wrapping_add(1).max(1);
        seq
    }

    /// Enqueues a pre-serialized JSON payload and returns `(seq, encoded_datagram)` to send now.
    pub fn enqueue_raw(&mut self, payload_json: &str) -> (u32, Vec<u8>) {
        let seq = self.alloc_seq();
        let bytes = encode_reliable_raw(seq, payload_json);
        let now = Instant::now();
        self.pending.insert(
            seq,
            PendingEntry {
                bytes: bytes.clone(),
                created_at: now,
                last_sent: now,
            },
        );
        (seq, bytes)
    }

    /// Enqueues a serializable payload and returns `(seq, encoded_datagram)` to send now.
    pub fn enqueue<T: Serialize>(&mut self, payload: &T) -> serde_json::Result<(u32, Vec<u8>)> {
        let seq = self.alloc_seq();
        let bytes = encode_packet(&UdpPacket::Reliable { seq, payload })?;
        let now = Instant::now();
        self.pending.insert(
            seq,
            PendingEntry {
                bytes: bytes.clone(),
                created_at: now,
                last_sent: now,
            },
        );
        Ok((seq, bytes))
    }

    /// Acknowledges and removes `seq` from the retransmission queue.
    pub fn ack(&mut self, seq: u32) -> bool {
        self.pending.remove(&seq).is_some()
    }

    /// Returns encoded datagrams that are due for retransmission (every `UDP_RETRANSMIT_MS`)
    /// and prunes any entries older than `UDP_MAX_RETRANSMIT_AGE_SECS`.
    pub fn due_retransmits(&mut self, now: Instant) -> Vec<Vec<u8>> {
        let retransmit_after = Duration::from_millis(UDP_RETRANSMIT_MS);
        let max_age = Duration::from_secs(UDP_MAX_RETRANSMIT_AGE_SECS);

        self.pending
            .retain(|_, entry| now.duration_since(entry.created_at) < max_age);

        let mut due = Vec::new();
        for entry in self.pending.values_mut() {
            if now.duration_since(entry.last_sent) >= retransmit_after {
                entry.last_sent = now;
                due.push(entry.bytes.clone());
            }
        }
        due
    }

    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }

    pub fn clear(&mut self) {
        self.pending.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_encoders_match_typed_udp_packet_schema() {
        let err_msg = ServerMessage::Error {
            code: "test".to_string(),
            message: "merhaba".to_string(),
        };
        let payload_json = serde_json::to_string(&err_msg).unwrap();

        let rel_bytes = encode_reliable_raw(42, &payload_json);
        match decode_packet::<ServerMessage>(&rel_bytes).unwrap() {
            UdpPacket::Reliable {
                seq,
                payload: ServerMessage::Error { code, message },
            } => {
                assert_eq!(seq, 42);
                assert_eq!(code, "test");
                assert_eq!(message, "merhaba");
            }
            other => panic!("unexpected decoded reliable packet: {other:?}"),
        }

        let unrel_bytes = encode_unreliable_raw(&payload_json);
        match decode_packet::<ServerMessage>(&unrel_bytes).unwrap() {
            UdpPacket::Unreliable {
                payload: ServerMessage::Error { code, .. },
            } => assert_eq!(code, "test"),
            other => panic!("unexpected decoded unreliable packet: {other:?}"),
        }

        match decode_packet::<ServerMessage>(&encode_ack(7)).unwrap() {
            UdpPacket::Ack { seq } => assert_eq!(seq, 7),
            other => panic!("unexpected ack: {other:?}"),
        }
        match decode_packet::<ServerMessage>(&encode_ping(999)).unwrap() {
            UdpPacket::Ping { ts_ms } => assert_eq!(ts_ms, 999),
            other => panic!("unexpected ping: {other:?}"),
        }
        match decode_packet::<ServerMessage>(&encode_pong(1001)).unwrap() {
            UdpPacket::Pong { ts_ms } => assert_eq!(ts_ms, 1001),
            other => panic!("unexpected pong: {other:?}"),
        }
    }

    #[test]
    fn deduper_and_outbox_track_retransmits_and_acks() {
        let mut dedup = ReliableDeduper::new();
        assert!(dedup.accept(1));
        assert!(!dedup.accept(1));
        assert!(dedup.accept(2));

        let mut outbox = ReliableOutbox::new();
        let (seq, _) = outbox.enqueue(&ClientMessage::StartMatch).unwrap();
        assert_eq!(seq, 1);
        assert_eq!(outbox.pending_count(), 1);

        let future = Instant::now() + Duration::from_millis(UDP_RETRANSMIT_MS + 10);
        let due = outbox.due_retransmits(future);
        assert_eq!(due.len(), 1);

        assert!(outbox.ack(seq));
        assert_eq!(outbox.pending_count(), 0);
    }
}
