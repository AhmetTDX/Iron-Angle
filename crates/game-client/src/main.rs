mod canvas_25d;
mod hud_ui;
mod lobby_ui;
mod net_client;

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use game_core::ballistics::{preview_turret_shot, ShotPreview};
use game_core::config::ArenaConfig;
use game_core::math::{angle_diff, lerp, normalize_angle};
use game_core::protocol::{
    ClientMessage, Difficulty, GameMode, LobbyState, MatchPhase, PlayerInput, RoomConfig,
    RoundSummary, ServerMessage, WorldSnapshot,
};
use gpui::prelude::*;
use gpui::{
    div, px, rgb, size, App, Bounds, ClipboardItem, Context, FocusHandle, IntoElement,
    KeyDownEvent, KeyUpEvent, Keystroke, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Point, QuitMode, Render, Subscription, TitlebarOptions, Window, WindowBounds,
    WindowOptions,
};

use crate::canvas_25d::{render_arena_canvas, ArenaRenderData, CameraState, VfxState};
use crate::hud_ui::render_hud_overlay;
use crate::lobby_ui::{render_lobby_waiting_room, render_main_menu};
use crate::net_client::{NetClient, NetEvent, TransportProtocol};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AppScreen {
    MainMenu,
    Lobby,
    InMatch,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ActiveTextField {
    PlayerName,
    HostPort,
    JoinAddr,
    JoinCode,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CopiedTarget {
    RoomCode,
    ShareAddr,
}

#[derive(Default)]
struct InputState {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
    mouse_fire_held: bool,
    space_fire_held: bool,
    fire_latched: bool,
    mouse_screen: Option<Point<Pixels>>,
    input_seq: u32,
}

impl InputState {
    #[inline]
    fn is_fire_held(&self) -> bool {
        self.mouse_fire_held || self.space_fire_held
    }

    fn clear_all(&mut self) -> bool {
        let had_input = self.up
            || self.down
            || self.left
            || self.right
            || self.mouse_fire_held
            || self.space_fire_held
            || self.fire_latched;
        self.up = false;
        self.down = false;
        self.left = false;
        self.right = false;
        self.mouse_fire_held = false;
        self.space_fire_held = false;
        self.fire_latched = false;
        had_input
    }

    fn clear_fire(&mut self) -> bool {
        let was_firing = self.mouse_fire_held || self.space_fire_held || self.fire_latched;
        self.mouse_fire_held = false;
        self.space_fire_held = false;
        self.fire_latched = false;
        was_firing
    }
}

fn is_space_key(keystroke: &Keystroke) -> bool {
    keystroke.key.eq_ignore_ascii_case("space")
        || keystroke.key == " "
        || keystroke.key_char.as_deref() == Some(" ")
}

#[derive(Clone, Copy)]
struct TankVisual {
    x: f32,
    y: f32,
    hull_angle: f32,
    turret_angle: f32,
}

/// Client-side visual interpolator/extrapolator so tanks and shells glide smoothly
/// at 60–144 FPS even over internet / playit.gg latency jitter.
#[derive(Default)]
struct VisualInterpolator {
    tanks: HashMap<String, TankVisual>,
    snapshot_recv_time: Option<Instant>,
}

impl VisualInterpolator {
    fn reset(&mut self) {
        self.tanks.clear();
        self.snapshot_recv_time = None;
    }

    fn on_new_snapshot(&mut self, snapshot: &WorldSnapshot, recv_time: Instant) {
        self.snapshot_recv_time = Some(recv_time);
        for t in &snapshot.tanks {
            self.tanks.entry(t.id.clone()).or_insert(TankVisual {
                x: t.x,
                y: t.y,
                hull_angle: t.hull_angle,
                turret_angle: t.turret_angle,
            });
        }
    }

    fn produce_smoothed(&mut self, auth: &WorldSnapshot, dt: f32, now: Instant) -> WorldSnapshot {
        let mut vis = auth.clone();
        let extrap_dt = self
            .snapshot_recv_time
            .map(|t| now.duration_since(t).as_secs_f32().clamp(0.0, 0.045))
            .unwrap_or(0.0);

        let pos_alpha = 1.0 - (-26.0 * dt).exp();
        let rot_alpha = 1.0 - (-28.0 * dt).exp();

        for tank in &mut vis.tanks {
            let target_x = (tank.x + tank.vx * extrap_dt).clamp(0.0, auth.world_width);
            let target_y = (tank.y + tank.vy * extrap_dt).clamp(0.0, auth.world_height);

            let entry = self.tanks.entry(tank.id.clone()).or_insert(TankVisual {
                x: target_x,
                y: target_y,
                hull_angle: tank.hull_angle,
                turret_angle: tank.turret_angle,
            });

            // Snap on teleport / round reset; smoothly damp otherwise
            let dist_sq = (target_x - entry.x).powi(2) + (target_y - entry.y).powi(2);
            if dist_sq > 180.0 * 180.0 || !tank.alive {
                entry.x = target_x;
                entry.y = target_y;
                entry.hull_angle = tank.hull_angle;
                entry.turret_angle = tank.turret_angle;
            } else {
                entry.x = lerp(entry.x, target_x, pos_alpha);
                entry.y = lerp(entry.y, target_y, pos_alpha);
                entry.hull_angle = normalize_angle(
                    entry.hull_angle + angle_diff(entry.hull_angle, tank.hull_angle) * rot_alpha,
                );
                entry.turret_angle = normalize_angle(
                    entry.turret_angle
                        + angle_diff(entry.turret_angle, tank.turret_angle) * rot_alpha,
                );
            }

            tank.x = entry.x;
            tank.y = entry.y;
            tank.hull_angle = entry.hull_angle;
            tank.turret_angle = entry.turret_angle;
        }

        // Smooth velocity extrapolation for fast AP shells (capped at 40ms)
        let shell_dt = extrap_dt.min(0.04);
        for shell in &mut vis.shells {
            shell.x += shell.vx * shell_dt;
            shell.y += shell.vy * shell_dt;
        }

        vis
    }
}

pub struct IronAngleApp {
    pub focus_handle: FocusHandle,
    pub screen: AppScreen,
    pub net: NetClient,

    // Lobby form fields
    pub player_name: String,
    pub host_port_input: String,
    pub join_addr_input: String,
    pub join_code_input: String,
    pub join_protocol: TransportProtocol,
    pub selected_mode: GameMode,
    pub selected_difficulty: Difficulty,
    pub bot_fill: bool,
    pub active_field: Option<ActiveTextField>,
    pub field_select_all: bool,
    pub copied_feedback: Option<(CopiedTarget, Instant)>,

    // Network & Lobby state
    pub local_player_id: Option<String>,
    pub lobby: Option<LobbyState>,
    pub hosted_share_addr: Option<String>,
    pub hosted_local_port: Option<u16>,
    pub auto_start_pending: bool,
    pub status_message: Option<String>,
    pub status_is_error: bool,

    // Live Match state
    pub arena: Option<Arc<ArenaConfig>>,
    pub auth_snapshot: Option<WorldSnapshot>,
    pub round_summary: Option<RoundSummary>,
    pub spectate_target_id: Option<String>,
    pub show_overlay: bool,
    pub fps_display: u32,

    // Rendering & Input state
    camera: Rc<RefCell<CameraState>>,
    vfx: Rc<RefCell<VfxState>>,
    interpolator: VisualInterpolator,
    input: InputState,
    _subscriptions: Vec<Subscription>,
    last_frame: Instant,
    last_input_send: Instant,
    fps_accum_secs: f32,
    fps_frame_count: u32,
    shake_seed: u32,
}

impl IronAngleApp {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        focus_handle.focus(window, cx);

        let activation_sub = cx.observe_window_activation(window, |this, window, cx| {
            if !window.is_window_active() {
                this.on_focus_lost();
                cx.notify();
            }
        });
        let blur_sub = cx.on_blur(&focus_handle, window, |this, _window, cx| {
            this.on_focus_lost();
            cx.notify();
        });

        let net = NetClient::new().expect("Tokio ağ çalışma zamanı başlatılamadı");

        Self {
            focus_handle,
            screen: AppScreen::MainMenu,
            net,
            player_name: "Komutan".to_string(),
            host_port_input: "7777".to_string(),
            join_addr_input: "127.0.0.1:7777".to_string(),
            join_code_input: String::new(),
            join_protocol: TransportProtocol::Udp,
            selected_mode: GameMode::OneVsOne,
            selected_difficulty: Difficulty::Medium,
            bot_fill: true,
            active_field: None,
            field_select_all: false,
            copied_feedback: None,
            local_player_id: None,
            lobby: None,
            hosted_share_addr: None,
            hosted_local_port: None,
            auto_start_pending: false,
            status_message: None,
            status_is_error: false,
            arena: None,
            auth_snapshot: None,
            round_summary: None,
            spectate_target_id: None,
            show_overlay: true,
            fps_display: 60,
            camera: Rc::new(RefCell::new(CameraState::default())),
            vfx: Rc::new(RefCell::new(VfxState::default())),
            interpolator: VisualInterpolator::default(),
            input: InputState::default(),
            _subscriptions: vec![activation_sub, blur_sub],
            last_frame: Instant::now(),
            last_input_send: Instant::now(),
            fps_accum_secs: 0.0,
            fps_frame_count: 0,
            shake_seed: 0x55AA_1234,
        }
    }

    fn effective_player_name(&self) -> String {
        let trimmed = self.player_name.trim();
        if trimmed.is_empty() {
            "Komutan".to_string()
        } else {
            trimmed.to_string()
        }
    }

    fn current_room_config(&self) -> RoomConfig {
        let mut cfg = RoomConfig::for_mode(self.selected_mode);
        cfg.bot_fill = self.bot_fill;
        cfg.difficulty = self.selected_difficulty;
        cfg
    }

    pub fn start_singleplayer(&mut self) {
        self.active_field = None;
        self.status_is_error = false;
        self.status_message = Some("Yerel arena başlatılıyor...".to_string());
        self.hosted_share_addr = None;
        self.net
            .start_singleplayer(self.effective_player_name(), self.current_room_config());
    }

    pub fn host_online_room(&mut self) {
        self.active_field = None;
        let port = self.host_port_input.trim().parse::<u16>().unwrap_or(7777);
        self.status_is_error = false;
        self.status_message = Some(format!("Online oda kuruluyor (port {port})..."));
        self.net
            .host_room(port, self.effective_player_name(), self.current_room_config());
    }

    pub fn join_online_room(&mut self) {
        self.active_field = None;
        let code = self.join_code_input.trim().to_uppercase();
        if code.is_empty() {
            self.status_is_error = true;
            self.status_message = Some("Lütfen katılmak için bir Oda Kodu girin!".to_string());
            return;
        }
        self.status_is_error = false;
        let proto_lbl = match self.join_protocol {
            TransportProtocol::Udp => "UDP",
            TransportProtocol::Tcp => "TCP",
        };
        self.status_message = Some(format!("Odaya bağlanılıyor ({code} · {proto_lbl})..."));
        self.hosted_share_addr = None;
        self.hosted_local_port = None;
        self.net.join_room(
            self.join_addr_input.clone(),
            code,
            self.effective_player_name(),
            self.join_protocol,
        );
    }

    pub fn request_rematch(&mut self) {
        self.vfx.borrow_mut().reset();
        self.interpolator.reset();
        self.round_summary = None;
        self.spectate_target_id = None;
        self.net.send(ClientMessage::RequestRematch);
    }

    pub fn return_to_lobby(&mut self) {
        self.clear_held_keys();
        self.vfx.borrow_mut().reset();
        self.interpolator.reset();
        self.round_summary = None;
        self.spectate_target_id = None;
        if self.net.is_connected() {
            self.net.send(ClientMessage::ReturnToLobby);
            if self.lobby.is_some() {
                self.screen = AppScreen::Lobby;
            } else {
                self.leave_to_main_menu();
            }
        } else {
            self.screen = AppScreen::MainMenu;
        }
    }

    pub fn leave_to_main_menu(&mut self) {
        self.clear_held_keys();
        self.net.disconnect();
        self.screen = AppScreen::MainMenu;
        self.lobby = None;
        self.arena = None;
        self.auth_snapshot = None;
        self.round_summary = None;
        self.spectate_target_id = None;
        self.local_player_id = None;
        self.hosted_share_addr = None;
        self.hosted_local_port = None;
        self.auto_start_pending = false;
        self.status_message = None;
        self.status_is_error = false;
        self.vfx.borrow_mut().reset();
        self.interpolator.reset();
    }

    pub fn copy_to_clipboard(
        &mut self,
        text: String,
        target: CopiedTarget,
        cx: &mut Context<Self>,
    ) {
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        self.copied_feedback = Some((target, Instant::now()));
    }

    pub fn is_copied_active(&self, target: CopiedTarget) -> bool {
        self.copied_feedback
            .map(|(t, at)| t == target && at.elapsed() < Duration::from_millis(1500))
            .unwrap_or(false)
    }

    pub fn paste_into_field(&mut self, field: ActiveTextField, raw: &str, replace_all: bool) {
        let trimmed = raw.trim();
        let max_len = match field {
            ActiveTextField::PlayerName => 18,
            ActiveTextField::HostPort => 5,
            ActiveTextField::JoinAddr => 64,
            ActiveTextField::JoinCode => 8,
        };
        let target = self.field_mut(field);
        if replace_all {
            target.clear();
        }
        for c in trimmed.chars() {
            if c.is_control() || target.chars().count() >= max_len {
                continue;
            }
            match field {
                ActiveTextField::HostPort => {
                    if c.is_ascii_digit() {
                        target.push(c);
                    }
                }
                ActiveTextField::JoinCode => {
                    if c.is_ascii_alphanumeric() {
                        target.push(c.to_ascii_uppercase());
                    }
                }
                ActiveTextField::JoinAddr => {
                    if !c.is_whitespace() {
                        target.push(c);
                    }
                }
                ActiveTextField::PlayerName => {
                    target.push(c);
                }
            }
        }
    }

    fn is_local_player_dead_in_match(&self) -> bool {
        if self.screen != AppScreen::InMatch {
            return false;
        }
        let Some(snap) = &self.auth_snapshot else {
            return false;
        };
        if snap.phase != MatchPhase::Playing {
            return false;
        }
        let Some(my_id) = self.local_player_id.as_deref() else {
            return false;
        };
        snap.tanks
            .iter()
            .find(|t| t.id == my_id)
            .map(|t| !t.alive)
            .unwrap_or(false)
    }

    /// All living tank IDs ordered with living teammates first (2v2), then other living tanks.
    fn spectatable_tank_ids(&self) -> Vec<String> {
        let Some(snap) = &self.auth_snapshot else {
            return Vec::new();
        };
        let my_team = self
            .local_player_id
            .as_deref()
            .and_then(|id| snap.tanks.iter().find(|t| t.id == id))
            .map(|t| t.team);

        let mut allies = Vec::new();
        let mut others = Vec::new();
        for tank in &snap.tanks {
            if !tank.alive {
                continue;
            }
            if let Some(team) = my_team {
                if team.is_ally_of(tank.team) {
                    allies.push(tank.id.clone());
                    continue;
                }
            }
            others.push(tank.id.clone());
        }
        allies.extend(others);
        allies
    }

    fn ensure_valid_spectate_target(&mut self) {
        if !self.is_local_player_dead_in_match() {
            self.spectate_target_id = None;
            return;
        }
        let candidates = self.spectatable_tank_ids();
        if candidates.is_empty() {
            self.spectate_target_id = None;
            return;
        }
        let still_valid = self
            .spectate_target_id
            .as_ref()
            .map(|id| candidates.iter().any(|c| c == id))
            .unwrap_or(false);
        if !still_valid {
            self.spectate_target_id = Some(candidates[0].clone());
        }
    }

    pub fn cycle_spectate(&mut self, delta: isize) {
        let candidates = self.spectatable_tank_ids();
        if candidates.is_empty() {
            self.spectate_target_id = None;
            return;
        }
        let cur_idx = self
            .spectate_target_id
            .as_ref()
            .and_then(|id| candidates.iter().position(|c| c == id))
            .unwrap_or(0);
        let len = candidates.len() as isize;
        let next_idx = ((cur_idx as isize + delta).rem_euclid(len)) as usize;
        self.spectate_target_id = Some(candidates[next_idx].clone());
    }

    fn clear_held_keys(&mut self) {
        self.input.clear_all();
    }

    fn on_focus_lost(&mut self) {
        let had_input = self.input.clear_all();
        if had_input && self.screen == AppScreen::InMatch {
            let mouse_world = self
                .input
                .mouse_screen
                .map(|p| self.camera.borrow().screen_to_world(p));
            self.send_player_input_if_due(mouse_world, true);
        }
    }

    fn current_mouse_world(&self) -> Option<(f32, f32)> {
        self.input
            .mouse_screen
            .map(|p| self.camera.borrow().screen_to_world(p))
    }

    fn release_mouse_fire(&mut self) {
        let was_firing = self.input.is_fire_held();
        self.input.mouse_fire_held = false;
        if was_firing && !self.input.is_fire_held() && self.screen == AppScreen::InMatch {
            let mouse_world = self.current_mouse_world();
            self.send_player_input_if_due(mouse_world, true);
        }
    }

    fn poll_network_events(&mut self) {
        let events = self.net.drain_events();
        for ev in events {
            match ev {
                NetEvent::Connected {
                    is_host_server,
                    share_addr,
                    local_port,
                    auto_start_match,
                } => {
                    self.auto_start_pending = auto_start_match;
                    self.hosted_share_addr = if is_host_server && !auto_start_match {
                        share_addr
                    } else {
                        None
                    };
                    self.hosted_local_port = if is_host_server && !auto_start_match {
                        local_port
                    } else {
                        None
                    };
                    self.status_message = None;
                    self.status_is_error = false;
                }
                NetEvent::ServerMsg(msg) => self.handle_server_message(msg),
                NetEvent::Disconnected(reason) => {
                    self.clear_held_keys();
                    self.screen = AppScreen::MainMenu;
                    self.lobby = None;
                    self.arena = None;
                    self.auth_snapshot = None;
                    self.round_summary = None;
                    self.hosted_share_addr = None;
                    self.hosted_local_port = None;
                    self.auto_start_pending = false;
                    self.status_is_error = true;
                    self.status_message = Some(reason);
                }
                NetEvent::Error(err) => {
                    self.status_is_error = true;
                    self.status_message = Some(err);
                }
            }
        }

        // Consume overwrite-latest snapshot slot (zero stale queue buildup)
        if let Some((snapshot, recv_time)) = self.net.take_latest_snapshot() {
            self.vfx.borrow_mut().synthesize_treads_from_snapshot(&snapshot);
            if snapshot.phase == MatchPhase::Playing {
                self.round_summary = None;
            }
            self.interpolator.on_new_snapshot(&snapshot, recv_time);
            self.auth_snapshot = Some(snapshot);
        }
    }

    fn handle_server_message(&mut self, msg: ServerMessage) {
        match msg {
            ServerMessage::RoomJoined {
                player_id, lobby, ..
            } => {
                self.local_player_id = Some(player_id);
                self.lobby = Some(lobby);
                self.status_message = None;
                self.status_is_error = false;
                if self.auto_start_pending {
                    self.auto_start_pending = false;
                    self.net.send(ClientMessage::StartMatch);
                } else {
                    self.screen = AppScreen::Lobby;
                }
            }
            ServerMessage::LobbyUpdate { lobby } => {
                let in_match = lobby.in_match;
                self.lobby = Some(lobby);
                if !in_match && self.screen == AppScreen::InMatch {
                    self.screen = AppScreen::Lobby;
                    self.round_summary = None;
                    self.vfx.borrow_mut().reset();
                    self.interpolator.reset();
                }
            }
            ServerMessage::MatchStarted {
                arena,
                lobby,
                snapshot,
            } => {
                self.input.clear_fire();
                self.vfx.borrow_mut().reset();
                self.interpolator.reset();
                self.interpolator.on_new_snapshot(&snapshot, Instant::now());
                {
                    let mut cam = self.camera.borrow_mut();
                    cam.cam_x = arena.world_width * 0.5;
                    cam.cam_y = arena.world_height * 0.5;
                    cam.shake = 0.0;
                }
                self.arena = Some(Arc::new(arena));
                self.lobby = Some(lobby);
                self.auth_snapshot = Some(snapshot);
                self.round_summary = None;
                self.spectate_target_id = None;
                self.screen = AppScreen::InMatch;
                self.status_message = None;
            }
            ServerMessage::Snapshot { snapshot } => {
                self.vfx.borrow_mut().synthesize_treads_from_snapshot(&snapshot);
                if snapshot.phase == MatchPhase::Playing {
                    self.round_summary = None;
                }
                self.interpolator.on_new_snapshot(&snapshot, Instant::now());
                self.auth_snapshot = Some(snapshot);
            }
            ServerMessage::Events { events, .. } => {
                let mut cam = self.camera.borrow_mut();
                self.vfx
                    .borrow_mut()
                    .ingest_events(&events, self.local_player_id.as_deref(), &mut cam);
            }
            ServerMessage::RoundOver { summary } => {
                if self.input.clear_fire() && self.screen == AppScreen::InMatch {
                    let mouse_world = self.current_mouse_world();
                    self.send_player_input_if_due(mouse_world, true);
                }
                self.round_summary = Some(summary);
            }
            ServerMessage::Error { message, .. } => {
                self.status_is_error = true;
                self.status_message = Some(message);
            }
        }
    }

    fn send_player_input_if_due(&mut self, mouse_world: Option<(f32, f32)>, force_now: bool) {
        let now = Instant::now();
        if !force_now
            && !self.input.fire_latched
            && now.duration_since(self.last_input_send) < Duration::from_millis(16)
        {
            return;
        }
        self.last_input_send = now;

        let throttle = (if self.input.up { 1.0 } else { 0.0 })
            - (if self.input.down { 1.0 } else { 0.0 });
        let steer = (if self.input.right { 1.0 } else { 0.0 })
            - (if self.input.left { 1.0 } else { 0.0 });

        let (aim_x, aim_y) = mouse_world.unwrap_or_else(|| {
            self.auth_snapshot
                .as_ref()
                .and_then(|s| {
                    self.local_player_id
                        .as_deref()
                        .and_then(|id| s.tanks.iter().find(|t| t.id == id))
                })
                .map(|t| (t.x + t.turret_angle.cos() * 200.0, t.y + t.turret_angle.sin() * 200.0))
                .unwrap_or((900.0, 550.0))
        });

        let fire = self.input.is_fire_held() || self.input.fire_latched;
        self.input.fire_latched = false;
        self.input.input_seq = self.input.input_seq.wrapping_add(1);

        self.net.send(ClientMessage::Input {
            input: PlayerInput {
                seq: self.input.input_seq,
                throttle,
                steer,
                aim_x,
                aim_y,
                fire,
            },
        });
    }

    fn next_shake_offset(&mut self, shake: f32) -> (f32, f32) {
        if shake <= 0.05 {
            return (0.0, 0.0);
        }
        let mut x = self.shake_seed;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        let rx = (x as f32 / u32::MAX as f32) - 0.5;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        let ry = (x as f32 / u32::MAX as f32) - 0.5;
        self.shake_seed = x;
        (rx * shake, ry * shake)
    }

    fn compute_aim_preview(&self, snapshot: &WorldSnapshot) -> Option<ShotPreview> {
        if !self.show_overlay {
            return None;
        }
        let arena = self.arena.as_ref()?;
        let my_id = self.local_player_id.as_deref()?;
        let me = snapshot.tanks.iter().find(|t| t.id == my_id && t.alive)?;
        Some(preview_turret_shot(
            me,
            &snapshot.tanks,
            &arena.obstacles,
            1350.0,
        ))
    }

    fn handle_text_input_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) -> bool {
        let Some(field) = self.active_field else {
            return false;
        };

        let key_lower = event.keystroke.key.to_lowercase();
        let ctrl = event.keystroke.modifiers.control || event.keystroke.modifiers.platform;

        if ctrl {
            match key_lower.as_str() {
                "a" => {
                    self.field_select_all = true;
                    return true;
                }
                "c" => {
                    let val = self.field_mut(field).clone();
                    cx.write_to_clipboard(ClipboardItem::new_string(val));
                    return true;
                }
                "x" => {
                    let val = self.field_mut(field).clone();
                    cx.write_to_clipboard(ClipboardItem::new_string(val));
                    self.field_mut(field).clear();
                    self.field_select_all = false;
                    return true;
                }
                "v" => {
                    if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                        let replace = self.field_select_all;
                        self.field_select_all = false;
                        self.paste_into_field(field, &text, replace);
                    }
                    return true;
                }
                _ => return false,
            }
        }

        match key_lower.as_str() {
            "escape" | "enter" => {
                self.active_field = None;
                self.field_select_all = false;
                return true;
            }
            "tab" => {
                self.field_select_all = false;
                self.active_field = Some(match field {
                    ActiveTextField::PlayerName => ActiveTextField::HostPort,
                    ActiveTextField::HostPort => ActiveTextField::JoinAddr,
                    ActiveTextField::JoinAddr => ActiveTextField::JoinCode,
                    ActiveTextField::JoinCode => ActiveTextField::PlayerName,
                });
                return true;
            }
            "backspace" => {
                if self.field_select_all {
                    self.field_mut(field).clear();
                    self.field_select_all = false;
                } else {
                    self.field_mut(field).pop();
                }
                return true;
            }
            _ => {}
        }

        if let Some(ch_str) = &event.keystroke.key_char {
            let replace = self.field_select_all;
            self.field_select_all = false;
            if replace {
                self.field_mut(field).clear();
            }
            let max_len = match field {
                ActiveTextField::PlayerName => 18,
                ActiveTextField::HostPort => 5,
                ActiveTextField::JoinAddr => 64,
                ActiveTextField::JoinCode => 8,
            };

            let target = self.field_mut(field);
            for c in ch_str.chars() {
                if c.is_control() || target.chars().count() >= max_len {
                    continue;
                }
                match field {
                    ActiveTextField::HostPort => {
                        if c.is_ascii_digit() {
                            target.push(c);
                        }
                    }
                    ActiveTextField::JoinCode => {
                        if c.is_ascii_alphanumeric() {
                            target.push(c.to_ascii_uppercase());
                        }
                    }
                    ActiveTextField::JoinAddr => {
                        if !c.is_whitespace() {
                            target.push(c);
                        }
                    }
                    ActiveTextField::PlayerName => {
                        target.push(c);
                    }
                }
            }
            return true;
        }

        false
    }

    fn field_mut(&mut self, field: ActiveTextField) -> &mut String {
        match field {
            ActiveTextField::PlayerName => &mut self.player_name,
            ActiveTextField::HostPort => &mut self.host_port_input,
            ActiveTextField::JoinAddr => &mut self.join_addr_input,
            ActiveTextField::JoinCode => &mut self.join_code_input,
        }
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key_lower = event.keystroke.key.to_lowercase();

        // Global fullscreen toggle: F11 or Alt+Enter
        if key_lower == "f11" || (event.keystroke.modifiers.alt && key_lower == "enter") {
            window.toggle_fullscreen();
            cx.notify();
            return;
        }

        if self.screen != AppScreen::InMatch && self.handle_text_input_key(event, cx) {
            cx.notify();
            return;
        }

        if self.screen != AppScreen::InMatch {
            return;
        }

        // Spectator camera switching while dead in an active round
        if self.is_local_player_dead_in_match() {
            match key_lower.as_str() {
                "q" | "left" => {
                    self.cycle_spectate(-1);
                    cx.notify();
                    return;
                }
                "e" | "right" => {
                    self.cycle_spectate(1);
                    cx.notify();
                    return;
                }
                _ => {}
            }
        }

        if is_space_key(&event.keystroke) {
            let round_over = self
                .auth_snapshot
                .as_ref()
                .map(|s| s.phase == MatchPhase::RoundOver)
                .unwrap_or(false);
            if !round_over && !self.is_local_player_dead_in_match() {
                self.input.space_fire_held = true;
                if !event.is_held {
                    self.input.fire_latched = true;
                    let mouse_world = self.current_mouse_world();
                    self.send_player_input_if_due(mouse_world, true);
                }
            }
            return;
        }

        match key_lower.as_str() {
            "w" | "up" => self.input.up = true,
            "s" | "down" => self.input.down = true,
            "a" | "left" => self.input.left = true,
            "d" | "right" => self.input.right = true,
            "t" => {
                self.show_overlay = !self.show_overlay;
                cx.notify();
            }
            "r" => {
                let round_over = self
                    .auth_snapshot
                    .as_ref()
                    .map(|s| s.phase == MatchPhase::RoundOver)
                    .unwrap_or(false);
                if round_over {
                    self.request_rematch();
                    cx.notify();
                }
            }
            "escape" => {
                self.return_to_lobby();
                cx.notify();
            }
            _ => {}
        }
    }

    fn on_key_up(&mut self, event: &KeyUpEvent, _window: &mut Window, _cx: &mut Context<Self>) {
        if is_space_key(&event.keystroke) {
            let was_firing = self.input.is_fire_held();
            self.input.space_fire_held = false;
            if was_firing && !self.input.is_fire_held() && self.screen == AppScreen::InMatch {
                let mouse_world = self.current_mouse_world();
                self.send_player_input_if_due(mouse_world, true);
            }
            return;
        }

        let key = event.keystroke.key.to_lowercase();
        match key.as_str() {
            "w" | "up" => self.input.up = false,
            "s" | "down" => self.input.down = false,
            "a" | "left" => self.input.left = false,
            "d" | "right" => self.input.right = false,
            _ => {}
        }
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        self.input.mouse_screen = Some(event.position);
        // Self-heal if Left mouse release happened outside window or over a HUD button
        if self.input.mouse_fire_held && event.pressed_button != Some(MouseButton::Left) {
            self.release_mouse_fire();
        }
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.input.mouse_screen = Some(event.position);
        if self.screen == AppScreen::InMatch {
            if !self.focus_handle.is_focused(window) {
                self.focus_handle.focus(window, cx);
            }
            let round_over = self
                .auth_snapshot
                .as_ref()
                .map(|s| s.phase == MatchPhase::RoundOver)
                .unwrap_or(false);
            if self.is_local_player_dead_in_match() {
                self.cycle_spectate(1);
            } else if !round_over {
                self.input.mouse_fire_held = true;
                self.input.fire_latched = true;
                let mouse_world = Some(self.camera.borrow().screen_to_world(event.position));
                self.send_player_input_if_due(mouse_world, true);
            }
            cx.notify();
        }
    }

    fn on_mouse_up(
        &mut self,
        event: &MouseUpEvent,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        self.input.mouse_screen = Some(event.position);
        self.release_mouse_fire();
    }

    fn on_mouse_up_out(
        &mut self,
        _event: &MouseUpEvent,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) {
        self.release_mouse_fire();
    }
}

