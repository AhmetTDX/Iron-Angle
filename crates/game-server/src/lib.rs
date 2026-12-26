pub mod room;
pub mod udp;

use std::collections::HashMap;
use std::io::ErrorKind;
use std::net::{IpAddr, SocketAddr, UdpSocket as StdUdpSocket};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Context;
use futures_util::{SinkExt, StreamExt};
use game_core::protocol::{ClientMessage, ServerMessage};
use tokio::net::{TcpListener, TcpStream, UdpSocket};
use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::JoinHandle;
use tokio::time::{interval, MissedTickBehavior};
use tokio_tungstenite::tungstenite::Message;

use crate::room::{ClientSink, JoinedRoomHandle, RoomCommand, RoomManager};
use crate::udp::{
    decode_packet, encode_ack, encode_pong, encode_unreliable_raw, ReliableDeduper, ReliableOutbox,
    UdpPacket, MAX_UDP_PACKET_SIZE, UDP_RETRANSMIT_MS, UDP_TIMEOUT_SECS,
};

/// Handle to a running authoritative IRON ANGLE server (serving BOTH TCP WebSockets
/// and native UDP on the same bound port).
///
/// Can be embedded directly inside `game-client` for "Oda Kur" hosting or used by the
/// standalone `iron-angle-server` binary. Dropping the handle triggers graceful shutdown.
pub struct ServerHandle {
    pub local_addr: SocketAddr,
    pub lan_ip: Option<IpAddr>,
    shutdown_tx: Option<oneshot::Sender<()>>,
    join_handle: Option<JoinHandle<()>>,
}

impl ServerHandle {
    /// The socket address the TCP & UDP listeners actually bound to.
    pub fn local_addr(&self) -> SocketAddr {
        self.local_addr
    }

    /// Best-effort local LAN IPv4 address for sharing with friends on the same network.
    pub fn lan_ip(&self) -> Option<IpAddr> {
        self.lan_ip
    }

    /// WebSocket URL for connecting from the local machine (`ws://127.0.0.1:<port>`).
    pub fn local_ws_url(&self) -> String {
        format!("ws://127.0.0.1:{}", self.local_addr.port())
    }

    /// Local UDP `host:port` string (`127.0.0.1:<port>`).
    pub fn local_udp_addr(&self) -> String {
        format!("127.0.0.1:{}", self.local_addr.port())
    }

    /// Shareable `host:port` string using the detected LAN IP (or `127.0.0.1` fallback).
    pub fn share_addr(&self) -> String {
        match self.lan_ip {
            Some(ip) => format!("{}:{}", ip, self.local_addr.port()),
            None => format!("127.0.0.1:{}", self.local_addr.port()),
        }
    }

    /// Signals the server listeners and all active room tasks to shut down.
    pub fn shutdown(&mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
    }

    /// Signals shutdown and waits for the server accept tasks to finish cleanly.
    pub async fn wait_shutdown(mut self) {
        self.shutdown();
        if let Some(handle) = self.join_handle.take() {
            let _ = handle.await;
        }
    }
}

impl Drop for ServerHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Starts an authoritative IRON ANGLE server serving BOTH TCP WebSockets and native UDP
/// on `bind_addr` (e.g. `"0.0.0.0:7777"` or `"127.0.0.1:0"`).
pub async fn start_server(bind_addr: &str) -> anyhow::Result<ServerHandle> {
    start_server_with_udp_timeout(bind_addr, Duration::from_secs(UDP_TIMEOUT_SECS)).await
}

async fn bind_tcp_and_udp(bind_addr: &str) -> anyhow::Result<(TcpListener, UdpSocket, SocketAddr)> {
    let ephemeral = bind_addr.ends_with(":0");
    let attempts = if ephemeral { 4 } else { 1 };
    let mut last_err: Option<anyhow::Error> = None;

    for _ in 0..attempts {
        let listener = TcpListener::bind(bind_addr)
            .await
            .with_context(|| format!("failed to bind game-server TCP listener on '{bind_addr}'"))?;
        let local_addr = listener
            .local_addr()
            .context("failed to query bound local_addr")?;

        match UdpSocket::bind(local_addr).await {
            Ok(udp_socket) => return Ok((listener, udp_socket, local_addr)),
            Err(err) if ephemeral && err.kind() == ErrorKind::AddrInUse => {
                last_err = Some(err.into());
                continue;
            }
            Err(err) => {
                return Err(err).with_context(|| {
                    format!("failed to bind game-server UDP socket on '{local_addr}'")
                });
            }
        }
    }

    Err(last_err.unwrap_or_else(|| anyhow::anyhow!("failed to bind TCP+UDP on '{bind_addr}'")))
}

