use std::collections::VecDeque;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use futures_util::{SinkExt, StreamExt};
use game_core::protocol::{
    ClientMessage, RoomConfig, RoomListing, ServerMessage, TankModel, WorldSnapshot,
};
use game_server::udp::{
    decode_packet, encode_ack, encode_packet, encode_ping, encode_pong,
    is_reliable_client_message, ReliableDeduper, ReliableOutbox, UdpPacket, MAX_UDP_PACKET_SIZE,
    UDP_HEARTBEAT_INTERVAL_MS, UDP_TIMEOUT_SECS,
};
use game_server::ServerHandle;
use tokio::net::{TcpStream, UdpSocket};
use tokio::runtime::Runtime;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::Message;

/// Transport protocol selectable when joining a remote or LAN server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransportProtocol {
    Udp,
    Tcp,
}

impl Default for TransportProtocol {
    fn default() -> Self {
        Self::Udp
    }
}

/// Discrete events delivered from the async network bridge to the GPUI thread.
/// High-frequency `WorldSnapshot`s bypass this queue via an overwrite-latest slot
/// so the renderer never falls behind on stale frames.
#[derive(Debug, Clone)]
pub enum NetEvent {
    Connected {
        is_host_server: bool,
        share_addr: Option<String>,
        local_port: Option<u16>,
        auto_start_match: bool,
    },
    RoomList(Vec<RoomListing>),
    ServerMsg(ServerMessage),
    Disconnected(String),
    Error(String),
}

struct ActiveSession {
    tx: mpsc::UnboundedSender<ClientMessage>,
    net_task: JoinHandle<()>,
    embedded_server: Option<ServerHandle>,
}

/// Thread-safe async network client supporting both native UDP and `TCP_NODELAY`
/// WebSockets, plus optional embedded `game_server` hosting.
pub struct NetClient {
    runtime: OnceLock<Arc<Runtime>>,
    events: Arc<Mutex<VecDeque<NetEvent>>>,
    latest_snapshot: Arc<Mutex<Option<(WorldSnapshot, Instant)>>>,
    session: Arc<Mutex<Option<ActiveSession>>>,
    connected: Arc<Mutex<bool>>,
}

impl NetClient {
    pub fn new() -> anyhow::Result<Self> {
        Ok(Self {
            runtime: OnceLock::new(),
            events: Arc::new(Mutex::new(VecDeque::new())),
            latest_snapshot: Arc::new(Mutex::new(None)),
            session: Arc::new(Mutex::new(None)),
            connected: Arc::new(Mutex::new(false)),
        })
    }

    fn runtime_handle(&self) -> tokio::runtime::Handle {
        let rt = self.runtime.get_or_init(|| {
            Arc::new(
                tokio::runtime::Builder::new_multi_thread()
                    .worker_threads(2)
                    .enable_all()
                    .build()
                    .expect("Tokio ağ çalışma zamanı başlatılamadı"),
            )
        });
        rt.handle().clone()
    }

    pub fn is_connected(&self) -> bool {
        *self.connected.lock().unwrap()
    }

    pub fn drain_events(&self) -> Vec<NetEvent> {
        let mut queue = self.events.lock().unwrap();
        queue.drain(..).collect()
    }

    /// Take the most recent authoritative snapshot (if a new one arrived since last frame).
    pub fn take_latest_snapshot(&self) -> Option<(WorldSnapshot, Instant)> {
        self.latest_snapshot.lock().unwrap().take()
    }

    pub fn send(&self, msg: ClientMessage) {
        if let Some(session) = self.session.lock().unwrap().as_ref() {
            let _ = session.tx.send(msg);
        }
    }

    pub fn disconnect(&self) {
        let prev = self.session.lock().unwrap().take();
        *self.connected.lock().unwrap() = false;
        *self.latest_snapshot.lock().unwrap() = None;
        if let Some(mut s) = prev {
            let _ = s.tx.send(ClientMessage::LeaveRoom);
            s.net_task.abort();
            if let Some(mut srv) = s.embedded_server.take() {
                srv.shutdown();
            }
        }
    }

