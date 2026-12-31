use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use game_core::config::FIXED_DT;
use game_core::engine::{GameSimulation, ParticipantSpec};
use game_core::protocol::{
    CombatEvent, GameMode, LobbyPlayer, LobbyState, MatchPhase, PlayerInput, RoomConfig,
    RoomListing, RoundSummary, ServerMessage, TankModel, Team,
};
use tokio::sync::{mpsc, oneshot, watch, RwLock};
use tokio::time::{interval, MissedTickBehavior};

/// Broadcast snapshots at full 60Hz (every simulation tick) for silky-smooth rendering.
/// Slow clients automatically overwrite-latest via `watch` without building lag queues.
const SNAPSHOT_INTERVAL_TICKS: u64 = 1;

/// Unambiguous uppercase alphanumeric alphabet for shareable room codes.
const ROOM_CODE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

const BOT_NAMES: &[&str] = &[
    "Bot Demir",
    "Bot Çelik",
    "Bot Kartal",
    "Bot Pars",
    "Bot Kurt",
    "Bot Şahin",
];

/// Dual-lane per-client outbound channel:
/// - `reliable_tx`: ordered FIFO delivery for lobby/match/combat events & errors.
/// - `snapshot_tx`: overwrite-latest delivery for 60Hz world snapshots (zero lag-queue buildup).
#[derive(Clone, Debug)]
pub struct ClientSink {
    reliable_tx: mpsc::Sender<Arc<String>>,
    snapshot_tx: watch::Sender<Option<Arc<String>>>,
}

impl ClientSink {
    pub fn new(
        reliable_tx: mpsc::Sender<Arc<String>>,
        snapshot_tx: watch::Sender<Option<Arc<String>>>,
    ) -> Self {
        Self {
            reliable_tx,
            snapshot_tx,
        }
    }

    pub fn send_reliable_json(&self, json: Arc<String>) {
        let _ = self.reliable_tx.try_send(json);
    }

    pub fn send_snapshot_json(&self, json: Arc<String>) {
        let _ = self.snapshot_tx.send(Some(json));
    }

    pub fn send_message(&self, msg: &ServerMessage) {
        if let Ok(json) = serde_json::to_string(msg) {
            self.send_reliable_json(Arc::new(json));
        }
    }
}

#[derive(Debug)]
pub struct JoinedRoomHandle {
    pub room_code: String,
    pub player_id: String,
    pub cmd_tx: mpsc::Sender<RoomCommand>,
}

#[derive(Debug)]
pub enum RoomCommand {
    Join {
        player_id: String,
        player_name: String,
        tank_model: TankModel,
        client: ClientSink,
        reply: oneshot::Sender<Result<(), (String, String)>>,
    },
    SetTeam {
        player_id: String,
        team: Team,
    },
    SetTankModel {
        player_id: String,
        tank_model: TankModel,
    },
    SetReady {
        player_id: String,
        ready: bool,
    },
    SetMode {
        player_id: String,
        mode: GameMode,
    },
    UpdateConfig {
        player_id: String,
        config: RoomConfig,
    },
    StartMatch {
        player_id: String,
    },
    Input {
        player_id: String,
        input: PlayerInput,
    },
    RequestRematch {
        player_id: String,
    },
    ReturnToLobby {
        player_id: String,
    },
    Disconnect {
        player_id: String,
    },
}

#[derive(Clone)]
pub struct RoomManager {
    rooms: Arc<RwLock<HashMap<String, mpsc::Sender<RoomCommand>>>>,
    listings: Arc<RwLock<HashMap<String, RoomListing>>>,
    external_listings: Arc<RwLock<HashMap<String, (RoomListing, Instant)>>>,
    next_player_id: Arc<AtomicU64>,
    rng_state: Arc<AtomicU64>,
    shutdown_rx: watch::Receiver<bool>,
}