async fn start_server_with_udp_timeout(
    bind_addr: &str,
    udp_timeout: Duration,
) -> anyhow::Result<ServerHandle> {
    let (listener, udp_socket, local_addr) = bind_tcp_and_udp(bind_addr).await?;
    let udp_socket = Arc::new(udp_socket);
    let lan_ip = detect_lan_ip();

    let (shutdown_tx, mut shutdown_rx) = oneshot::channel::<()>();
    let (rooms_shutdown_tx, rooms_shutdown_rx) = watch::channel(false);
    let manager = RoomManager::new(rooms_shutdown_rx.clone());

    let udp_manager = manager.clone();
    let udp_shutdown = rooms_shutdown_rx.clone();
    let udp_task = tokio::spawn(async move {
        run_udp_server(udp_socket, udp_manager, udp_shutdown, udp_timeout).await;
    });

    let join_handle = tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = &mut shutdown_rx => {
                    let _ = rooms_shutdown_tx.send(true);
                    break;
                }
                accept_res = listener.accept() => {
                    match accept_res {
                        Ok((stream, _peer)) => {
                            // Disable Nagle's algorithm before WebSocket upgrade to eliminate
                            // 40-200ms Windows TCP Delayed-ACK stutter on 60Hz snapshots/inputs.
                            let _ = stream.set_nodelay(true);
                            let mgr = manager.clone();
                            let conn_shutdown = rooms_shutdown_rx.clone();
                            tokio::spawn(async move {
                                handle_connection(stream, mgr, conn_shutdown).await;
                            });
                        }
                        Err(_) => {
                            // Brief backoff on transient accept errors (e.g. FD exhaustion)
                            tokio::time::sleep(Duration::from_millis(25)).await;
                        }
                    }
                }
            }
        }
        let _ = udp_task.await;
    });

    Ok(ServerHandle {
        local_addr,
        lan_ip,
        shutdown_tx: Some(shutdown_tx),
        join_handle: Some(join_handle),
    })
}

/// Best-effort detection of the host's primary non-loopback IPv4 LAN address.
/// Uses OS routing table lookup via UDP `connect` (sends no packets on the wire).
pub fn detect_lan_ip() -> Option<IpAddr> {
    const PROBE_TARGETS: &[&str] = &[
        "8.8.8.8:80",
        "1.1.1.1:80",
        "192.168.1.1:80",
        "10.0.0.1:80",
    ];

    for target in PROBE_TARGETS {
        if let Ok(socket) = StdUdpSocket::bind("0.0.0.0:0") {
            if socket.connect(target).is_ok() {
                if let Ok(addr) = socket.local_addr() {
                    let ip = addr.ip();
                    if ip.is_ipv4() && !ip.is_loopback() && !ip.is_unspecified() {
                        return Some(ip);
                    }
                }
            }
        }
    }
    None
}