    /// Launch a local embedded server and immediately create & start a bot match.
    pub fn start_singleplayer(
        &self,
        player_name: String,
        mut config: RoomConfig,
        tank_model: TankModel,
    ) {
        config.bot_fill = true;
        self.disconnect();
        self.spawn_host_flow("127.0.0.1:0".to_string(), player_name, config, tank_model, true);
    }

    /// Launch an embedded server listening on LAN (`0.0.0.0:<port>`, both UDP & TCP),
    /// create a room, and open the multiplayer lobby so friends can join.
    pub fn host_room(
        &self,
        port: u16,
        player_name: String,
        config: RoomConfig,
        tank_model: TankModel,
    ) {
        self.disconnect();
        let bind_addr = format!("0.0.0.0:{port}");
        self.spawn_host_flow(bind_addr, player_name, config, tank_model, false);
    }

    /// Connect to a remote/external server and create a new public room on it
    /// (requires zero port-forwarding for players; immediately appears in the server browser).
    pub fn create_room_remote(
        &self,
        raw_addr: String,
        player_name: String,
        config: RoomConfig,
        tank_model: TankModel,
        protocol: TransportProtocol,
    ) {
        self.disconnect();

        let events = Arc::clone(&self.events);
        let latest_snapshot = Arc::clone(&self.latest_snapshot);
        let session_slot = Arc::clone(&self.session);
        let connected = Arc::clone(&self.connected);
        let runtime_handle = self.runtime_handle();

        let initial_msg = ClientMessage::CreateRoom {
            player_name,
            config,
            tank_model,
        };

        match protocol {
            TransportProtocol::Udp => {
                let host_port = normalize_udp_host_port(&raw_addr);
                runtime_handle.spawn(async move {
                    Self::connect_and_run_udp(
                        host_port,
                        initial_msg,
                        None,
                        false,
                        events,
                        latest_snapshot,
                        session_slot,
                        connected,
                    )
                    .await;
                });
            }
            TransportProtocol::Tcp => {
                let ws_url = normalize_ws_url(&raw_addr);
                runtime_handle.spawn(async move {
                    Self::connect_and_run_ws(
                        ws_url,
                        initial_msg,
                        None,
                        false,
                        events,
                        latest_snapshot,
                        session_slot,
                        connected,
                    )
                    .await;
                });
            }
        }
    }