impl RoomManager {
    pub fn new(shutdown_rx: watch::Receiver<bool>) -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15)
            ^ 0xA5A5_5A5A_F0F0_0F0F;
        Self {
            rooms: Arc::new(RwLock::new(HashMap::new())),
            listings: Arc::new(RwLock::new(HashMap::new())),
            external_listings: Arc::new(RwLock::new(HashMap::new())),
            next_player_id: Arc::new(AtomicU64::new(1)),
            rng_state: Arc::new(AtomicU64::new(seed.max(1))),
            shutdown_rx,
        }
    }

    pub async fn list_rooms(&self) -> Vec<RoomListing> {
        let mut out: Vec<RoomListing> = self.listings.read().await.values().cloned().collect();
        let now = Instant::now();
        {
            let mut ext = self.external_listings.write().await;
            ext.retain(|_, (_, seen_at)| now.duration_since(*seen_at) < Duration::from_secs(45));
            for (listing, _) in ext.values() {
                out.push(listing.clone());
            }
        }
        out.sort_by(|a, b| {
            a.in_match
                .cmp(&b.in_match)
                .then_with(|| b.player_count.cmp(&a.player_count))
                .then_with(|| a.room_code.cmp(&b.room_code))
        });
        out
    }

    pub async fn register_external_room(&self, listing: RoomListing) {
        let key = format!(
            "{}@{}",
            listing.room_code,
            listing.connect_addr.as_deref().unwrap_or("")
        );
        self.external_listings
            .write()
            .await
            .insert(key, (listing, Instant::now()));
    }

    pub fn next_player_id(&self) -> String {
        let id = self.next_player_id.fetch_add(1, Ordering::Relaxed);
        format!("p_{id}")
    }

    fn generate_code(&self) -> String {
        let mut x = self
            .rng_state
            .fetch_add(0x9E37_79B9_7F4A_7C15, Ordering::Relaxed)
            .wrapping_add(1);
        // SplitMix64 mixing
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^= x >> 31;

        let mut code = String::with_capacity(6);
        for _ in 0..6 {
            let idx = (x as usize) % ROOM_CODE_ALPHABET.len();
            code.push(ROOM_CODE_ALPHABET[idx] as char);
            x = x.rotate_right(11).wrapping_mul(0x2545_F491_4F6C_DD1D);
        }
        code
    }

    pub async fn create_room(
        &self,
        player_name: String,
        config: RoomConfig,
        tank_model: TankModel,
        client: ClientSink,
    ) -> JoinedRoomHandle {
        let player_id = self.next_player_id();
        let clean_name = sanitize_name(&player_name);
        let clean_config = sanitize_config(config);

        let (cmd_tx, cmd_rx) = mpsc::channel(256);

        let room_code = {
            let mut rooms = self.rooms.write().await;
            let mut candidate = self.generate_code();
            while rooms.contains_key(&candidate) {
                candidate = self.generate_code();
            }
            rooms.insert(candidate.clone(), cmd_tx.clone());
            candidate
        };

        let room = RoomActor::new(
            room_code.clone(),
            clean_config,
            player_id.clone(),
            clean_name,
            tank_model,
            client,
            self.rooms.clone(),
            self.listings.clone(),
        );

        let shutdown_rx = self.shutdown_rx.clone();
        tokio::spawn(async move {
            room.run(cmd_rx, shutdown_rx).await;
        });

        JoinedRoomHandle {
            room_code,
            player_id,
            cmd_tx,
        }
    }

    pub async fn join_room(
        &self,
        room_code: &str,
        player_name: String,
        tank_model: TankModel,
        client: ClientSink,
    ) -> Result<JoinedRoomHandle, (String, String)> {
        let normalized_code = room_code.trim().to_uppercase();
        let cmd_tx = {
            let rooms = self.rooms.read().await;
            rooms.get(&normalized_code).cloned()
        };

        let Some(cmd_tx) = cmd_tx else {
            return Err((
                "room_not_found".to_string(),
                format!("'{normalized_code}' kodlu oda bulunamadı."),
            ));
        };

        let player_id = self.next_player_id();
        let clean_name = sanitize_name(&player_name);
        let (reply_tx, reply_rx) = oneshot::channel();

        if cmd_tx
            .send(RoomCommand::Join {
                player_id: player_id.clone(),
                player_name: clean_name,
                tank_model,
                client,
                reply: reply_tx,
            })
            .await
            .is_err()
        {
            return Err(("room_closed".to_string(), "Oda kapatılmış.".to_string()));
        }

        match reply_rx.await {
            Ok(Ok(())) => Ok(JoinedRoomHandle {
                room_code: normalized_code,
                player_id,
                cmd_tx,
            }),
            Ok(Err(err)) => Err(err),
            Err(_) => Err(("room_closed".to_string(), "Oda kapatılmış.".to_string())),
        }
    }

    pub async fn active_room_count(&self) -> usize {
        self.rooms.read().await.len()
    }
}

struct HumanPlayer {
    id: String,
    name: String,
    team: Team,
    tank_model: TankModel,
    ready: bool,
    connected: bool,
    sink: Option<ClientSink>,
}

struct BufferedInput {
    input: PlayerInput,
    latched_fire: bool,
    latched_fire_atgm: bool,
    latched_use_item: bool,
}

struct RoomActor {
    room_code: String,
    host_id: String,
    config: RoomConfig,
    humans: Vec<HumanPlayer>,
    active_bots: Vec<ParticipantSpec>,
    in_match: bool,
    round: u32,
    sim: Option<GameSimulation>,
    round_over_sent: bool,
    latest_inputs: HashMap<String, BufferedInput>,
    /// Reusable per-tick input map to avoid heap/String reallocations at 60Hz.
    step_inputs: HashMap<String, PlayerInput>,
    registry: Arc<RwLock<HashMap<String, mpsc::Sender<RoomCommand>>>>,
    listings: Arc<RwLock<HashMap<String, RoomListing>>>,
}