async fn run_udp_server(
    socket: Arc<UdpSocket>,
    manager: RoomManager,
    mut shutdown_rx: watch::Receiver<bool>,
    udp_timeout: Duration,
) {
    let mut peers: HashMap<SocketAddr, mpsc::Sender<Vec<u8>>> = HashMap::new();
    let (peer_closed_tx, mut peer_closed_rx) = mpsc::unbounded_channel::<SocketAddr>();
    let mut buf = vec![0u8; MAX_UDP_PACKET_SIZE];

    loop {
        if *shutdown_rx.borrow() {
            break;
        }
        tokio::select! {
            biased;
            changed = shutdown_rx.changed() => {
                if changed.is_err() || *shutdown_rx.borrow() {
                    break;
                }
            }
            Some(closed_addr) = peer_closed_rx.recv() => {
                // Only remove if the sender is actually closed (in case a fresh peer already replaced it).
                if let Some(tx) = peers.get(&closed_addr) {
                    if tx.is_closed() {
                        peers.remove(&closed_addr);
                    }
                }
            }
            recv_res = socket.recv_from(&mut buf) => {
                let (len, peer_addr) = match recv_res {
                    Ok(pair) => pair,
                    Err(_) => {
                        // On Windows, ICMP Port Unreachable can surface as WSAECONNRESET (10054)
                        // on unconnected UDP sockets; ignore and keep serving other peers.
                        continue;
                    }
                };
                if len == 0 {
                    continue;
                }

                let datagram = buf[..len].to_vec();

                let pending_for_new_peer = match peers.get(&peer_addr) {
                    Some(tx) => match tx.try_send(datagram) {
                        Ok(()) | Err(mpsc::error::TrySendError::Full(_)) => None,
                        Err(mpsc::error::TrySendError::Closed(returned)) => Some(returned),
                    },
                    None => Some(datagram),
                };

                if let Some(first_datagram) = pending_for_new_peer {
                    let (datagram_tx, datagram_rx) = mpsc::channel::<Vec<u8>>(128);
                    let _ = datagram_tx.try_send(first_datagram);
                    peers.insert(peer_addr, datagram_tx);

                    let peer_socket = Arc::clone(&socket);
                    let peer_manager = manager.clone();
                    let peer_shutdown = shutdown_rx.clone();
                    let closed_notify = peer_closed_tx.clone();
                    tokio::spawn(async move {
                        handle_udp_peer(
                            peer_socket,
                            peer_addr,
                            datagram_rx,
                            peer_manager,
                            peer_shutdown,
                            udp_timeout,
                        )
                        .await;
                        let _ = closed_notify.send(peer_addr);
                    });
                }
            }
        }
    }
}