    /// One-shot query to fetch the live list of open rooms/servers from an external server.
    /// Automatically falls back between UDP and TCP WebSocket if the primary protocol times out.
    pub fn fetch_room_list(&self, raw_addr: String, protocol: TransportProtocol) {
        let events = Arc::clone(&self.events);
        let runtime_handle = self.runtime_handle();

        runtime_handle.spawn(async move {
            async fn query_tcp(raw_addr: &str) -> Result<Vec<RoomListing>, String> {
                let ws_url = normalize_ws_url(raw_addr);
                let (mut ws, _) = tokio_tungstenite::connect_async(&ws_url)
                    .await
                    .map_err(|e| format!("TCP bağlantı hatası ({ws_url}): {e}"))?;
                let json = serde_json::to_string(&ClientMessage::ListRooms)
                    .map_err(|e| e.to_string())?;
                ws.send(Message::Text(json))
                    .await
                    .map_err(|e| format!("İstek gönderilemedi: {e}"))?;
                while let Some(Ok(frame)) = ws.next().await {
                    if let Message::Text(txt) = frame {
                        if let Ok(ServerMessage::RoomList { rooms }) =
                            serde_json::from_str::<ServerMessage>(&txt)
                        {
                            let _ = ws.close(None).await;
                            return Ok(rooms);
                        }
                    }
                }
                Err("Sunucu oda listesi göndermedi (eski iron-angle-server.exe olabilir).".to_string())
            }

            async fn query_udp(raw_addr: &str) -> Result<Vec<RoomListing>, String> {
                let host_port = normalize_udp_host_port(raw_addr);
                let remote = tokio::net::lookup_host(&host_port)
                    .await
                    .map_err(|e| format!("Adres çözümlenemedi ({host_port}): {e}"))?
                    .find(|a| a.is_ipv4())
                    .ok_or_else(|| format!("Sunucu bulunamadı: {host_port}"))?;
                let sock = UdpSocket::bind("0.0.0.0:0")
                    .await
                    .map_err(|e| format!("UDP soketi açılamadı: {e}"))?;
                sock.connect(remote)
                    .await
                    .map_err(|e| format!("UDP bağlantı hatası: {e}"))?;
                let pkt = encode_packet(&UdpPacket::Reliable {
                    seq: 1,
                    payload: ClientMessage::ListRooms,
                })
                .map_err(|e| e.to_string())?;
                let _ = sock.send(&pkt).await;

                let mut buf = vec![0u8; MAX_UDP_PACKET_SIZE];
                loop {
                    let len = sock
                        .recv(&mut buf)
                        .await
                        .map_err(|e| format!("UDP yanıt alınamadı: {e}"))?;
                    if let Ok(
                        UdpPacket::Reliable { payload, .. } | UdpPacket::Unreliable { payload },
                    ) = decode_packet::<ServerMessage>(&buf[..len])
                    {
                        if let ServerMessage::RoomList { rooms } = payload {
                            return Ok(rooms);
                        }
                    }
                }
            }

            let primary = match protocol {
                TransportProtocol::Tcp => {
                    tokio::time::timeout(Duration::from_millis(2500), query_tcp(&raw_addr)).await
                }
                TransportProtocol::Udp => {
                    tokio::time::timeout(Duration::from_millis(2000), query_udp(&raw_addr)).await
                }
            };

            if let Ok(Ok(rooms)) = primary {
                push_event(&events, NetEvent::RoomList(rooms));
                return;
            }

            // Automatic fallback to the other protocol (handles TCP-only or UDP-only servers seamlessly!)
            let fallback = match protocol {
                TransportProtocol::Tcp => {
                    tokio::time::timeout(Duration::from_millis(2000), query_udp(&raw_addr)).await
                }
                TransportProtocol::Udp => {
                    tokio::time::timeout(Duration::from_millis(2500), query_tcp(&raw_addr)).await
                }
            };

            match fallback {
                Ok(Ok(rooms)) => push_event(&events, NetEvent::RoomList(rooms)),
                _ => {
                    let primary_err = match primary {
                        Ok(Err(e)) => e,
                        _ => format!("Sunucuya ulaşılamadı ({raw_addr})"),
                    };
                    push_event(
                        &events,
                        NetEvent::Error(format!(
                            "{primary_err} — Sunucuda güncel iron-angle-server.exe açık mı ve port dışa açık mı?"
                        )),
                    );
                }
            }
        });
    }

    /// Connect to a remote or LAN server and join an existing room by code.
    pub fn join_room(
        &self,
        raw_addr: String,
        room_code: String,
        player_name: String,
        tank_model: TankModel,
        protocol: TransportProtocol,
    ) {
        self.disconnect();

        let events = Arc::clone(&self.events);
        let latest_snapshot = Arc::clone(&self.latest_snapshot);
        let session_slot = Arc::clone(&self.session);
        let connected = Arc::clone(&self.connected);
        let runtime_handle = self.runtime_handle();

        let initial_msg = ClientMessage::JoinRoom {
            room_code: room_code.trim().to_uppercase(),
            player_name,
            tank_model,
        };

        match protocol {
            TransportProtocol::Udp => {
                let host_port = normalize_udp_host_port(&raw_addr);
                runtime_handle.spawn(async move {
                    Self::connect_and_run_udp(
                        host_port,
                        initial_msg,
                        None,
                        false,
                        events,
                        latest_snapshot,
                        session_slot,
                        connected,
                    )
                    .await;
                });
            }
            TransportProtocol::Tcp => {
                let ws_url = normalize_ws_url(&raw_addr);
                runtime_handle.spawn(async move {
                    Self::connect_and_run_ws(
                        ws_url,
                        initial_msg,
                        None,
                        false,
                        events,
                        latest_snapshot,
                        session_slot,
                        connected,
                    )
                    .await;
                });
            }
        }
    }