impl RoomActor {
    #[allow(clippy::too_many_arguments)]
    fn new(
        room_code: String,
        config: RoomConfig,
        host_id: String,
        host_name: String,
        host_tank_model: TankModel,
        host_sink: ClientSink,
        registry: Arc<RwLock<HashMap<String, mpsc::Sender<RoomCommand>>>>,
        listings: Arc<RwLock<HashMap<String, RoomListing>>>,
    ) -> Self {
        let initial_team = match config.mode {
            GameMode::OneVsOne | GameMode::TwoVsTwo => Team::Blue,
            GameMode::FreeForAll => Team::Free(0),
        };

        let host = HumanPlayer {
            id: host_id.clone(),
            name: host_name,
            team: initial_team,
            tank_model: host_tank_model,
            ready: false,
            connected: true,
            sink: Some(host_sink),
        };

        let actor = Self {
            room_code,
            host_id,
            config,
            humans: vec![host],
            active_bots: Vec::new(),
            in_match: false,
            round: 0,
            sim: None,
            round_over_sent: false,
            latest_inputs: HashMap::with_capacity(6),
            step_inputs: HashMap::with_capacity(6),
            registry,
            listings,
        };

        actor.publish_listing();
        let lobby = actor.build_lobby_state();
        actor.send_to(
            &actor.host_id,
            &ServerMessage::RoomJoined {
                room_code: actor.room_code.clone(),
                player_id: actor.host_id.clone(),
                lobby,
            },
        );

        actor
    }

    async fn run(
        mut self,
        mut cmd_rx: mpsc::Receiver<RoomCommand>,
        mut shutdown_rx: watch::Receiver<bool>,
    ) {
        let mut tick_timer = interval(Duration::from_secs_f64(FIXED_DT as f64));
        tick_timer.set_missed_tick_behavior(MissedTickBehavior::Skip);

        loop {
            if *shutdown_rx.borrow() {
                break;
            }
            let should_tick = self.should_tick_simulation();

            if should_tick {
                tokio::select! {
                    biased;
                    changed = shutdown_rx.changed() => {
                        if changed.is_err() || *shutdown_rx.borrow() {
                            break;
                        }
                    }
                    maybe_cmd = cmd_rx.recv() => {
                        let Some(cmd) = maybe_cmd else { break; };
                        if !self.handle_command(cmd) {
                            break;
                        }
                    }
                    _ = tick_timer.tick() => {
                        self.step_simulation();
                    }
                }
            } else {
                tokio::select! {
                    biased;
                    changed = shutdown_rx.changed() => {
                        if changed.is_err() || *shutdown_rx.borrow() {
                            break;
                        }
                    }
                    maybe_cmd = cmd_rx.recv() => {
                        let Some(cmd) = maybe_cmd else { break; };
                        if !self.handle_command(cmd) {
                            break;
                        }
                        if self.should_tick_simulation() {
                            tick_timer.reset();
                        }
                    }
                }
            }
        }

        let mut rooms = self.registry.write().await;
        rooms.remove(&self.room_code);
        drop(rooms);
        self.listings.write().await.remove(&self.room_code);
    }