async fn handle_udp_peer(
    socket: Arc<UdpSocket>,
    peer_addr: SocketAddr,
    mut datagram_rx: mpsc::Receiver<Vec<u8>>,
    manager: RoomManager,
    mut shutdown_rx: watch::Receiver<bool>,
    udp_timeout: Duration,
) {
    let (reliable_tx, mut reliable_rx) = mpsc::channel::<Arc<String>>(128);
    let (snapshot_tx, mut snapshot_rx) = watch::channel::<Option<Arc<String>>>(None);
    let client_sink = ClientSink::new(reliable_tx, snapshot_tx);

    let mut outbox = ReliableOutbox::new();
    let mut deduper = ReliableDeduper::new();
    let mut current_room: Option<JoinedRoomHandle> = None;
    let mut last_heard = Instant::now();
    let mut last_input_seq: u32 = 0;

    let check_ms = (UDP_RETRANSMIT_MS / 2).max(25);
    let mut maintenance_timer = interval(Duration::from_millis(check_ms));
    maintenance_timer.set_missed_tick_behavior(MissedTickBehavior::Skip);

    loop {
        if *shutdown_rx.borrow() {
            break;
        }
        tokio::select! {
            biased;
            changed = shutdown_rx.changed() => {
                if changed.is_err() || *shutdown_rx.borrow() {
                    break;
                }
            }
            maybe_bytes = datagram_rx.recv() => {
                let Some(bytes) = maybe_bytes else {
                    break;
                };
                last_heard = Instant::now();
                match decode_packet::<ClientMessage>(&bytes) {
                    Ok(UdpPacket::Ping { ts_ms }) => {
                        let _ = socket.send_to(&encode_pong(ts_ms), peer_addr).await;
                    }
                    Ok(UdpPacket::Pong { .. }) => {}
                    Ok(UdpPacket::Ack { seq }) => {
                        outbox.ack(seq);
                    }
                    Ok(UdpPacket::Reliable { seq, payload }) => {
                        let _ = socket.send_to(&encode_ack(seq), peer_addr).await;
                        if deduper.accept(seq) {
                            if matches!(
                                payload,
                                ClientMessage::CreateRoom { .. } | ClientMessage::JoinRoom { .. }
                            ) {
                                last_input_seq = 0;
                            }
                            dispatch_client_message(
                                payload,
                                &manager,
                                &client_sink,
                                &mut current_room,
                            )
                            .await;
                        }
                    }
                    Ok(UdpPacket::Unreliable { payload }) => {
                        match payload {
                            ClientMessage::Input { input } => {
                                // Drop small out-of-order UDP input packets while still allowing
                                // seq == 0 or large counter resets (e.g. rematch/reconnect).
                                let is_stale = input.seq != 0
                                    && last_input_seq != 0
                                    && input.seq <= last_input_seq
                                    && last_input_seq.saturating_sub(input.seq) < 1000;
                                if !is_stale {
                                    if input.seq != 0 {
                                        last_input_seq = input.seq;
                                    }
                                    dispatch_client_message(
                                        ClientMessage::Input { input },
                                        &manager,
                                        &client_sink,
                                        &mut current_room,
                                    )
                                    .await;
                                }
                            }
                            other => {
                                dispatch_client_message(
                                    other,
                                    &manager,
                                    &client_sink,
                                    &mut current_room,
                                )
                                .await;
                            }
                        }
                    }
                    Err(err) => {
                        client_sink.send_message(&ServerMessage::Error {
                            code: "invalid_message".to_string(),
                            message: format!("Geçersiz UDP paketi: {err}"),
                        });
                    }
                }
            }
            maybe_reliable = reliable_rx.recv() => {
                let Some(json) = maybe_reliable else {
                    break;
                };
                let (_seq, datagram) = outbox.enqueue_raw(&json);
                let _ = socket.send_to(&datagram, peer_addr).await;
            }
            snap_changed = snapshot_rx.changed() => {
                if snap_changed.is_err() {
                    break;
                }
                let latest_snap = snapshot_rx.borrow_and_update().clone();
                if let Some(snap_json) = latest_snap {
                    let datagram = encode_unreliable_raw(&snap_json);
                    let _ = socket.send_to(&datagram, peer_addr).await;
                }
            }
            _ = maintenance_timer.tick() => {
                let now = Instant::now();
                if now.duration_since(last_heard) >= udp_timeout {
                    break;
                }
                for datagram in outbox.due_retransmits(now) {
                    let _ = socket.send_to(&datagram, peer_addr).await;
                }
            }
        }
    }

    if let Some(room) = current_room.take() {
        let _ = room
            .cmd_tx
            .send(RoomCommand::Disconnect {
                player_id: room.player_id,
            })
            .await;
    }
}

#[inline]
fn arc_into_string(arc: Arc<String>) -> String {
    Arc::try_unwrap(arc).unwrap_or_else(|shared| (*shared).clone())
}

