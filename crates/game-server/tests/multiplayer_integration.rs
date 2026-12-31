use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use game_core::protocol::{
    ClientMessage, CombatEvent, Difficulty, GameMode, PlayerInput, RoomConfig, ServerMessage, Team,
};
use tokio::net::TcpStream;
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

type WsClient = WebSocketStream<MaybeTlsStream<TcpStream>>;

async fn connect_ws(url: &str) -> WsClient {
    let (ws, _) = tokio_tungstenite::connect_async(url)
        .await
        .expect("WebSocket connect failed");
    ws
}

async fn send_msg(ws: &mut WsClient, msg: &ClientMessage) {
    let text = serde_json::to_string(msg).expect("serialize ClientMessage");
    ws.send(Message::Text(text))
        .await
        .expect("send WebSocket text frame");
}

async fn recv_msg(ws: &mut WsClient) -> ServerMessage {
    let fut = async {
        while let Some(frame) = ws.next().await {
            let msg = frame.expect("WebSocket frame error");
            if let Message::Text(txt) = msg {
                return serde_json::from_str::<ServerMessage>(&txt)
                    .expect("deserialize ServerMessage");
            }
        }
        panic!("WebSocket closed unexpectedly before receiving ServerMessage");
    };
    timeout(Duration::from_secs(3), fut)
        .await
        .expect("timed out waiting for ServerMessage")
}

async fn recv_until<F, T>(ws: &mut WsClient, mut pred: F) -> T
where
    F: FnMut(ServerMessage) -> Option<T>,
{
    let fut = async {
        loop {
            let msg = recv_msg(ws).await;
            if let Some(val) = pred(msg) {
                return val;
            }
        }
    };
    timeout(Duration::from_secs(4), fut)
        .await
        .expect("timed out waiting for expected ServerMessage")
}