    fn spawn_host_flow(
        &self,
        bind_addr: String,
        player_name: String,
        config: RoomConfig,
        tank_model: TankModel,
        auto_start_match: bool,
    ) {
        let events = Arc::clone(&self.events);
        let latest_snapshot = Arc::clone(&self.latest_snapshot);
        let session_slot = Arc::clone(&self.session);
        let connected = Arc::clone(&self.connected);
        let runtime_handle = self.runtime_handle();

        runtime_handle.spawn(async move {
            let server_res = match game_server::start_server(&bind_addr).await {
                Ok(h) => Ok(h),
                Err(_) if bind_addr != "127.0.0.1:0" => {
                    game_server::start_server("0.0.0.0:0").await
                }
                Err(e) => Err(e),
            };

            let server = match server_res {
                Ok(handle) => handle,
                Err(err) => {
                    push_event(
                        &events,
                        NetEvent::Error(format!("Yerel sunucu başlatılamadı: {err}")),
                    );
                    return;
                }
            };

            let ws_url = server.local_ws_url();
            let initial_msg = ClientMessage::CreateRoom {
                player_name,
                config,
                tank_model,
            };

            Self::connect_and_run_ws(
                ws_url,
                initial_msg,
                Some(server),
                auto_start_match,
                events,
                latest_snapshot,
                session_slot,
                connected,
            )
            .await;
        });
    }