async fn handle_connection(
    stream: TcpStream,
    manager: RoomManager,
    mut shutdown_rx: watch::Receiver<bool>,
) {
    // Ensure TCP_NODELAY is always set before WebSocket handshake.
    let _ = stream.set_nodelay(true);

    let Ok(ws_stream) = tokio_tungstenite::accept_async(stream).await else {
        return;
    };

    let (mut ws_tx, mut ws_rx) = ws_stream.split();
    let (reliable_tx, mut reliable_rx) = mpsc::channel::<Arc<String>>(128);
    let (snapshot_tx, mut snapshot_rx) = watch::channel::<Option<Arc<String>>>(None);
    let client_sink = ClientSink::new(reliable_tx, snapshot_tx);
    let (pong_tx, mut pong_rx) = mpsc::channel::<Vec<u8>>(16);

    let mut writer_shutdown = shutdown_rx.clone();
    let writer_task = tokio::spawn(async move {
        loop {
            if *writer_shutdown.borrow() {
                let _ = ws_tx.send(Message::Close(None)).await;
                break;
            }
            tokio::select! {
                biased;
                changed = writer_shutdown.changed() => {
                    if changed.is_err() || *writer_shutdown.borrow() {
                        let _ = ws_tx.send(Message::Close(None)).await;
                        break;
                    }
                }
                maybe_pong = pong_rx.recv() => {
                    if let Some(payload) = maybe_pong {
                        if ws_tx.send(Message::Pong(payload)).await.is_err() {
                            break;
                        }
                    }
                }
                maybe_reliable = reliable_rx.recv() => {
                    let Some(first_json) = maybe_reliable else {
                        break;
                    };
                    if ws_tx.feed(Message::Text(arc_into_string(first_json))).await.is_err() {
                        break;
                    }
                    // Coalesce any immediately ready reliable events + latest snapshot into one TCP flush.
                    for _ in 0..8 {
                        match reliable_rx.try_recv() {
                            Ok(extra_json) => {
                                if ws_tx.feed(Message::Text(arc_into_string(extra_json))).await.is_err() {
                                    return;
                                }
                            }
                            Err(_) => break,
                        }
                    }
                    if snapshot_rx.has_changed().unwrap_or(false) {
                        let latest_snap = snapshot_rx.borrow_and_update().clone();
                        if let Some(snap_json) = latest_snap {
                            if ws_tx.feed(Message::Text(arc_into_string(snap_json))).await.is_err() {
                                break;
                            }
                        }
                    }
                    if ws_tx.flush().await.is_err() {
                        break;
                    }
                }
                snap_changed = snapshot_rx.changed() => {
                    if snap_changed.is_err() {
                        break;
                    }
                    let latest_snap = snapshot_rx.borrow_and_update().clone();
                    if let Some(snap_json) = latest_snap {
                        if ws_tx.send(Message::Text(arc_into_string(snap_json))).await.is_err() {
                            break;
                        }
                    }
                }
            }
        }
    });

    let mut current_room: Option<JoinedRoomHandle> = None;

    loop {
        if *shutdown_rx.borrow() {
            break;
        }
        let next_frame = tokio::select! {
            biased;
            changed = shutdown_rx.changed() => {
                if changed.is_err() || *shutdown_rx.borrow() {
                    break;
                }
                continue;
            }
            frame = ws_rx.next() => frame,
        };

        let Some(frame_res) = next_frame else {
            break;
        };

        let Ok(frame) = frame_res else {
            break;
        };

        match frame {
            Message::Text(text) => {
                let parsed: Result<ClientMessage, _> = serde_json::from_str(&text);
                match parsed {
                    Ok(client_msg) => {
                        dispatch_client_message(
                            client_msg,
                            &manager,
                            &client_sink,
                            &mut current_room,
                        )
                        .await;
                    }
                    Err(err) => {
                        client_sink.send_message(&ServerMessage::Error {
                            code: "invalid_message".to_string(),
                            message: format!("Geçersiz mesaj biçimi: {err}"),
                        });
                    }
                }
            }
            Message::Ping(payload) => {
                let _ = pong_tx.try_send(payload);
            }
            Message::Close(_) => {
                break;
            }
            Message::Binary(_) | Message::Pong(_) | Message::Frame(_) => {}
        }
    }

    if let Some(room) = current_room.take() {
        let _ = room
            .cmd_tx
            .send(RoomCommand::Disconnect {
                player_id: room.player_id,
            })
            .await;
    }

    drop(client_sink);
    drop(pong_tx);
    let _ = writer_task.await;
}