#[tokio::test]
async fn room_creation_join_mode_switching_and_2v2_teams() {
    let handle = game_server::start_server("127.0.0.1:0")
        .await
        .expect("start_server");
    let url = handle.local_ws_url();

    let mut host = connect_ws(&url).await;
    let mut guest = connect_ws(&url).await;

    // 1. Host creates 1v1 room
    send_msg(
        &mut host,
        &ClientMessage::CreateRoom {
            player_name: "Ali".to_string(),
            config: RoomConfig::for_mode(GameMode::OneVsOne),
            tank_model: Default::default(),
        },
    )
    .await;

    let (room_code, host_id, lobby) = match recv_msg(&mut host).await {
        ServerMessage::RoomJoined {
            room_code,
            player_id,
            lobby,
        } => (room_code, player_id, lobby),
        other => panic!("expected RoomJoined, got {other:?}"),
    };

    assert_eq!(room_code.len(), 6);
    assert_eq!(lobby.host_id, host_id);
    assert_eq!(lobby.players.len(), 1);
    assert_eq!(lobby.players[0].team, Team::Blue);

    // 2. Invalid room code returns error cleanly
    send_msg(
        &mut guest,
        &ClientMessage::JoinRoom {
            room_code: "NOPE99".to_string(),
            player_name: "Veli".to_string(),
            tank_model: Default::default(),
        },
    )
    .await;
    match recv_msg(&mut guest).await {
        ServerMessage::Error { code, .. } => assert_eq!(code, "room_not_found"),
        other => panic!("expected Error(room_not_found), got {other:?}"),
    }

    // 3. Guest joins with lowercase room code (case-insensitive)
    send_msg(
        &mut guest,
        &ClientMessage::JoinRoom {
            room_code: room_code.to_lowercase(),
            player_name: "Veli".to_string(),
            tank_model: Default::default(),
        },
    )
    .await;

    let (guest_id, guest_lobby) = match recv_msg(&mut guest).await {
        ServerMessage::RoomJoined {
            player_id, lobby, ..
        } => (player_id, lobby),
        other => panic!("expected guest RoomJoined, got {other:?}"),
    };
    assert_eq!(guest_lobby.players.len(), 2);
    assert_eq!(
        guest_lobby
            .players
            .iter()
            .find(|p| p.id == guest_id)
            .unwrap()
            .team,
        Team::Red
    );

    // Host receives immediate LobbyUpdate
    let host_update = match recv_msg(&mut host).await {
        ServerMessage::LobbyUpdate { lobby } => lobby,
        other => panic!("expected LobbyUpdate on host, got {other:?}"),
    };
    assert_eq!(host_update.players.len(), 2);

    // 4. Host switches mode to 2v2; guest switches to Blue team (both on Blue vs 2 bots)
    send_msg(
        &mut host,
        &ClientMessage::SetMode {
            mode: GameMode::TwoVsTwo,
        },
    )
    .await;
    let host_2v2 = recv_until(&mut host, |m| match m {
        ServerMessage::LobbyUpdate { lobby } if lobby.config.mode == GameMode::TwoVsTwo => {
            Some(lobby)
        }
        _ => None,
    })
    .await;
    assert_eq!(host_2v2.config.max_players, 4);

    let _guest_2v2 = recv_until(&mut guest, |m| match m {
        ServerMessage::LobbyUpdate { lobby } if lobby.config.mode == GameMode::TwoVsTwo => {
            Some(lobby)
        }
        _ => None,
    })
    .await;

    send_msg(&mut guest, &ClientMessage::SetTeam { team: Team::Blue }).await;
    let guest_blue = recv_until(&mut host, |m| match m {
        ServerMessage::LobbyUpdate { lobby } => lobby
            .players
            .iter()
            .find(|p| p.id == guest_id && p.team == Team::Blue)
            .map(|_| lobby.clone()),
        _ => None,
    })
    .await;
    assert_eq!(
        guest_blue
            .players
            .iter()
            .filter(|p| p.team == Team::Blue)
            .count(),
        2
    );

    // 5. Guest marks ready
    send_msg(&mut guest, &ClientMessage::SetReady { ready: true }).await;
    let ready_lobby = recv_until(&mut host, |m| match m {
        ServerMessage::LobbyUpdate { lobby } => lobby
            .players
            .iter()
            .find(|p| p.id == guest_id && p.ready)
            .map(|_| lobby.clone()),
        _ => None,
    })
    .await;
    assert!(ready_lobby.players.iter().find(|p| p.id == guest_id).unwrap().ready);

    // 6. Start 2v2 match -> bot_fill adds 2 Red bots (total 4 tanks)
    send_msg(&mut host, &ClientMessage::StartMatch).await;
    let (arena, start_snap) = recv_until(&mut host, |m| match m {
        ServerMessage::MatchStarted {
            arena, snapshot, ..
        } => Some((arena, snapshot)),
        _ => None,
    })
    .await;

    assert_eq!(arena.mode, GameMode::TwoVsTwo);
    assert_eq!(start_snap.tanks.len(), 4);
    assert_eq!(
        start_snap.tanks.iter().filter(|t| t.team == Team::Blue).count(),
        2
    );
    assert_eq!(
        start_snap.tanks.iter().filter(|t| t.team == Team::Red).count(),
        2
    );
    assert_eq!(start_snap.tanks.iter().filter(|t| t.is_bot).count(), 2);

    // 7. Return to lobby and switch to Free-For-All
    send_msg(&mut host, &ClientMessage::ReturnToLobby).await;
    let back_lobby = recv_until(&mut host, |m| match m {
        ServerMessage::LobbyUpdate { lobby } if !lobby.in_match => Some(lobby),
        _ => None,
    })
    .await;
    assert_eq!(back_lobby.players.len(), 2);

    send_msg(
        &mut host,
        &ClientMessage::SetMode {
            mode: GameMode::FreeForAll,
        },
    )
    .await;
    let ffa_lobby = recv_until(&mut host, |m| match m {
        ServerMessage::LobbyUpdate { lobby } if lobby.config.mode == GameMode::FreeForAll => {
            Some(lobby)
        }
        _ => None,
    })
    .await;
    assert_eq!(ffa_lobby.config.max_players, 6);
    assert_eq!(ffa_lobby.players[0].team, Team::Free(0));
    assert_eq!(ffa_lobby.players[1].team, Team::Free(1));

    // Start FFA -> 2 humans + 4 bots = 6 tanks
    send_msg(&mut host, &ClientMessage::StartMatch).await;
    let ffa_snap = recv_until(&mut host, |m| match m {
        ServerMessage::MatchStarted { snapshot, .. } => Some(snapshot),
        _ => None,
    })
    .await;
    assert_eq!(ffa_snap.mode, GameMode::FreeForAll);
    assert_eq!(ffa_snap.tanks.len(), 6);
    assert_eq!(ffa_snap.tanks.iter().filter(|t| t.is_bot).count(), 4);

    handle.wait_shutdown().await;
}

