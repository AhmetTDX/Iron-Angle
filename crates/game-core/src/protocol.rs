use serde::{Deserialize, Serialize};

use crate::config::ArenaConfig;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameMode {
    OneVsOne,
    TwoVsTwo,
    FreeForAll,
}

impl Default for GameMode {
    fn default() -> Self {
        Self::OneVsOne
    }
}

impl GameMode {
    pub const fn max_players(self) -> u8 {
        match self {
            GameMode::OneVsOne => 2,
            GameMode::TwoVsTwo => 4,
            GameMode::FreeForAll => 6,
        }
    }

    pub const fn label_tr(self) -> &'static str {
        match self {
            GameMode::OneVsOne => "1v1 Düello",
            GameMode::TwoVsTwo => "2v2 Takım",
            GameMode::FreeForAll => "Herkes Tek (FFA)",
        }
    }

    pub const fn is_team_mode(self) -> bool {
        matches!(self, GameMode::OneVsOne | GameMode::TwoVsTwo)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", content = "slot", rename_all = "snake_case")]
pub enum Team {
    Blue,
    Red,
    Free(u8),
}

impl Team {
    /// Returns true if two teams are allied (same team in 1v1/2v2; never allied in FFA).
    pub const fn is_ally_of(self, other: Team) -> bool {
        matches!((self, other), (Team::Blue, Team::Blue) | (Team::Red, Team::Red))
    }

    pub const fn label_tr(self) -> &'static str {
        match self {
            Team::Blue => "Mavi Takım",
            Team::Red => "Kırmızı Takım",
            Team::Free(_) => "Serbest",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

impl Default for Difficulty {
    fn default() -> Self {
        Self::Medium
    }
}

impl Difficulty {
    pub const fn label_tr(self) -> &'static str {
        match self {
            Difficulty::Easy => "Kolay",
            Difficulty::Medium => "Orta",
            Difficulty::Hard => "Zor",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArmorFace {
    Front,
    Side,
    Rear,
}

impl ArmorFace {
    pub const fn label_tr(self) -> &'static str {
        match self {
            ArmorFace::Front => "ÖN ZIRH",
            ArmorFace::Side => "YAN ZIRH",
            ArmorFace::Rear => "ARKA ZIRH",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct PlayerInput {
    pub seq: u32,
    pub throttle: f32,
    pub steer: f32,
    pub aim_x: f32,
    pub aim_y: f32,
    pub fire: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomConfig {
    pub mode: GameMode,
    pub bot_fill: bool,
    pub difficulty: Difficulty,
    pub friendly_fire: bool,
    pub max_players: u8,
}

impl RoomConfig {
    pub fn for_mode(mode: GameMode) -> Self {
        Self {
            mode,
            bot_fill: true,
            difficulty: Difficulty::Medium,
            friendly_fire: false,
            max_players: mode.max_players(),
        }
    }
}

impl Default for RoomConfig {
    fn default() -> Self {
        Self::for_mode(GameMode::OneVsOne)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LobbyPlayer {
    pub id: String,
    pub name: String,
    pub team: Team,
    pub ready: bool,
    pub is_host: bool,
    pub is_bot: bool,
    pub connected: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LobbyState {
    pub room_code: String,
    pub host_id: String,
    pub config: RoomConfig,
    pub players: Vec<LobbyPlayer>,
    pub in_match: bool,
    pub round: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    CreateRoom {
        player_name: String,
        config: RoomConfig,
    },
    JoinRoom {
        room_code: String,
        player_name: String,
    },
    SetTeam {
        team: Team,
    },
    SetReady {
        ready: bool,
    },
    SetMode {
        mode: GameMode,
    },
    UpdateConfig {
        config: RoomConfig,
    },
    StartMatch,
    Input {
        input: PlayerInput,
    },
    RequestRematch,
    ReturnToLobby,
    LeaveRoom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    RoomJoined {
        room_code: String,
        player_id: String,
        lobby: LobbyState,
    },
    LobbyUpdate {
        lobby: LobbyState,
    },
    MatchStarted {
        arena: ArenaConfig,
        lobby: LobbyState,
        snapshot: WorldSnapshot,
    },
    Snapshot {
        snapshot: WorldSnapshot,
    },
    Events {
        tick: u64,
        events: Vec<CombatEvent>,
    },
    RoundOver {
        summary: RoundSummary,
    },
    Error {
        code: String,
        message: String,
    },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TankStats {
    pub shots_fired: u32,
    pub pens: u32,
    pub kills: u32,
    pub ricochets_deflected: u32,
    pub damage_blocked: i32,
    pub damage_dealt: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TankSnapshot {
    pub id: String,
    pub name: String,
    pub team: Team,
    pub is_bot: bool,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub speed: f32,
    pub hull_angle: f32,
    pub turret_angle: f32,
    pub hp: i32,
    pub max_hp: i32,
    pub alive: bool,
    pub reload_timer: f32,
    pub recoil: f32,
    pub hit_flash: f32,
    pub ricochet_flash: f32,
    pub ai_state_label: String,
    pub stats: TankStats,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShellSnapshot {
    pub id: u64,
    pub owner_id: String,
    pub owner_team: Team,
    pub x: f32,
    pub y: f32,
    pub prev_x: f32,
    pub prev_y: f32,
    pub vx: f32,
    pub vy: f32,
    pub bounces: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchPhase {
    Playing,
    RoundOver,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Winner {
    Team { team: Team },
    Player { player_id: String, name: String },
    Draw,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaderboardEntry {
    pub player_id: String,
    pub name: String,
    pub team: Team,
    pub is_bot: bool,
    pub alive: bool,
    pub hp: i32,
    pub max_hp: i32,
    pub kills: u32,
    pub damage_dealt: i32,
    pub damage_blocked: i32,
    pub ricochets_deflected: u32,
    pub score: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Scoreboard {
    pub blue_score: u32,
    pub red_score: u32,
    pub entries: Vec<LeaderboardEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoundSummary {
    pub round: u32,
    pub mode: GameMode,
    pub winner: Winner,
    pub scoreboard: Scoreboard,
    pub duration_secs: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldSnapshot {
    pub tick: u64,
    pub time: f32,
    pub round: u32,
    pub mode: GameMode,
    pub phase: MatchPhase,
    pub world_width: f32,
    pub world_height: f32,
    pub winner: Option<Winner>,
    pub tanks: Vec<TankSnapshot>,
    pub shells: Vec<ShellSnapshot>,
    pub scoreboard: Scoreboard,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CombatEvent {
    Tread {
        tank_id: String,
        x: f32,
        y: f32,
        angle: f32,
    },
    Fired {
        tank_id: String,
        x: f32,
        y: f32,
        angle: f32,
    },
    Penetration {
        x: f32,
        y: f32,
        nx: f32,
        ny: f32,
        target_id: String,
        shooter_id: String,
        face: ArmorFace,
        damage: i32,
        is_crit: bool,
        impact_angle_deg: i32,
        effective_armor: i32,
        shell_pen: i32,
    },
    Ricochet {
        x: f32,
        y: f32,
        nx: f32,
        ny: f32,
        refl_x: f32,
        refl_y: f32,
        target_id: String,
        shooter_id: String,
        face: ArmorFace,
        impact_angle_deg: i32,
        effective_armor: i32,
        shell_pen: i32,
        is_auto: bool,
    },
    NonPen {
        x: f32,
        y: f32,
        nx: f32,
        ny: f32,
        target_id: String,
        shooter_id: String,
        face: ArmorFace,
        impact_angle_deg: i32,
        effective_armor: i32,
        shell_pen: i32,
    },
    WallRicochet {
        x: f32,
        y: f32,
        nx: f32,
        ny: f32,
        refl_x: f32,
        refl_y: f32,
        impact_angle_deg: i32,
    },
    WallHit {
        x: f32,
        y: f32,
        nx: f32,
        ny: f32,
    },
    Destroyed {
        tank_id: String,
        killer_id: Option<String>,
        x: f32,
        y: f32,
    },
    RoundOver {
        summary: RoundSummary,
    },
}

impl CombatEvent {
    /// Returns true for high-value combat events suitable for network broadcast
    /// (excludes high-frequency decorative tread marks).
    pub const fn is_network_event(&self) -> bool {
        !matches!(self, CombatEvent::Tread { .. })
    }
}