async fn dispatch_client_message(
    msg: ClientMessage,
    manager: &RoomManager,
    client_sink: &ClientSink,
    current_room: &mut Option<JoinedRoomHandle>,
) {
    match msg {
        ClientMessage::ListRooms => {
            let rooms = manager.list_rooms().await;
            client_sink.send_message(&ServerMessage::RoomList { rooms });
        }
        ClientMessage::RegisterExternalRoom { listing } => {
            manager.register_external_room(listing).await;
        }
        ClientMessage::CreateRoom {
            player_name,
            config,
            tank_model,
        } => {
            leave_current_room(current_room).await;
            let handle = manager
                .create_room(player_name, config, tank_model, client_sink.clone())
                .await;
            *current_room = Some(handle);
        }
        ClientMessage::JoinRoom {
            room_code,
            player_name,
            tank_model,
        } => {
            leave_current_room(current_room).await;
            match manager
                .join_room(&room_code, player_name, tank_model, client_sink.clone())
                .await
            {
                Ok(handle) => {
                    *current_room = Some(handle);
                }
                Err((code, message)) => {
                    client_sink.send_message(&ServerMessage::Error { code, message });
                }
            }
        }
        ClientMessage::LeaveRoom => {
            leave_current_room(current_room).await;
        }
        ClientMessage::SetTeam { team } => {
            send_room_cmd(current_room, client_sink, |player_id| RoomCommand::SetTeam {
                player_id,
                team,
            })
            .await;
        }
        ClientMessage::SetTankModel { tank_model } => {
            send_room_cmd(current_room, client_sink, |player_id| {
                RoomCommand::SetTankModel {
                    player_id,
                    tank_model,
                }
            })
            .await;
        }
        ClientMessage::SetReady { ready } => {
            send_room_cmd(current_room, client_sink, |player_id| RoomCommand::SetReady {
                player_id,
                ready,
            })
            .await;
        }
        ClientMessage::SetMode { mode } => {
            send_room_cmd(current_room, client_sink, |player_id| RoomCommand::SetMode {
                player_id,
                mode,
            })
            .await;
        }
        ClientMessage::UpdateConfig { config } => {
            send_room_cmd(current_room, client_sink, |player_id| {
                RoomCommand::UpdateConfig { player_id, config }
            })
            .await;
        }
        ClientMessage::StartMatch => {
            send_room_cmd(current_room, client_sink, |player_id| {
                RoomCommand::StartMatch { player_id }
            })
            .await;
        }
        ClientMessage::Input { input } => {
            if let Some(room) = current_room.as_ref() {
                let cmd = RoomCommand::Input {
                    player_id: room.player_id.clone(),
                    input,
                };
                if !input.fire {
                    // Never drop a fire-release / idle input even under brief channel congestion.
                    let _ = room.cmd_tx.send(cmd).await;
                } else {
                    let _ = room.cmd_tx.try_send(cmd);
                }
            }
        }
        ClientMessage::RequestRematch => {
            send_room_cmd(current_room, client_sink, |player_id| {
                RoomCommand::RequestRematch { player_id }
            })
            .await;
        }
        ClientMessage::ReturnToLobby => {
            send_room_cmd(current_room, client_sink, |player_id| {
                RoomCommand::ReturnToLobby { player_id }
            })
            .await;
        }
    }
}

async fn leave_current_room(current_room: &mut Option<JoinedRoomHandle>) {
    if let Some(room) = current_room.take() {
        let _ = room
            .cmd_tx
            .send(RoomCommand::Disconnect {
                player_id: room.player_id,
            })
            .await;
    }
}