impl Render for IronAngleApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = Instant::now();
        let raw_dt = now.duration_since(self.last_frame).as_secs_f32();
        let dt = raw_dt.clamp(0.001, 0.05);
        self.last_frame = now;

        // Rolling FPS counter (updated every ~0.25s)
        self.fps_accum_secs += raw_dt;
        self.fps_frame_count += 1;
        if self.fps_accum_secs >= 0.25 {
            let measured = (self.fps_frame_count as f32 / self.fps_accum_secs).round() as u32;
            self.fps_display = measured.clamp(1, 999);
            self.fps_accum_secs = 0.0;
            self.fps_frame_count = 0;
        }

        if !window.is_window_active() {
            self.on_focus_lost();
        }

        self.poll_network_events();
        self.ensure_valid_spectate_target();

        // Clear expired clipboard toast
        let has_copied_toast = self
            .copied_feedback
            .map(|(_, at)| at.elapsed() < Duration::from_millis(1500))
            .unwrap_or(false);
        if !has_copied_toast {
            self.copied_feedback = None;
        }

        // Smooth vsync animation loop via GPUI's native request_animation_frame
        if self.screen == AppScreen::InMatch
            || self.screen == AppScreen::Lobby
            || self.net.is_connected()
            || has_copied_toast
            || (self.status_message.is_some() && !self.status_is_error)
        {
            window.request_animation_frame();
        }

        let is_fullscreen = window.is_fullscreen();

        let content = match self.screen {
            AppScreen::MainMenu => render_main_menu(self, is_fullscreen, cx).into_any_element(),
            AppScreen::Lobby => {
                if let Some(lobby) = self.lobby.clone() {
                    render_lobby_waiting_room(self, &lobby, is_fullscreen, cx).into_any_element()
                } else {
                    render_main_menu(self, is_fullscreen, cx).into_any_element()
                }
            }
            AppScreen::InMatch => {
                let mouse_world = self
                    .input
                    .mouse_screen
                    .map(|p| self.camera.borrow().screen_to_world(p));

                let visual_snapshot = self
                    .auth_snapshot
                    .as_ref()
                    .map(|auth| Arc::new(self.interpolator.produce_smoothed(auth, dt, now)));

                let spectating = self.is_local_player_dead_in_match();
                let focus_tank_id = if spectating {
                    self.spectate_target_id.as_deref()
                } else {
                    self.local_player_id.as_deref()
                };

                if let Some(ref snap) = visual_snapshot {
                    self.camera.borrow_mut().update_tracking(
                        dt,
                        snap,
                        focus_tank_id,
                        mouse_world,
                        !spectating,
                    );
                    self.vfx.borrow_mut().update(dt);
                    if snap.phase == MatchPhase::Playing && !spectating {
                        self.send_player_input_if_due(mouse_world, false);
                    }
                }

                if let (Some(arena), Some(snapshot)) = (self.arena.clone(), visual_snapshot) {
                    let aim_preview = self.compute_aim_preview(&snapshot);
                    let shake_amt = self.camera.borrow().shake;
                    let shake_offset = self.next_shake_offset(shake_amt);

                    let render_data = ArenaRenderData {
                        arena,
                        snapshot: Arc::clone(&snapshot),
                        local_player_id: self.local_player_id.clone(),
                        mouse_world: if spectating { None } else { mouse_world },
                        aim_preview: aim_preview.clone(),
                        show_overlay: self.show_overlay,
                        vfx: Rc::clone(&self.vfx),
                        shake_offset,
                    };

                    div()
                        .relative()
                        .size_full()
                        .bg(rgb(0x0b0f14))
                        .child(render_arena_canvas(Rc::clone(&self.camera), render_data))
                        .child(render_hud_overlay(
                            self,
                            &snapshot,
                            aim_preview.as_ref(),
                            is_fullscreen,
                            cx,
                        ))
                        .into_any_element()
                } else {
                    div()
                        .size_full()
                        .bg(rgb(0x0b0f14))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(rgb(0xe2e8f0))
                        .child("Arena yükleniyor...")
                        .into_any_element()
                }
            }
        };

        div()
            .size_full()
            .bg(rgb(0x0b0f14))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::on_key_down))
            .on_key_up(cx.listener(Self::on_key_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up_out))
            .child(content)
    }
}

fn main() {
    let quick_play = std::env::args().any(|a| a == "--quick-play");

    gpui_platform::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(1180.0), px(680.0)), cx);

            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("IRON ANGLE — 2.5D Taktiksel Tank Arenası".into()),
                        ..Default::default()
                    }),
                    focus: true,
                    show: true,
                    ..Default::default()
                },
                move |window, cx| {
                    cx.new(|cx| {
                        let mut app = IronAngleApp::new(window, cx);
                        if quick_play {
                            app.start_singleplayer();
                        }
                        app
                    })
                },
            )
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}