    #[allow(clippy::too_many_arguments)]
    async fn connect_and_run_udp(
        host_port: String,
        initial_msg: ClientMessage,
        mut embedded_server: Option<ServerHandle>,
        auto_start_match: bool,
        events: Arc<Mutex<VecDeque<NetEvent>>>,
        latest_snapshot: Arc<Mutex<Option<(WorldSnapshot, Instant)>>>,
        session_slot: Arc<Mutex<Option<ActiveSession>>>,
        connected: Arc<Mutex<bool>>,
    ) {
        let resolved = match tokio::net::lookup_host(&host_port).await {
            Ok(iter) => {
                let addrs: Vec<std::net::SocketAddr> = iter.collect();
                addrs
                    .iter()
                    .copied()
                    .find(|a| a.is_ipv4())
                    .or_else(|| addrs.first().copied())
            }
            Err(err) => {
                if let Some(mut srv) = embedded_server.take() {
                    srv.shutdown();
                }
                push_event(
                    &events,
                    NetEvent::Error(format!("UDP adresi çözümlenemedi ({host_port}): {err}")),
                );
                return;
            }
        };

        let Some(remote_addr) = resolved else {
            if let Some(mut srv) = embedded_server.take() {
                srv.shutdown();
            }
            push_event(
                &events,
                NetEvent::Error(format!("Sunucu adresi bulunamadı: {host_port}")),
            );
            return;
        };

        let bind_local = if remote_addr.is_ipv4() {
            "0.0.0.0:0"
        } else {
            "[::]:0"
        };
        let socket = match UdpSocket::bind(bind_local).await {
            Ok(s) => s,
            Err(err) => {
                if let Some(mut srv) = embedded_server.take() {
                    srv.shutdown();
                }
                push_event(
                    &events,
                    NetEvent::Error(format!("UDP soketi açılamadı: {err}")),
                );
                return;
            }
        };

        if let Err(err) = socket.connect(remote_addr).await {
            if let Some(mut srv) = embedded_server.take() {
                srv.shutdown();
            }
            push_event(
                &events,
                NetEvent::Error(format!("UDP bağlantısı kurulamadı ({remote_addr}): {err}")),
            );
            return;
        }

        let is_host_server = embedded_server.is_some();
        let share_addr = embedded_server.as_ref().map(|s| s.share_addr());
        let local_port = embedded_server.as_ref().map(|s| s.local_addr().port());

        let (tx, mut rx) = mpsc::unbounded_channel::<ClientMessage>();
        let _ = tx.send(initial_msg);

        *connected.lock().unwrap() = true;
        push_event(
            &events,
            NetEvent::Connected {
                is_host_server,
                share_addr,
                local_port,
                auto_start_match,
            },
        );

        let events_loop = Arc::clone(&events);
        let latest_snap_loop = Arc::clone(&latest_snapshot);
        let connected_loop = Arc::clone(&connected);

        let net_task = tokio::spawn(async move {
            let mut outbox = ReliableOutbox::new();
            let mut deduper = ReliableDeduper::new();
            let mut recv_buf = vec![0u8; MAX_UDP_PACKET_SIZE];
            let started_at = Instant::now();
            let mut last_recv = Instant::now();
            let mut last_sent_fire = false;
            let mut last_snap_round: u32 = 0;
            let mut last_snap_tick: u64 = 0;

            let mut retransmit_tick = tokio::time::interval(Duration::from_millis(40));
            retransmit_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

            let mut heartbeat_tick =
                tokio::time::interval(Duration::from_millis(UDP_HEARTBEAT_INTERVAL_MS));
            heartbeat_tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

            let disconnect_reason: String;

            loop {
                tokio::select! {
                    maybe_msg = rx.recv() => {
                        let Some(msg) = maybe_msg else {
                            disconnect_reason = "Bağlantı kapatıldı.".to_string();
                            break;
                        };

                        let is_fire_release = matches!(
                            &msg,
                            ClientMessage::Input { input } if !input.fire && last_sent_fire
                        );
                        if let ClientMessage::Input { input } = &msg {
                            last_sent_fire = input.fire;
                        }

                        if is_reliable_client_message(&msg) || is_fire_release {
                            if let Ok((_seq, bytes)) = outbox.enqueue(&msg) {
                                let _ = socket.send(&bytes).await;
                            }
                            if matches!(msg, ClientMessage::LeaveRoom) {
                                disconnect_reason = "Odadan ayrıldınız.".to_string();
                                break;
                            }
                        } else if let Ok(bytes) = encode_packet(&UdpPacket::Unreliable { payload: msg }) {
                            let _ = socket.send(&bytes).await;
                        }
                    }

                    recv_res = socket.recv(&mut recv_buf) => {
                        match recv_res {
                            Ok(n) if n > 0 => {
                                last_recv = Instant::now();
                                match decode_packet::<ServerMessage>(&recv_buf[..n]) {
                                    Ok(UdpPacket::Reliable { seq, payload }) => {
                                        let ack = encode_ack(seq);
                                        let _ = socket.send(&ack).await;
                                        if deduper.accept(seq) {
                                            dispatch_server_message(
                                                payload,
                                                &events_loop,
                                                &latest_snap_loop,
                                                &mut last_snap_round,
                                                &mut last_snap_tick,
                                            );
                                        }
                                    }
                                    Ok(UdpPacket::Unreliable { payload }) => {
                                        dispatch_server_message(
                                            payload,
                                            &events_loop,
                                            &latest_snap_loop,
                                            &mut last_snap_round,
                                            &mut last_snap_tick,
                                        );
                                    }
                                    Ok(UdpPacket::Ack { seq }) => {
                                        outbox.ack(seq);
                                    }
                                    Ok(UdpPacket::Ping { ts_ms }) => {
                                        let pong = encode_pong(ts_ms);
                                        let _ = socket.send(&pong).await;
                                    }
                                    Ok(UdpPacket::Pong { .. }) => {}
                                    Err(_) => {}
                                }
                            }
                            Ok(_) => {}
                            Err(err) => {
                                // Windows WSAECONNRESET (10054) can arrive on ICMP port unreachable
                                if err.raw_os_error() == Some(10054) {
                                    disconnect_reason = "Sunucu UDP portuna ulaşılamadı (sunucu kapalı veya port yanlış).".to_string();
                                    break;
                                }
                            }
                        }
                    }

                    _ = retransmit_tick.tick() => {
                        let now = Instant::now();
                        for bytes in outbox.due_retransmits(now) {
                            let _ = socket.send(&bytes).await;
                        }
                    }

                    _ = heartbeat_tick.tick() => {
                        if last_recv.elapsed() >= Duration::from_secs(UDP_TIMEOUT_SECS) {
                            disconnect_reason = "UDP sunucu zaman aşımı (10s yanıt alınamadı).".to_string();
                            break;
                        }
                        let ts_ms = started_at.elapsed().as_millis() as u64;
                        let ping = encode_ping(ts_ms);
                        let _ = socket.send(&ping).await;
                    }
                }
            }

            outbox.clear();
            *connected_loop.lock().unwrap() = false;
            push_event(&events_loop, NetEvent::Disconnected(disconnect_reason));
        });

        let mut guard = session_slot.lock().unwrap();
        if let Some(mut old) = guard.take() {
            old.net_task.abort();
            if let Some(mut srv) = old.embedded_server.take() {
                srv.shutdown();
            }
        }
        *guard = Some(ActiveSession {
            tx,
            net_task,
            embedded_server,
        });
    }