async fn send_room_cmd<F>(
    current_room: &mut Option<JoinedRoomHandle>,
    client_sink: &ClientSink,
    build_cmd: F,
) where
    F: FnOnce(String) -> RoomCommand,
{
    let Some(room) = current_room.as_ref() else {
        client_sink.send_message(&ServerMessage::Error {
            code: "not_in_room".to_string(),
            message: "Önce bir odaya katılmalı veya oda kurmalısınız.".to_string(),
        });
        return;
    };

    let cmd = build_cmd(room.player_id.clone());
    if room.cmd_tx.send(cmd).await.is_err() {
        *current_room = None;
        client_sink.send_message(&ServerMessage::Error {
            code: "room_closed".to_string(),
            message: "Oda artık aktif değil.".to_string(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::udp::{encode_packet, encode_ping};
    use game_core::protocol::{GameMode, RoomConfig};
    use tokio::time::timeout;

    #[tokio::test]
    async fn udp_peer_timeout_converts_disconnected_player_to_bot() {
        let handle = start_server_with_udp_timeout("127.0.0.1:0", Duration::from_millis(350))
            .await
            .expect("start_server_with_udp_timeout");
        let server_addr = handle.local_addr();

        let host_sock = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let guest_sock = UdpSocket::bind("127.0.0.1:0").await.unwrap();

        let create = encode_packet(&UdpPacket::Reliable {
            seq: 1,
            payload: ClientMessage::CreateRoom {
                player_name: "UdpHost".to_string(),
                config: RoomConfig::for_mode(GameMode::OneVsOne),
                tank_model: Default::default(),
            },
        })
        .unwrap();
        host_sock.send_to(&create, server_addr).await.unwrap();

        let mut buf = vec![0u8; MAX_UDP_PACKET_SIZE];
        let (room_code, host_id) = timeout(Duration::from_secs(2), async {
            loop {
                let (n, _) = host_sock.recv_from(&mut buf).await.unwrap();
                if let Ok(UdpPacket::Reliable {
                    seq,
                    payload:
                        ServerMessage::RoomJoined {
                            room_code,
                            player_id,
                            ..
                        },
                }) = decode_packet::<ServerMessage>(&buf[..n])
                {
                    let _ = host_sock.send_to(&encode_ack(seq), server_addr).await;
                    return (room_code, player_id);
                }
            }
        })
        .await
        .expect("host RoomJoined");

        let join = encode_packet(&UdpPacket::Reliable {
            seq: 1,
            payload: ClientMessage::JoinRoom {
                room_code,
                player_name: "UdpGuest".to_string(),
                tank_model: Default::default(),
            },
        })
        .unwrap();
        guest_sock.send_to(&join, server_addr).await.unwrap();

        let guest_id = timeout(Duration::from_secs(2), async {
            loop {
                let (n, _) = guest_sock.recv_from(&mut buf).await.unwrap();
                if let Ok(UdpPacket::Reliable {
                    seq,
                    payload: ServerMessage::RoomJoined { player_id, .. },
                }) = decode_packet::<ServerMessage>(&buf[..n])
                {
                    let _ = guest_sock.send_to(&encode_ack(seq), server_addr).await;
                    return player_id;
                }
            }
        })
        .await
        .expect("guest RoomJoined");

        let start = encode_packet(&UdpPacket::Reliable {
            seq: 2,
            payload: ClientMessage::StartMatch,
        })
        .unwrap();
        host_sock.send_to(&start, server_addr).await.unwrap();

        timeout(Duration::from_secs(2), async {
            loop {
                let (n, _) = guest_sock.recv_from(&mut buf).await.unwrap();
                if let Ok(UdpPacket::Reliable {
                    seq,
                    payload: ServerMessage::MatchStarted { .. },
                }) = decode_packet::<ServerMessage>(&buf[..n])
                {
                    let _ = guest_sock.send_to(&encode_ack(seq), server_addr).await;
                    return;
                }
            }
        })
        .await
        .expect("guest MatchStarted");

        // Drop host silently (no LeaveRoom) while guest sends keep-alive pings.
        drop(host_sock);

        let mut ping_tick = interval(Duration::from_millis(100));
        let host_migrated_and_bot = timeout(Duration::from_secs(3), async {
            let mut saw_host_migrated = false;
            let mut saw_bot_takeover = false;
            while !(saw_host_migrated && saw_bot_takeover) {
                tokio::select! {
                    _ = ping_tick.tick() => {
                        let _ = guest_sock.send_to(&encode_ping(1), server_addr).await;
                    }
                    Ok((n, _)) = guest_sock.recv_from(&mut buf) => {
                        match decode_packet::<ServerMessage>(&buf[..n]) {
                            Ok(UdpPacket::Reliable { seq, payload }) => {
                                let _ = guest_sock.send_to(&encode_ack(seq), server_addr).await;
                                if let ServerMessage::LobbyUpdate { lobby } = payload {
                                    if lobby.host_id == guest_id {
                                        saw_host_migrated = true;
                                    }
                                }
                            }
                            Ok(UdpPacket::Unreliable { payload: ServerMessage::Snapshot { snapshot } }) => {
                                if snapshot.tanks.iter().any(|t| t.id == host_id && t.is_bot) {
                                    saw_bot_takeover = true;
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            true
        })
        .await
        .expect("expected UDP timeout to migrate host and convert old host to bot");

        assert!(host_migrated_and_bot);
        handle.wait_shutdown().await;
    }
}