#[tokio::test]
async fn input_drives_authoritative_snapshot_and_fired_event() {
    let handle = game_server::start_server("127.0.0.1:0")
        .await
        .expect("start_server");
    let url = handle.local_ws_url();

    let mut host = connect_ws(&url).await;
    let mut cfg = RoomConfig::for_mode(GameMode::OneVsOne);
    cfg.bot_fill = true;
    cfg.difficulty = Difficulty::Easy;

    send_msg(
        &mut host,
        &ClientMessage::CreateRoom {
            player_name: "Nişancı".to_string(),
            config: cfg,
            tank_model: Default::default(),
        },
    )
    .await;

    let host_id = match recv_msg(&mut host).await {
        ServerMessage::RoomJoined { player_id, .. } => player_id,
        other => panic!("expected RoomJoined, got {other:?}"),
    };

    send_msg(&mut host, &ClientMessage::StartMatch).await;
    let initial_snap = recv_until(&mut host, |m| match m {
        ServerMessage::MatchStarted { snapshot, .. } => Some(snapshot),
        _ => None,
    })
    .await;

    let start_x = initial_snap
        .tanks
        .iter()
        .find(|t| t.id == host_id)
        .unwrap()
        .x;

    // Wait briefly for initial 0.4s spawn reload to clear, while driving forward & firing
    send_msg(
        &mut host,
        &ClientMessage::Input {
            input: PlayerInput {
                seq: 1,
                throttle: 1.0,
                steer: 0.0,
                aim_x: start_x + 400.0,
                aim_y: 550.0,
                fire: true,
                fire_atgm: false,
                use_item: false,
            },
        },
    )
    .await;

    let mut saw_moved = false;
    let mut saw_fired = false;

    let check = async {
        while !(saw_moved && saw_fired) {
            match recv_msg(&mut host).await {
                ServerMessage::Snapshot { snapshot } => {
                    if let Some(me) = snapshot.tanks.iter().find(|t| t.id == host_id) {
                        if me.x > start_x + 8.0 {
                            saw_moved = true;
                        }
                    }
                }
                ServerMessage::Events { events, .. } => {
                    for ev in events {
                        if let CombatEvent::Fired { tank_id, .. } = ev {
                            if tank_id == host_id {
                                saw_fired = true;
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    };

    timeout(Duration::from_secs(3), check)
        .await
        .expect("expected tank movement in Snapshot and Fired combat event");

    assert!(saw_moved);
    assert!(saw_fired);

    handle.wait_shutdown().await;
}

#[tokio::test]
async fn mid_match_disconnect_converts_player_to_bot_and_migrates_host() {
    let handle = game_server::start_server("127.0.0.1:0")
        .await
        .expect("start_server");
    let url = handle.local_ws_url();

    let mut host = connect_ws(&url).await;
    let mut guest = connect_ws(&url).await;

    send_msg(
        &mut host,
        &ClientMessage::CreateRoom {
            player_name: "HostTank".to_string(),
            config: RoomConfig::for_mode(GameMode::OneVsOne),
            tank_model: Default::default(),
        },
    )
    .await;

    let (room_code, host_id) = match recv_msg(&mut host).await {
        ServerMessage::RoomJoined {
            room_code,
            player_id,
            ..
        } => (room_code, player_id),
        other => panic!("expected RoomJoined, got {other:?}"),
    };

    send_msg(
        &mut guest,
        &ClientMessage::JoinRoom {
            room_code,
            player_name: "GuestTank".to_string(),
            tank_model: Default::default(),
        },
    )
    .await;

    let guest_id = match recv_msg(&mut guest).await {
        ServerMessage::RoomJoined { player_id, .. } => player_id,
        other => panic!("expected guest RoomJoined, got {other:?}"),
    };

    send_msg(&mut host, &ClientMessage::StartMatch).await;
    let _ = recv_until(&mut guest, |m| match m {
        ServerMessage::MatchStarted { snapshot, .. } => Some(snapshot),
        _ => None,
    })
    .await;

    // Host abruptly drops connection mid-match
    let _ = host.close(None).await;
    drop(host);

    // Guest should become the new host and see host's tank converted to bot in snapshots
    let migrated_lobby = recv_until(&mut guest, |m| match m {
        ServerMessage::LobbyUpdate { lobby } if lobby.host_id == guest_id => Some(lobby),
        _ => None,
    })
    .await;
    assert_eq!(migrated_lobby.host_id, guest_id);

    let bot_takeover_snap = recv_until(&mut guest, |m| match m {
        ServerMessage::Snapshot { snapshot } => {
            let old_host_is_bot = snapshot
                .tanks
                .iter()
                .find(|t| t.id == host_id)
                .map(|t| t.is_bot)
                .unwrap_or(false);
            if old_host_is_bot {
                Some(snapshot)
            } else {
                None
            }
        }
        _ => None,
    })
    .await;
    assert!(bot_takeover_snap
        .tanks
        .iter()
        .find(|t| t.id == host_id)
        .unwrap()
        .is_bot);

    // New host (guest) can cleanly return the room to lobby
    send_msg(&mut guest, &ClientMessage::ReturnToLobby).await;
    let returned = recv_until(&mut guest, |m| match m {
        ServerMessage::LobbyUpdate { lobby } if !lobby.in_match => Some(lobby),
        _ => None,
    })
    .await;
    assert_eq!(returned.players.len(), 1);
    assert_eq!(returned.players[0].id, guest_id);
    assert!(returned.players[0].is_host);

    handle.wait_shutdown().await;
}

#[tokio::test]
async fn host_permissions_bot_fill_off_and_leave_room() {
    let handle = game_server::start_server("127.0.0.1:0")
        .await
        .expect("start_server");
    let url = handle.local_ws_url();

    let mut host = connect_ws(&url).await;
    let mut guest = connect_ws(&url).await;

    let mut cfg = RoomConfig::for_mode(GameMode::OneVsOne);
    cfg.bot_fill = false;

    send_msg(
        &mut host,
        &ClientMessage::CreateRoom {
            player_name: "Host".to_string(),
            config: cfg,
            tank_model: Default::default(),
        },
    )
    .await;

    let room_code = match recv_msg(&mut host).await {
        ServerMessage::RoomJoined { room_code, .. } => room_code,
        other => panic!("expected RoomJoined, got {other:?}"),
    };

    // With bot_fill = false and only 1 player, StartMatch must fail with not_enough_players
    send_msg(&mut host, &ClientMessage::StartMatch).await;
    match recv_msg(&mut host).await {
        ServerMessage::Error { code, .. } => assert_eq!(code, "not_enough_players"),
        other => panic!("expected Error(not_enough_players), got {other:?}"),
    }

    // Guest joins
    send_msg(
        &mut guest,
        &ClientMessage::JoinRoom {
            room_code,
            player_name: "Guest".to_string(),
            tank_model: Default::default(),
        },
    )
    .await;
    let _ = recv_msg(&mut guest).await; // RoomJoined
    let _ = recv_msg(&mut host).await; // LobbyUpdate

    // Non-host cannot switch mode or start match
    send_msg(
        &mut guest,
        &ClientMessage::SetMode {
            mode: GameMode::FreeForAll,
        },
    )
    .await;
    match recv_msg(&mut guest).await {
        ServerMessage::Error { code, .. } => assert_eq!(code, "not_host"),
        other => panic!("expected Error(not_host), got {other:?}"),
    }

    // Guest leaves room cleanly; host receives LobbyUpdate with 1 player
    send_msg(&mut guest, &ClientMessage::LeaveRoom).await;
    let after_leave = recv_until(&mut host, |m| match m {
        ServerMessage::LobbyUpdate { lobby } if lobby.players.len() == 1 => Some(lobby),
        _ => None,
    })
    .await;
    assert_eq!(after_leave.players.len(), 1);

    handle.wait_shutdown().await;
}

#[tokio::test]
async fn snapshots_stream_at_60hz_every_sim_tick() {
    let handle = game_server::start_server("127.0.0.1:0")
        .await
        .expect("start_server");
    let url = handle.local_ws_url();

    let mut host = connect_ws(&url).await;
    send_msg(
        &mut host,
        &ClientMessage::CreateRoom {
            player_name: "Hızlı".to_string(),
            config: RoomConfig::for_mode(GameMode::OneVsOne),
            tank_model: Default::default(),
        },
    )
    .await;
    let _ = recv_msg(&mut host).await; // RoomJoined

    send_msg(&mut host, &ClientMessage::StartMatch).await;
    let _ = recv_until(&mut host, |m| match m {
        ServerMessage::MatchStarted { snapshot, .. } => Some(snapshot),
        _ => None,
    })
    .await;

    let mut ticks = Vec::with_capacity(12);
    while ticks.len() < 12 {
        if let ServerMessage::Snapshot { snapshot } = recv_msg(&mut host).await {
            ticks.push(snapshot.tick);
        }
    }

    // With 60Hz snapshots (SNAPSHOT_INTERVAL_TICKS == 1), fast localhost clients should observe
    // strictly increasing ticks with consecutive delta == 1 (no 30Hz every-other-tick skipping).
    assert!(ticks.windows(2).all(|w| w[1] > w[0]));
    let consecutive_single_ticks = ticks.windows(2).filter(|w| w[1] - w[0] == 1).count();
    assert!(
        consecutive_single_ticks >= 6,
        "expected 60Hz per-tick snapshots, got ticks={ticks:?}"
    );

    handle.wait_shutdown().await;
}

#[tokio::test]
async fn fire_latch_fires_once_and_never_sticks_after_release() {
    let handle = game_server::start_server("127.0.0.1:0")
        .await
        .expect("start_server");
    let url = handle.local_ws_url();

    let mut host = connect_ws(&url).await;
    let mut cfg = RoomConfig::for_mode(GameMode::OneVsOne);
    cfg.bot_fill = true;
    cfg.difficulty = Difficulty::Easy;

    send_msg(
        &mut host,
        &ClientMessage::CreateRoom {
            player_name: "TekAtış".to_string(),
            config: cfg,
            tank_model: Default::default(),
        },
    )
    .await;

    let host_id = match recv_msg(&mut host).await {
        ServerMessage::RoomJoined { player_id, .. } => player_id,
        other => panic!("expected RoomJoined, got {other:?}"),
    };

    send_msg(&mut host, &ClientMessage::StartMatch).await;
    let _ = recv_until(&mut host, |m| match m {
        ServerMessage::MatchStarted { snapshot, .. } => Some(snapshot),
        _ => None,
    })
    .await;

    // Wait for initial 0.4s spawn reload timer to reach 0.0 so a single click fires immediately.
    let _ = recv_until(&mut host, |m| match m {
        ServerMessage::Snapshot { snapshot } => snapshot
            .tanks
            .iter()
            .find(|t| t.id == host_id && t.reload_timer <= 0.0)
            .map(|_| ()),
        _ => None,
    })
    .await;

    // Simulate a quick tap: fire: true immediately followed by fire: false (even with reset seq).
    send_msg(
        &mut host,
        &ClientMessage::Input {
            input: PlayerInput {
                seq: 10,
                throttle: 0.0,
                steer: 0.0,
                aim_x: 900.0,
                aim_y: 550.0,
                fire: true,
                fire_atgm: false,
                use_item: false,
            },
        },
    )
    .await;
    send_msg(
        &mut host,
        &ClientMessage::Input {
            input: PlayerInput {
                seq: 1, // deliberately lower seq to verify ordered TCP release is never ignored
                throttle: 0.0,
                steer: 0.0,
                aim_x: 900.0,
                aim_y: 550.0,
                fire: false,
                fire_atgm: false,
                use_item: false,
            },
        },
    )
    .await;

    // Confirm the single tap fired once, then wait past the full 2.2s reload + margin (2.6s)
    // and verify the tank does NOT fire a second time.
    let mut fired_count = 0u32;
    let mut shot_time: Option<f32> = None;
    let mut observed_reloaded_after_shot = false;
    let mut final_shots_fired = 0u32;

    let observe = async {
        loop {
            match recv_msg(&mut host).await {
                ServerMessage::Events { events, .. } => {
                    for ev in events {
                        if let CombatEvent::Fired { tank_id, .. } = ev {
                            if tank_id == host_id {
                                fired_count += 1;
                            }
                        }
                    }
                }
                ServerMessage::Snapshot { snapshot } => {
                    if let Some(me) = snapshot.tanks.iter().find(|t| t.id == host_id) {
                        final_shots_fired = me.stats.shots_fired;
                        if me.stats.shots_fired >= 1 && shot_time.is_none() {
                            shot_time = Some(snapshot.time);
                        }
                        if let Some(t0) = shot_time {
                            // Wait past full reload (+0.5s buffer) so any stuck fire would trigger.
                            let reload_window = game_core::config::TANK_SPEC.reload_secs + 0.5;
                            if snapshot.time >= t0 + reload_window {
                                observed_reloaded_after_shot = me.reload_timer <= 0.0;
                                break;
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    };

    timeout(Duration::from_secs(6), observe)
        .await
        .expect("timed out waiting for reload window after single shot");

    assert_eq!(
        fired_count, 1,
        "expected exactly 1 Fired event after single tap + release"
    );
    assert_eq!(
        final_shots_fired, 1,
        "expected shots_fired == 1 after reload finished (fire must not stick)"
    );
    assert!(
        observed_reloaded_after_shot,
        "expected gun to be reloaded and idle without auto-refiring"
    );

    handle.wait_shutdown().await;
}

struct TestUdpClient {
    sock: tokio::net::UdpSocket,
    server: std::net::SocketAddr,
    outbox: game_server::udp::ReliableOutbox,
    deduper: game_server::udp::ReliableDeduper,
    buf: Vec<u8>,
}

impl TestUdpClient {
    async fn connect(server: std::net::SocketAddr) -> Self {
        let sock = tokio::net::UdpSocket::bind("127.0.0.1:0")
            .await
            .expect("bind test UDP client");
        Self {
            sock,
            server,
            outbox: game_server::udp::ReliableOutbox::new(),
            deduper: game_server::udp::ReliableDeduper::new(),
            buf: vec![0u8; game_server::udp::MAX_UDP_PACKET_SIZE],
        }
    }

    async fn send_reliable(&mut self, msg: &ClientMessage) {
        let (_seq, bytes) = self.outbox.enqueue(msg).expect("encode reliable UDP");
        self.sock
            .send_to(&bytes, self.server)
            .await
            .expect("send reliable UDP");
    }

    async fn send_unreliable(&mut self, msg: &ClientMessage) {
        let bytes = game_server::udp::encode_packet(&game_server::udp::UdpPacket::Unreliable {
            payload: msg,
        })
        .expect("encode unreliable UDP");
        self.sock
            .send_to(&bytes, self.server)
            .await
            .expect("send unreliable UDP");
    }

    async fn send_ping(&self, ts_ms: u64) {
        let bytes = game_server::udp::encode_ping(ts_ms);
        self.sock
            .send_to(&bytes, self.server)
            .await
            .expect("send UDP ping");
    }

    async fn recv_msg(&mut self) -> ServerMessage {
        timeout(Duration::from_secs(3), async {
            loop {
                let (n, _) = self
                    .sock
                    .recv_from(&mut self.buf)
                    .await
                    .expect("recv UDP datagram");
                let pkt = game_server::udp::decode_packet::<ServerMessage>(&self.buf[..n])
                    .expect("decode ServerMessage UDP packet");
                match pkt {
                    game_server::udp::UdpPacket::Reliable { seq, payload } => {
                        let _ = self
                            .sock
                            .send_to(&game_server::udp::encode_ack(seq), self.server)
                            .await;
                        if self.deduper.accept(seq) {
                            return payload;
                        }
                    }
                    game_server::udp::UdpPacket::Unreliable { payload } => {
                        return payload;
                    }
                    game_server::udp::UdpPacket::Ack { seq } => {
                        self.outbox.ack(seq);
                    }
                    game_server::udp::UdpPacket::Ping { ts_ms } => {
                        let _ = self
                            .sock
                            .send_to(&game_server::udp::encode_pong(ts_ms), self.server)
                            .await;
                    }
                    game_server::udp::UdpPacket::Pong { .. } => {}
                }
            }
        })
        .await
        .expect("timed out waiting for UDP ServerMessage")
    }

    async fn recv_until<F, T>(&mut self, mut pred: F) -> T
    where
        F: FnMut(ServerMessage) -> Option<T>,
    {
        timeout(Duration::from_secs(4), async {
            loop {
                let msg = self.recv_msg().await;
                if let Some(val) = pred(msg) {
                    return val;
                }
            }
        })
        .await
        .expect("timed out waiting for expected UDP ServerMessage")
    }
}

#[tokio::test]
async fn udp_two_clients_room_match_60hz_snapshots_fired_and_leave() {
    let handle = game_server::start_server("127.0.0.1:0")
        .await
        .expect("start_server");
    let server_addr = handle.local_addr();

    let mut host = TestUdpClient::connect(server_addr).await;
    let mut guest = TestUdpClient::connect(server_addr).await;

    // 0. Verify Ping -> Pong works on the UDP socket
    host.send_ping(4242).await;
    let pong_ts = timeout(Duration::from_secs(2), async {
        let mut buf = vec![0u8; game_server::udp::MAX_UDP_PACKET_SIZE];
        let (n, _) = host.sock.recv_from(&mut buf).await.unwrap();
        match game_server::udp::decode_packet::<ServerMessage>(&buf[..n]).unwrap() {
            game_server::udp::UdpPacket::Pong { ts_ms } => ts_ms,
            other => panic!("expected Pong, got {other:?}"),
        }
    })
    .await
    .expect("UDP Pong");
    assert_eq!(pong_ts, 4242);

    // 1. Host creates 1v1 room over UDP
    host.send_reliable(&ClientMessage::CreateRoom {
        player_name: "UdpHost".to_string(),
        config: RoomConfig::for_mode(GameMode::OneVsOne),
            tank_model: Default::default(),
    })
    .await;

    let (room_code, host_id) = match host.recv_msg().await {
        ServerMessage::RoomJoined {
            room_code,
            player_id,
            ..
        } => (room_code, player_id),
        other => panic!("expected UDP RoomJoined, got {other:?}"),
    };

    // 2. Guest joins by room code over UDP
    guest
        .send_reliable(&ClientMessage::JoinRoom {
            room_code: room_code.clone(),
            player_name: "UdpGuest".to_string(),
            tank_model: Default::default(),
        })
        .await;

    let guest_id = match guest.recv_msg().await {
        ServerMessage::RoomJoined { player_id, .. } => player_id,
        other => panic!("expected guest UDP RoomJoined, got {other:?}"),
    };

    // Host receives LobbyUpdate with 2 players
    let lobby = host
        .recv_until(|m| match m {
            ServerMessage::LobbyUpdate { lobby } if lobby.players.len() == 2 => Some(lobby),
            _ => None,
        })
        .await;
    assert_eq!(lobby.players.len(), 2);

    // 3. Host starts match; both UDP clients receive MatchStarted
    host.send_reliable(&ClientMessage::StartMatch).await;
    let host_start = host
        .recv_until(|m| match m {
            ServerMessage::MatchStarted { snapshot, .. } => Some(snapshot),
            _ => None,
        })
        .await;
    let _guest_start = guest
        .recv_until(|m| match m {
            ServerMessage::MatchStarted { snapshot, .. } => Some(snapshot),
            _ => None,
        })
        .await;
    assert_eq!(host_start.tanks.len(), 2);
    let host_start_x = host_start
        .tanks
        .iter()
        .find(|t| t.id == host_id)
        .unwrap()
        .x;

    // 4. Send unreliable Input over UDP -> verify movement, 60Hz snapshots, and reliable Fired event
    host.send_unreliable(&ClientMessage::Input {
        input: PlayerInput {
            seq: 1,
            throttle: 1.0,
            steer: 0.0,
            aim_x: host_start_x + 400.0,
            aim_y: 550.0,
            fire: true,
            fire_atgm: false,
            use_item: false,
        },
    })
    .await;

    let mut saw_moved = false;
    let mut saw_fired = false;
    let mut snapshot_ticks = Vec::new();

    timeout(Duration::from_secs(3), async {
        while !(saw_moved && saw_fired && snapshot_ticks.len() >= 10) {
            match host.recv_msg().await {
                ServerMessage::Snapshot { snapshot } => {
                    snapshot_ticks.push(snapshot.tick);
                    if let Some(me) = snapshot.tanks.iter().find(|t| t.id == host_id) {
                        if me.x > host_start_x + 8.0 {
                            saw_moved = true;
                        }
                    }
                }
                ServerMessage::Events { events, .. } => {
                    for ev in events {
                        if let CombatEvent::Fired { tank_id, .. } = ev {
                            if tank_id == host_id {
                                saw_fired = true;
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    })
    .await
    .expect("expected UDP movement, 60Hz snapshots, and Fired event");

    assert!(saw_moved);
    assert!(saw_fired);
    let single_step_ticks = snapshot_ticks
        .windows(2)
        .filter(|w| w[1].saturating_sub(w[0]) == 1)
        .count();
    assert!(
        single_step_ticks >= 4,
        "expected 60Hz UDP snapshots, got ticks={snapshot_ticks:?}"
    );

    // 5. Clean mid-match LeaveRoom by host -> guest becomes host and host tank turns into bot
    host.send_reliable(&ClientMessage::LeaveRoom).await;

    let migrated = guest
        .recv_until(|m| match m {
            ServerMessage::LobbyUpdate { lobby } if lobby.host_id == guest_id => Some(lobby),
            _ => None,
        })
        .await;
    assert_eq!(migrated.host_id, guest_id);

    let bot_snap = guest
        .recv_until(|m| match m {
            ServerMessage::Snapshot { snapshot }
                if snapshot.tanks.iter().any(|t| t.id == host_id && t.is_bot) =>
            {
                Some(snapshot)
            }
            _ => None,
        })
        .await;
    assert!(bot_snap.tanks.iter().any(|t| t.id == host_id && t.is_bot));

    handle.wait_shutdown().await;
}

#[tokio::test]
async fn tcp_host_and_udp_guest_play_together_in_same_room() {
    let handle = game_server::start_server("127.0.0.1:0")
        .await
        .expect("start_server");
    let ws_url = handle.local_ws_url();
    let udp_addr = handle.local_addr();

    let mut tcp_host = connect_ws(&ws_url).await;
    let mut udp_guest = TestUdpClient::connect(udp_addr).await;

    send_msg(
        &mut tcp_host,
        &ClientMessage::CreateRoom {
            player_name: "LocalTcpHost".to_string(),
            config: RoomConfig::for_mode(GameMode::OneVsOne),
            tank_model: Default::default(),
        },
    )
    .await;

    let room_code = match recv_msg(&mut tcp_host).await {
        ServerMessage::RoomJoined { room_code, .. } => room_code,
        other => panic!("expected TCP RoomJoined, got {other:?}"),
    };

    udp_guest
        .send_reliable(&ClientMessage::JoinRoom {
            room_code,
            player_name: "RemoteUdpFriend".to_string(),
            tank_model: Default::default(),
        })
        .await;

    let _ = match udp_guest.recv_msg().await {
        ServerMessage::RoomJoined { lobby, .. } => {
            assert_eq!(lobby.players.len(), 2);
            lobby
        }
        other => panic!("expected UDP guest RoomJoined, got {other:?}"),
    };

    let host_lobby = recv_until(&mut tcp_host, |m| match m {
        ServerMessage::LobbyUpdate { lobby } if lobby.players.len() == 2 => Some(lobby),
        _ => None,
    })
    .await;
    assert_eq!(host_lobby.players.len(), 2);

    send_msg(&mut tcp_host, &ClientMessage::StartMatch).await;
    let _ = recv_until(&mut tcp_host, |m| match m {
        ServerMessage::MatchStarted { snapshot, .. } => Some(snapshot),
        _ => None,
    })
    .await;
    let udp_started = udp_guest
        .recv_until(|m| match m {
            ServerMessage::MatchStarted { snapshot, .. } => Some(snapshot),
            _ => None,
        })
        .await;
    assert_eq!(udp_started.tanks.len(), 2);

    handle.wait_shutdown().await;
}