    #[allow(clippy::too_many_arguments)]
    async fn connect_and_run_ws(
        ws_url: String,
        initial_msg: ClientMessage,
        mut embedded_server: Option<ServerHandle>,
        auto_start_match: bool,
        events: Arc<Mutex<VecDeque<NetEvent>>>,
        latest_snapshot: Arc<Mutex<Option<(WorldSnapshot, Instant)>>>,
        session_slot: Arc<Mutex<Option<ActiveSession>>>,
        connected: Arc<Mutex<bool>>,
    ) {
        let ws_stream = match connect_ws_nodelay(&ws_url).await {
            Ok(stream) => stream,
            Err(err) => {
                if let Some(mut srv) = embedded_server.take() {
                    srv.shutdown();
                }
                push_event(
                    &events,
                    NetEvent::Error(format!("Sunucuya bağlanılamadı ({ws_url}): {err}")),
                );
                return;
            }
        };

        let is_host_server = embedded_server.is_some();
        let share_addr = embedded_server.as_ref().map(|s| s.share_addr());
        let local_port = embedded_server.as_ref().map(|s| s.local_addr().port());

        let (mut ws_sink, mut ws_source) = ws_stream.split();
        let (tx, mut rx) = mpsc::unbounded_channel::<ClientMessage>();

        let _ = tx.send(initial_msg);

        *connected.lock().unwrap() = true;
        push_event(
            &events,
            NetEvent::Connected {
                is_host_server,
                share_addr,
                local_port,
                auto_start_match,
            },
        );

        let events_loop = Arc::clone(&events);
        let latest_snap_loop = Arc::clone(&latest_snapshot);
        let connected_loop = Arc::clone(&connected);

        let net_task = tokio::spawn(async move {
            let writer = tokio::spawn(async move {
                while let Some(msg) = rx.recv().await {
                    match serde_json::to_string(&msg) {
                        Ok(text) => {
                            if ws_sink.send(Message::Text(text)).await.is_err() {
                                break;
                            }
                        }
                        Err(_) => continue,
                    }
                }
                let _ = ws_sink.close().await;
            });

            let mut last_snap_round: u32 = 0;
            let mut last_snap_tick: u64 = 0;
            let mut disconnect_reason = "Sunucu bağlantısı kapandı.".to_string();
            while let Some(frame) = ws_source.next().await {
                match frame {
                    Ok(Message::Text(text)) => {
                        match serde_json::from_str::<ServerMessage>(&text) {
                            Ok(server_msg) => {
                                dispatch_server_message(
                                    server_msg,
                                    &events_loop,
                                    &latest_snap_loop,
                                    &mut last_snap_round,
                                    &mut last_snap_tick,
                                );
                            }
                            Err(err) => {
                                push_event(
                                    &events_loop,
                                    NetEvent::Error(format!("Protokol ayrıştırma hatası: {err}")),
                                );
                            }
                        }
                    }
                    Ok(Message::Close(_)) => {
                        disconnect_reason = "Sunucu bağlantıyı sonlandırdı.".to_string();
                        break;
                    }
                    Ok(_) => {}
                    Err(err) => {
                        disconnect_reason = format!("Bağlantı kesildi: {err}");
                        break;
                    }
                }
            }

            writer.abort();
            *connected_loop.lock().unwrap() = false;
            push_event(&events_loop, NetEvent::Disconnected(disconnect_reason));
        });

        let mut guard = session_slot.lock().unwrap();
        if let Some(mut old) = guard.take() {
            old.net_task.abort();
            if let Some(mut srv) = old.embedded_server.take() {
                srv.shutdown();
            }
        }
        *guard = Some(ActiveSession {
            tx,
            net_task,
            embedded_server,
        });
    }
}