    fn publish_listing(&self) {
        let host_name = self
            .humans
            .iter()
            .find(|p| p.id == self.host_id)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| "Komutan".to_string());
        let player_count = self.humans.iter().filter(|p| p.connected).count() as u8;
        let listing = RoomListing {
            room_code: self.room_code.clone(),
            host_name,
            mode: self.config.mode,
            map: self.config.map,
            player_count,
            max_players: self.config.max_players,
            in_match: self.in_match,
            drops_enabled: self.config.drops_enabled,
            connect_addr: None,
        };
        if let Ok(mut map) = self.listings.try_write() {
            map.insert(self.room_code.clone(), listing);
        } else {
            let listings = Arc::clone(&self.listings);
            let code = self.room_code.clone();
            tokio::spawn(async move {
                listings.write().await.insert(code, listing);
            });
        }
    }

    fn should_tick_simulation(&self) -> bool {
        let Some(sim) = self.sim.as_ref() else {
            return false;
        };
        if !self.in_match {
            return false;
        }
        // Keep stepping while playing, or until in-flight shells settle right after RoundOver.
        sim.phase() == MatchPhase::Playing || !self.round_over_sent || !sim.shells().is_empty()
    }

    /// Returns `false` when the room should shut down (no connected humans left).
    fn handle_command(&mut self, cmd: RoomCommand) -> bool {
        match cmd {
            RoomCommand::Join {
                player_id,
                player_name,
                tank_model,
                client,
                reply,
            } => {
                self.handle_join(player_id, player_name, tank_model, client, reply);
                true
            }
            RoomCommand::SetTeam { player_id, team } => {
                self.handle_set_team(&player_id, team);
                true
            }
            RoomCommand::SetTankModel {
                player_id,
                tank_model,
            } => {
                self.handle_set_tank_model(&player_id, tank_model);
                true
            }
            RoomCommand::SetReady { player_id, ready } => {
                self.handle_set_ready(&player_id, ready);
                true
            }
            RoomCommand::SetMode { player_id, mode } => {
                self.handle_set_mode(&player_id, mode);
                true
            }
            RoomCommand::UpdateConfig { player_id, config } => {
                self.handle_update_config(&player_id, config);
                true
            }
            RoomCommand::StartMatch { player_id } => {
                self.handle_start_match(&player_id);
                true
            }
            RoomCommand::Input { player_id, input } => {
                self.handle_input(&player_id, input);
                true
            }
            RoomCommand::RequestRematch { player_id } => {
                self.handle_request_rematch(&player_id);
                true
            }
            RoomCommand::ReturnToLobby { player_id } => {
                self.handle_return_to_lobby(&player_id);
                true
            }
            RoomCommand::Disconnect { player_id } => self.handle_disconnect(&player_id),
        }
    }

    fn handle_join(
        &mut self,
        player_id: String,
        player_name: String,
        tank_model: TankModel,
        client: ClientSink,
        reply: oneshot::Sender<Result<(), (String, String)>>,
    ) {
        if self.in_match {
            let _ = reply.send(Err((
                "match_in_progress".to_string(),
                "Maç devam ediyor, şu an odaya katılamazsınız.".to_string(),
            )));
            return;
        }

        let max_players = self.config.max_players as usize;
        if self.humans.len() >= max_players {
            let _ = reply.send(Err(("room_full".to_string(), "Oda dolu.".to_string())));
            return;
        }

        let Some(team) = self.pick_join_team() else {
            let _ = reply.send(Err((
                "room_full".to_string(),
                "Uygun takım yuvası kalmadı.".to_string(),
            )));
            return;
        };

        self.humans.push(HumanPlayer {
            id: player_id.clone(),
            name: player_name,
            team,
            tank_model,
            ready: false,
            connected: true,
            sink: Some(client),
        });

        let lobby = self.build_lobby_state();
        self.publish_listing();
        self.send_to(
            &player_id,
            &ServerMessage::RoomJoined {
                room_code: self.room_code.clone(),
                player_id: player_id.clone(),
                lobby: lobby.clone(),
            },
        );
        self.broadcast_reliable_except(&player_id, &ServerMessage::LobbyUpdate { lobby });
        let _ = reply.send(Ok(()));
    }

    fn handle_set_team(&mut self, player_id: &str, requested_team: Team) {
        if self.in_match {
            self.send_error(
                player_id,
                "match_in_progress",
                "Maç sırasında takım değiştirilemez.",
            );
            return;
        }

        let Some(idx) = self.humans.iter().position(|p| p.id == player_id) else {
            return;
        };

        if self.humans[idx].team == requested_team {
            return;
        }

        match self.config.mode {
            GameMode::OneVsOne => {
                if !matches!(requested_team, Team::Blue | Team::Red) {
                    self.send_error(
                        player_id,
                        "invalid_team",
                        "1v1 modunda Mavi veya Kırmızı seçin.",
                    );
                    return;
                }
                let occupied = self
                    .humans
                    .iter()
                    .enumerate()
                    .any(|(i, p)| i != idx && p.team == requested_team);
                if occupied {
                    self.send_error(player_id, "team_full", "Bu taraf zaten dolu.");
                    return;
                }
            }
            GameMode::TwoVsTwo => {
                if !matches!(requested_team, Team::Blue | Team::Red) {
                    self.send_error(
                        player_id,
                        "invalid_team",
                        "2v2 modunda Mavi veya Kırmızı seçin.",
                    );
                    return;
                }
                let team_cap = (self.config.max_players as usize).div_ceil(2).max(1);
                let count = self
                    .humans
                    .iter()
                    .enumerate()
                    .filter(|(i, p)| *i != idx && p.team == requested_team)
                    .count();
                if count >= team_cap {
                    self.send_error(player_id, "team_full", "Seçilen takım dolu.");
                    return;
                }
            }
            GameMode::FreeForAll => match requested_team {
                Team::Free(slot) if slot < self.config.max_players => {
                    let occupied = self
                        .humans
                        .iter()
                        .enumerate()
                        .any(|(i, p)| i != idx && p.team == Team::Free(slot));
                    if occupied {
                        self.send_error(player_id, "slot_taken", "Bu slot zaten dolu.");
                        return;
                    }
                }
                _ => {
                    self.send_error(
                        player_id,
                        "invalid_team",
                        "Herkes Tek modunda geçersiz slot.",
                    );
                    return;
                }
            },
        }

        self.humans[idx].team = requested_team;
        self.broadcast_lobby_update();
    }

    fn handle_set_tank_model(&mut self, player_id: &str, tank_model: TankModel) {
        if self.in_match {
            self.send_error(
                player_id,
                "match_in_progress",
                "Maç devam ederken tank modeli değiştirilemez.",
            );
            return;
        }
        if let Some(player) = self.humans.iter_mut().find(|p| p.id == player_id) {
            if player.tank_model != tank_model {
                player.tank_model = tank_model;
                self.broadcast_lobby_update();
            }
        }
    }

    fn handle_set_ready(&mut self, player_id: &str, ready: bool) {
        if self.in_match {
            return;
        }
        if let Some(player) = self.humans.iter_mut().find(|p| p.id == player_id) {
            player.ready = ready;
            self.broadcast_lobby_update();
        }
    }

    fn handle_set_mode(&mut self, player_id: &str, mode: GameMode) {
        if !self.ensure_host(player_id) {
            return;
        }
        if self.in_match {
            self.send_error(
                player_id,
                "match_in_progress",
                "Maç devam ederken mod değiştirilemez.",
            );
            return;
        }

        let new_max = mode.max_players();
        if self.humans.len() > new_max as usize {
            self.send_error(
                player_id,
                "too_many_players",
                "Odadaki oyuncu sayısı bu modun limitinden fazla.",
            );
            return;
        }

        self.config.mode = mode;
        self.config.max_players = new_max;
        self.round = 0;
        self.sim = None;
        self.reassign_teams_for_mode();
        self.broadcast_lobby_update();
    }

    fn handle_update_config(&mut self, player_id: &str, new_config: RoomConfig) {
        if !self.ensure_host(player_id) {
            return;
        }
        if self.in_match {
            self.send_error(
                player_id,
                "match_in_progress",
                "Maç devam ederken oda ayarları değiştirilemez.",
            );
            return;
        }

        let clean = sanitize_config(new_config);
        if self.humans.len() > clean.max_players as usize {
            self.send_error(
                player_id,
                "too_many_players",
                "Odadaki oyuncu sayısı seçilen limitin üzerinde.",
            );
            return;
        }

        let mode_changed = self.config.mode != clean.mode;
        self.config = clean;
        if mode_changed {
            self.round = 0;
            self.sim = None;
            self.reassign_teams_for_mode();
        }
        self.broadcast_lobby_update();
    }

    fn handle_start_match(&mut self, player_id: &str) {
        if !self.ensure_host(player_id) {
            return;
        }
        if self.in_match {
            self.send_error(player_id, "already_in_match", "Maç zaten başladı.");
            return;
        }

        // Remove any lingering disconnected players before starting fresh
        self.humans.retain(|p| p.connected);

        let (participants, bots) = match self.build_match_participants() {
            Ok(res) => res,
            Err((code, msg)) => {
                self.send_error(player_id, &code, &msg);
                return;
            }
        };

        self.round += 1;
        let sim = GameSimulation::new(self.config.clone(), &participants, self.round);
        let arena = sim.arena().clone();
        let snapshot = sim.snapshot();

        self.active_bots = bots;
        self.sim = Some(sim);
        self.in_match = true;
        self.round_over_sent = false;
        self.latest_inputs.clear();
        self.step_inputs.clear();

        let lobby = self.build_lobby_state();
        self.publish_listing();
        self.broadcast_reliable(&ServerMessage::MatchStarted {
            arena,
            lobby,
            snapshot,
        });
    }

    fn handle_input(&mut self, player_id: &str, input: PlayerInput) {
        if !self.in_match {
            return;
        }
        if !self.humans.iter().any(|p| p.id == player_id && p.connected) {
            return;
        }

        match self.latest_inputs.get_mut(player_id) {
            Some(buf) => {
                // WebSocket runs over ordered TCP, so the newest frame is always authoritative
                // (avoiding stuck `fire: true` if a client ever resets its sequence counter).
                let prev_fire = buf.latched_fire;
                let prev_atgm = buf.latched_fire_atgm;
                let prev_use = buf.latched_use_item;
                buf.input = input;
                buf.latched_fire = prev_fire || input.fire;
                buf.latched_fire_atgm = prev_atgm || input.fire_atgm;
                buf.latched_use_item = prev_use || input.use_item;
            }
            None => {
                self.latest_inputs.insert(
                    player_id.to_string(),
                    BufferedInput {
                        input,
                        latched_fire: input.fire,
                        latched_fire_atgm: input.fire_atgm,
                        latched_use_item: input.use_item,
                    },
                );
            }
        }
    }

    fn handle_request_rematch(&mut self, player_id: &str) {
        if !self.ensure_host(player_id) {
            return;
        }
        if !self.in_match {
            self.send_error(player_id, "not_in_match", "Aktif bir maç yok.");
            return;
        }

        let is_round_over = self
            .sim
            .as_ref()
            .map(|s| s.phase() == MatchPhase::RoundOver)
            .unwrap_or(false);

        if !is_round_over {
            self.send_error(
                player_id,
                "round_not_over",
                "Yeni tur yalnızca mevcut tur bittikten sonra başlatılabilir.",
            );
            return;
        }

        // Drop disconnected players before rebuilding the roster for the next round
        self.humans.retain(|p| p.connected);
        let (participants, bots) = match self.build_match_participants() {
            Ok(res) => res,
            Err((code, msg)) => {
                self.send_error(player_id, &code, &msg);
                return;
            }
        };

        let Some(sim) = self.sim.as_mut() else {
            return;
        };

        sim.update_difficulty(self.config.difficulty);
        sim.reset_round(&participants);
        self.round = sim.round();
        self.active_bots = bots;
        self.round_over_sent = false;
        self.latest_inputs.clear();
        self.step_inputs.clear();

        let arena = sim.arena().clone();
        let snapshot = sim.snapshot();
        let lobby = self.build_lobby_state();

        self.broadcast_reliable(&ServerMessage::MatchStarted {
            arena,
            lobby,
            snapshot,
        });
    }

    fn handle_return_to_lobby(&mut self, player_id: &str) {
        if !self.ensure_host(player_id) {
            return;
        }
        if !self.in_match {
            return;
        }

        self.in_match = false;
        self.round = 0;
        self.sim = None;
        self.active_bots.clear();
        self.latest_inputs.clear();
        self.step_inputs.clear();
        self.round_over_sent = false;
        self.humans.retain(|p| p.connected);
        for p in &mut self.humans {
            p.ready = false;
        }
        self.broadcast_lobby_update();
    }

    fn handle_disconnect(&mut self, player_id: &str) -> bool {
        let Some(idx) = self.humans.iter().position(|p| p.id == player_id) else {
            return self.has_connected_humans();
        };

        if self.in_match {
            self.humans[idx].connected = false;
            self.humans[idx].sink = None;
            self.latest_inputs.remove(player_id);
            self.step_inputs.remove(player_id);

            if !self.has_connected_humans() {
                return false;
            }

            if let Some(sim) = self.sim.as_mut() {
                sim.set_tank_is_bot(player_id, true);
            }

            if self.host_id == player_id {
                self.promote_new_host();
            }

            self.broadcast_lobby_update();
            true
        } else {
            self.humans.remove(idx);

            if !self.has_connected_humans() {
                return false;
            }

            if self.host_id == player_id {
                self.promote_new_host();
            }

            self.broadcast_lobby_update();
            true
        }
    }

    fn step_simulation(&mut self) {
        // Refresh reusable step_inputs in-place without allocating new HashMap/Strings per tick.
        for (id, buf) in &mut self.latest_inputs {
            let mut inp = buf.input;
            inp.fire = inp.fire || buf.latched_fire;
            inp.fire_atgm = inp.fire_atgm || buf.latched_fire_atgm;
            inp.use_item = inp.use_item || buf.latched_use_item;
            buf.latched_fire = false;
            buf.latched_fire_atgm = false;
            buf.latched_use_item = false;
            if let Some(slot) = self.step_inputs.get_mut(id.as_str()) {
                *slot = inp;
            } else {
                self.step_inputs.insert(id.clone(), inp);
            }
        }

        let (tick, events, snapshot_if_needed, round_over_summary) = {
            let Some(sim) = self.sim.as_mut() else {
                return;
            };

            let events = sim.step(&self.step_inputs, FIXED_DT);
            let tick = sim.tick();

            let mut round_over_summary: Option<RoundSummary> = None;
            let mut network_events: Vec<CombatEvent> = Vec::new();

            for ev in events {
                if let CombatEvent::RoundOver { ref summary } = ev {
                    round_over_summary = Some(summary.clone());
                }
                if ev.is_network_event() {
                    network_events.push(ev);
                }
            }

            let need_snapshot = round_over_summary.is_some()
                || !network_events.is_empty()
                || tick % SNAPSHOT_INTERVAL_TICKS == 0;
            let snapshot = if need_snapshot {
                Some(sim.snapshot())
            } else {
                None
            };

            (tick, network_events, snapshot, round_over_summary)
        };

        if !events.is_empty() {
            self.broadcast_reliable(&ServerMessage::Events { tick, events });
        }

        if let Some(summary) = round_over_summary {
            self.round_over_sent = true;
            if let Some(snapshot) = snapshot_if_needed {
                self.broadcast_reliable(&ServerMessage::Snapshot { snapshot });
            }
            self.broadcast_reliable(&ServerMessage::RoundOver { summary });
            return;
        }

        if let Some(snapshot) = snapshot_if_needed {
            self.broadcast_snapshot(&ServerMessage::Snapshot { snapshot });
        }
    }

    fn build_match_participants(
        &self,
    ) -> Result<(Vec<ParticipantSpec>, Vec<ParticipantSpec>), (String, String)> {
        let mut participants: Vec<ParticipantSpec> = self
            .humans
            .iter()
            .filter(|p| p.connected)
            .map(|p| ParticipantSpec {
                id: p.id.clone(),
                name: p.name.clone(),
                team: p.team,
                tank_model: p.tank_model,
                is_bot: false,
                difficulty: None,
            })
            .collect();

        let target_tier = participants
            .first()
            .map(|p| p.tank_model.tier())
            .unwrap_or(6);
        let primary_nation = participants.first().map(|p| p.tank_model.nation());

        let mut bots: Vec<ParticipantSpec> = Vec::new();
        let mut bot_index: usize = 0;

        // 1. Add user-configured custom bots first (exact tank, difficulty, and team!)
        for custom in &self.config.custom_bots {
            if participants.len() >= 6 {
                break;
            }
            let team = match self.config.mode {
                GameMode::FreeForAll => {
                    let next_slot = (0u8..6)
                        .find(|&s| !participants.iter().any(|p| p.team == Team::Free(s)))
                        .unwrap_or((participants.len() as u8).min(5));
                    Team::Free(next_slot)
                }
                GameMode::OneVsOne | GameMode::TwoVsTwo => match custom.team {
                    Team::Blue => Team::Blue,
                    _ => Team::Red,
                },
            };
            bot_index += 1;
            let bot = ParticipantSpec {
                id: format!("bot_{bot_index}"),
                name: if custom.name.trim().is_empty() {
                    BOT_NAMES[(bot_index - 1) % BOT_NAMES.len()].to_string()
                } else {
                    custom.name.clone()
                },
                team,
                tank_model: custom.tank_model,
                is_bot: true,
                difficulty: Some(custom.difficulty),
            };
            participants.push(bot.clone());
            bots.push(bot);
        }

        let mut make_bot = |team: Team| -> ParticipantSpec {
            let name = BOT_NAMES[bot_index % BOT_NAMES.len()].to_string();
            let tank_model =
                TankModel::for_bot_matching(target_tier, primary_nation, bot_index);
            bot_index += 1;
            ParticipantSpec {
                id: format!("bot_{bot_index}"),
                name,
                team,
                tank_model,
                is_bot: true,
                difficulty: Some(self.config.difficulty),
            }
        };

        match self.config.mode {
            GameMode::OneVsOne => {
                let mut blue = participants.iter().filter(|p| p.team == Team::Blue).count();
                let mut red = participants.iter().filter(|p| p.team == Team::Red).count();

                if self.config.bot_fill {
                    while blue < 1 {
                        let bot = make_bot(Team::Blue);
                        participants.push(bot.clone());
                        bots.push(bot);
                        blue += 1;
                    }
                    while red < 1 {
                        let bot = make_bot(Team::Red);
                        participants.push(bot.clone());
                        bots.push(bot);
                        red += 1;
                    }
                } else if blue < 1 || red < 1 {
                    return Err((
                        "not_enough_players".to_string(),
                        "1v1 başlatmak için her iki tarafta en az 1 oyuncu olmalı (veya bot doldurmayı açın).".to_string(),
                    ));
                }
            }
            GameMode::TwoVsTwo => {
                let target_total = (self.config.max_players as usize).clamp(2, 4);
                let target_blue = target_total.div_ceil(2);
                let target_red = target_total - target_blue;

                let mut blue = participants.iter().filter(|p| p.team == Team::Blue).count();
                let mut red = participants.iter().filter(|p| p.team == Team::Red).count();

                if self.config.bot_fill {
                    while blue < target_blue {
                        let bot = make_bot(Team::Blue);
                        participants.push(bot.clone());
                        bots.push(bot);
                        blue += 1;
                    }
                    while red < target_red {
                        let bot = make_bot(Team::Red);
                        participants.push(bot.clone());
                        bots.push(bot);
                        red += 1;
                    }
                } else if blue < 1 || red < 1 {
                    return Err((
                        "teams_unbalanced".to_string(),
                        "2v2 başlatmak için hem Mavi hem Kırmızı takımda en az 1 oyuncu olmalı (veya bot doldurmayı açın).".to_string(),
                    ));
                }
            }
            GameMode::FreeForAll => {
                let target_total = (self.config.max_players as usize).clamp(2, 6);
                if self.config.bot_fill {
                    for slot in 0..(target_total as u8) {
                        if participants.len() >= target_total {
                            break;
                        }
                        let slot_taken = participants.iter().any(|p| p.team == Team::Free(slot));
                        if !slot_taken {
                            let bot = make_bot(Team::Free(slot));
                            participants.push(bot.clone());
                            bots.push(bot);
                        }
                    }
                } else if participants.len() < 2 {
                    return Err((
                        "not_enough_players".to_string(),
                        "Herkes Tek başlatmak için en az 2 oyuncu gerekli (veya bot doldurmayı açın).".to_string(),
                    ));
                }
            }
        }

        if participants.len() < 2 {
            return Err((
                "not_enough_players".to_string(),
                "Maç başlatmak için en az 2 katılımcı gerekli.".to_string(),
            ));
        }

        Ok((participants, bots))
    }

    fn pick_join_team(&self) -> Option<Team> {
        match self.config.mode {
            GameMode::OneVsOne => {
                let blue = self.humans.iter().filter(|p| p.team == Team::Blue).count();
                let red = self.humans.iter().filter(|p| p.team == Team::Red).count();
                if blue == 0 {
                    Some(Team::Blue)
                } else if red == 0 {
                    Some(Team::Red)
                } else {
                    None
                }
            }
            GameMode::TwoVsTwo => {
                let cap = (self.config.max_players as usize).div_ceil(2).max(1);
                let blue = self.humans.iter().filter(|p| p.team == Team::Blue).count();
                let red = self.humans.iter().filter(|p| p.team == Team::Red).count();
                if blue <= red && blue < cap {
                    Some(Team::Blue)
                } else if red < cap {
                    Some(Team::Red)
                } else if blue < cap {
                    Some(Team::Blue)
                } else {
                    None
                }
            }
            GameMode::FreeForAll => {
                for slot in 0..self.config.max_players {
                    if !self.humans.iter().any(|p| p.team == Team::Free(slot)) {
                        return Some(Team::Free(slot));
                    }
                }
                None
            }
        }
    }

    fn reassign_teams_for_mode(&mut self) {
        match self.config.mode {
            GameMode::OneVsOne => {
                for (i, p) in self.humans.iter_mut().enumerate() {
                    p.team = if i % 2 == 0 { Team::Blue } else { Team::Red };
                }
            }
            GameMode::TwoVsTwo => {
                let cap = (self.config.max_players as usize).div_ceil(2).max(1);
                let mut blue = 0usize;
                let mut red = 0usize;
                for p in &mut self.humans {
                    match p.team {
                        Team::Blue if blue < cap => blue += 1,
                        Team::Red if red < cap => red += 1,
                        _ => {
                            if blue <= red && blue < cap {
                                p.team = Team::Blue;
                                blue += 1;
                            } else {
                                p.team = Team::Red;
                                red += 1;
                            }
                        }
                    }
                }
            }
            GameMode::FreeForAll => {
                for (i, p) in self.humans.iter_mut().enumerate() {
                    p.team = Team::Free(i as u8);
                }
            }
        }
    }

    fn has_connected_humans(&self) -> bool {
        self.humans.iter().any(|p| p.connected)
    }

    fn promote_new_host(&mut self) {
        if let Some(next_host) = self.humans.iter().find(|p| p.connected) {
            self.host_id = next_host.id.clone();
        }
    }

    fn ensure_host(&self, player_id: &str) -> bool {
        if self.host_id == player_id {
            true
        } else {
            self.send_error(
                player_id,
                "not_host",
                "Bu işlem yalnızca oda sahibi tarafından yapılabilir.",
            );
            false
        }
    }

    fn build_lobby_state(&self) -> LobbyState {
        let mut players: Vec<LobbyPlayer> = self
            .humans
            .iter()
            .map(|p| LobbyPlayer {
                id: p.id.clone(),
                name: p.name.clone(),
                team: p.team,
                tank_model: p.tank_model,
                ready: p.ready,
                is_host: p.id == self.host_id,
                is_bot: !p.connected,
                connected: p.connected,
            })
            .collect();

        if self.in_match {
            for bot in &self.active_bots {
                players.push(LobbyPlayer {
                    id: bot.id.clone(),
                    name: bot.name.clone(),
                    team: bot.team,
                    tank_model: bot.tank_model,
                    ready: true,
                    is_host: false,
                    is_bot: true,
                    connected: true,
                });
            }
        }

        LobbyState {
            room_code: self.room_code.clone(),
            host_id: self.host_id.clone(),
            config: self.config.clone(),
            players,
            in_match: self.in_match,
            round: self.round,
        }
    }

    fn broadcast_lobby_update(&self) {
        self.publish_listing();
        let lobby = self.build_lobby_state();
        self.broadcast_reliable(&ServerMessage::LobbyUpdate { lobby });
    }

    /// Serializes `msg` ONCE and fans out `Arc<String>` over each client's reliable lane.
    fn broadcast_reliable(&self, msg: &ServerMessage) {
        let Ok(json) = serde_json::to_string(msg) else {
            return;
        };
        let shared = Arc::new(json);
        for p in &self.humans {
            if let Some(sink) = &p.sink {
                sink.send_reliable_json(Arc::clone(&shared));
            }
        }
    }

    /// Serializes `msg` ONCE and fans out `Arc<String>` over each client's overwrite-latest
    /// snapshot lane so slow clients never accumulate stale snapshot queues.
    fn broadcast_snapshot(&self, msg: &ServerMessage) {
        let Ok(json) = serde_json::to_string(msg) else {
            return;
        };
        let shared = Arc::new(json);
        for p in &self.humans {
            if let Some(sink) = &p.sink {
                sink.send_snapshot_json(Arc::clone(&shared));
            }
        }
    }

    fn broadcast_reliable_except(&self, skip_player_id: &str, msg: &ServerMessage) {
        let Ok(json) = serde_json::to_string(msg) else {
            return;
        };
        let shared = Arc::new(json);
        for p in &self.humans {
            if p.id == skip_player_id {
                continue;
            }
            if let Some(sink) = &p.sink {
                sink.send_reliable_json(Arc::clone(&shared));
            }
        }
    }

    fn send_to(&self, player_id: &str, msg: &ServerMessage) {
        if let Some(sink) = self
            .humans
            .iter()
            .find(|p| p.id == player_id)
            .and_then(|p| p.sink.as_ref())
        {
            sink.send_message(msg);
        }
    }

    fn send_error(&self, player_id: &str, code: &str, message: &str) {
        self.send_to(
            player_id,
            &ServerMessage::Error {
                code: code.to_string(),
                message: message.to_string(),
            },
        );
    }
}

fn sanitize_name(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "Komutan".to_string();
    }
    trimmed.chars().take(24).collect()
}

fn sanitize_config(mut config: RoomConfig) -> RoomConfig {
    let mode_max = config.mode.max_players();
    if config.max_players == 0 {
        config.max_players = mode_max;
    } else {
        config.max_players = config.max_players.clamp(2, mode_max);
    }
    config.drop_interval_secs = config.drop_interval_secs.clamp(5, 300);
    config.wall_bounce_limit = config.wall_bounce_limit.clamp(1, 20);
    if config.custom_bots.len() > 5 {
        config.custom_bots.truncate(5);
    }
    config
}