impl Drop for NetClient {
    fn drop(&mut self) {
        self.disconnect();
    }
}

fn dispatch_server_message(
    msg: ServerMessage,
    events: &Arc<Mutex<VecDeque<NetEvent>>>,
    latest_snapshot: &Arc<Mutex<Option<(WorldSnapshot, Instant)>>>,
    last_snap_round: &mut u32,
    last_snap_tick: &mut u64,
) {
    match msg {
        ServerMessage::Snapshot { snapshot } => {
            // Guard against out-of-order UDP datagrams
            if snapshot.round == *last_snap_round && snapshot.tick < *last_snap_tick {
                return;
            }
            *last_snap_round = snapshot.round;
            *last_snap_tick = snapshot.tick;
            if let Ok(mut slot) = latest_snapshot.lock() {
                *slot = Some((snapshot, Instant::now()));
            }
        }
        ServerMessage::MatchStarted {
            arena,
            lobby,
            snapshot,
        } => {
            *last_snap_round = snapshot.round;
            *last_snap_tick = snapshot.tick;
            push_event(
                events,
                NetEvent::ServerMsg(ServerMessage::MatchStarted {
                    arena,
                    lobby,
                    snapshot,
                }),
            );
        }
        other => {
            push_event(events, NetEvent::ServerMsg(other));
        }
    }
}

/// Connect raw TCP socket with `TCP_NODELAY = true` before performing the WebSocket
/// handshake (eliminates Windows Nagle + Delayed ACK 40-200ms stutter!).
async fn connect_ws_nodelay(
    ws_url: &str,
) -> anyhow::Result<tokio_tungstenite::WebSocketStream<TcpStream>> {
    let host_port = extract_host_port(ws_url)?;
    let tcp = TcpStream::connect(&host_port).await?;
    let _ = tcp.set_nodelay(true);
    let (ws_stream, _) = tokio_tungstenite::client_async(ws_url, tcp).await?;
    Ok(ws_stream)
}

fn extract_host_port(raw_url: &str) -> anyhow::Result<String> {
    let stripped = raw_url
        .trim()
        .strip_prefix("udp://")
        .or_else(|| raw_url.trim().strip_prefix("ws://"))
        .or_else(|| raw_url.trim().strip_prefix("wss://"))
        .unwrap_or(raw_url.trim());
    let authority = stripped.split('/').next().unwrap_or(stripped).trim();
    if authority.is_empty() {
        anyhow::bail!("Geçersiz sunucu adresi: {raw_url}");
    }
    if authority.starts_with('[') {
        if authority.contains("]:") {
            Ok(authority.to_string())
        } else {
            Ok(format!("{authority}:7777"))
        }
    } else if authority.contains(':') {
        Ok(authority.to_string())
    } else {
        Ok(format!("{authority}:7777"))
    }
}

fn normalize_udp_host_port(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "127.0.0.1:7777".to_string();
    }
    extract_host_port(trimmed).unwrap_or_else(|_| "127.0.0.1:7777".to_string())
}

fn push_event(events: &Arc<Mutex<VecDeque<NetEvent>>>, event: NetEvent) {
    if let Ok(mut q) = events.lock() {
        q.push_back(event);
    }
}

fn normalize_ws_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "ws://127.0.0.1:7777".to_string();
    }
    let clean = trimmed.strip_prefix("udp://").unwrap_or(trimmed);
    if clean.starts_with("ws://") || clean.starts_with("wss://") {
        clean.to_string()
    } else if clean.contains(':') {
        format!("ws://{clean}")
    } else {
        format!("ws://{clean}:7777")
    }
}
