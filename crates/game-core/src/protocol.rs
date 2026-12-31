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
pub enum MapId {
    SteelArena,
    TripleBridges,
    CitySquare,
    DesertDunes,
}

impl Default for MapId {
    fn default() -> Self {
        Self::SteelArena
    }
}

impl MapId {
    pub const ALL: [MapId; 4] = [
        MapId::SteelArena,
        MapId::TripleBridges,
        MapId::CitySquare,
        MapId::DesertDunes,
    ];

    pub const fn label_tr(self) -> &'static str {
        match self {
            MapId::SteelArena => "Çelik Arena",
            MapId::TripleBridges => "Üçüz Köprüler",
            MapId::CitySquare => "Şehir Meydanı",
            MapId::DesertDunes => "Çöl Fırtınası",
        }
    }

    pub const fn subtitle_tr(self) -> &'static str {
        match self {
            MapId::SteelArena => "Endüstriyel Siperler",
            MapId::TripleBridges => "Nehir, 3 Köprü & Çimen",
            MapId::CitySquare => "Caddeler, Binalar & Çeşme",
            MapId::DesertDunes => "Kum Tepeleri, Vaha & Siperler",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Nation {
    Turkey,
    Russia,
    Usa,
    Germany,
    Uk,
}

impl Default for Nation {
    fn default() -> Self {
        Self::Turkey
    }
}

impl Nation {
    pub const ALL: [Nation; 5] = [
        Nation::Turkey,
        Nation::Russia,
        Nation::Usa,
        Nation::Germany,
        Nation::Uk,
    ];

    pub const fn code(self) -> &'static str {
        match self {
            Nation::Turkey => "TR",
            Nation::Russia => "RU",
            Nation::Usa => "US",
            Nation::Germany => "DE",
            Nation::Uk => "UK",
        }
    }

    pub const fn label_tr(self) -> &'static str {
        match self {
            Nation::Turkey => "Türkiye",
            Nation::Russia => "Rusya",
            Nation::Usa => "ABD",
            Nation::Germany => "Almanya",
            Nation::Uk => "İngiltere",
        }
    }

    pub const fn tanks(self) -> [TankModelId; 6] {
        match self {
            Nation::Turkey => [
                TankModelId::TrM48A5T2,
                TankModelId::TrM60A3Tts,
                TankModelId::TrLeopard1A3,
                TankModelId::TrM60Tm,
                TankModelId::TrLeopard2A4,
                TankModelId::TrAltay,
            ],
            Nation::Russia => [
                TankModelId::RuT55Am,
                TankModelId::RuT72Ab,
                TankModelId::RuT62M,
                TankModelId::RuT72B3M,
                TankModelId::RuT80U,
                TankModelId::RuT90MProryv,
            ],
            Nation::Usa => [
                TankModelId::UsM48A5Patton,
                TankModelId::UsM60A3Tts,
                TankModelId::UsM60A1Aos,
                TankModelId::UsM1A1Sa,
                TankModelId::UsM1A1Abrams,
                TankModelId::UsM1A2Sepv3,
            ],
            Nation::Germany => [
                TankModelId::DeLeopard1A1,
                TankModelId::DeLeopard1A5,
                TankModelId::DeLeopard1A3,
                TankModelId::DeLeopard2A5,
                TankModelId::DeLeopard2A4,
                TankModelId::DeLeopard2A7Plus,
            ],
            Nation::Uk => [
                TankModelId::UkCenturionMk10,
                TankModelId::UkChieftainMk10,
                TankModelId::UkVickersMbtMk3,
                TankModelId::UkChallenger2,
                TankModelId::UkChallenger1,
                TankModelId::UkChallenger3,
            ],
        }
    }

    pub const fn light_ifvs(self) -> [TankModelId; 2] {
        match self {
            Nation::Turkey => [TankModelId::TrAcv15Aic, TankModelId::TrParsIv8x8],
            Nation::Russia => [TankModelId::RuBmp2m, TankModelId::RuBtr90],
            Nation::Usa => [TankModelId::UsM3a3Bradley, TankModelId::UsStrykerM1134],
            Nation::Germany => [TankModelId::DeMarder1a3, TankModelId::DeWiesel1a2Tow],
            Nation::Uk => [TankModelId::UkFv510Warrior, TankModelId::UkAjax],
        }
    }

    pub const fn all_vehicles(self) -> [TankModelId; 8] {
        let m = self.tanks();
        let l = self.light_ifvs();
        [m[0], m[1], m[2], l[0], m[3], m[4], l[1], m[5]]
    }

    pub const fn tank_for_tier(self, tier: u8) -> TankModelId {
        let idx = match tier {
            1 => 0,
            2 => 1,
            3 => 2,
            4 => 3,
            5 => 4,
            _ => 5,
        };
        self.tanks()[idx]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TankClass {
    #[default]
    Mbt,
    LightIfv,
}

impl TankClass {
    pub const fn label_tr(self) -> &'static str {
        match self {
            TankClass::Mbt => "MBT",
            TankClass::LightIfv => "Hafif & ATGM",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GuidanceKind {
    WireGuided,
    LaserGuided,
}

impl GuidanceKind {
    pub const fn label_tr(self) -> &'static str {
        match self {
            GuidanceKind::WireGuided => "TELLİ",
            GuidanceKind::LaserGuided => "LAZER",
        }
    }
}

/// Visual chassis/turret archetype used by the 2.5D renderer (15 authentic real-life MBT
/// families + tracked/wheeled IFV archetypes) while keeping exact physical collision dimensions identical.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TankVisualStyle {
    M48Patton,
    M60Patton,
    M60TmSabra,
    Abrams,
    SovietEarly,
    T72Series,
    T80U,
    T90MProryv,
    Leopard1,
    Leopard2A4,
    Leopard2Arrow,
    Altay,
    CenturionVickers,
    Chieftain,
    Challenger,
    LightIfvTracked,
    LightIfvWheeled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TankModelId {
    // Turkey (TR) — Tier 1..=6
    TrM48A5T2,
    TrM60A3Tts,
    TrLeopard1A3,
    TrM60Tm,
    TrLeopard2A4,
    TrAltay,
    // Russia (RU) — Tier 1..=6
    RuT55Am,
    RuT72Ab,
    RuT62M,
    RuT72B3M,
    RuT80U,
    RuT90MProryv,
    // USA (US) — Tier 1..=6
    UsM48A5Patton,
    UsM60A3Tts,
    UsM60A1Aos,
    UsM1A1Sa,
    UsM1A1Abrams,
    UsM1A2Sepv3,
    // Germany (DE) — Tier 1..=6
    DeLeopard1A1,
    DeLeopard1A5,
    DeLeopard1A3,
    DeLeopard2A5,
    DeLeopard2A4,
    DeLeopard2A7Plus,
    // United Kingdom (UK) — Tier 1..=6
    UkCenturionMk10,
    UkChieftainMk10,
    UkVickersMbtMk3,
    UkChallenger2,
    UkChallenger1,
    UkChallenger3,
    // Light Tanks / IFVs with SACLOS ATGM (Tier 3 & Tier 5 per nation)
    TrAcv15Aic,
    TrParsIv8x8,
    RuBmp2m,
    RuBtr90,
    UsM3a3Bradley,
    UsStrykerM1134,
    DeMarder1a3,
    DeWiesel1a2Tow,
    UkFv510Warrior,
    UkAjax,
}

/// Backwards-compatible alias for `TankModelId`.
pub type TankModel = TankModelId;

impl Default for TankModelId {
    fn default() -> Self {
        Self::TrAltay
    }
}

impl TankModelId {
    pub const ALL: [TankModelId; 30] = [
        // TR
        TankModelId::TrM48A5T2,
        TankModelId::TrM60A3Tts,
        TankModelId::TrLeopard1A3,
        TankModelId::TrM60Tm,
        TankModelId::TrLeopard2A4,
        TankModelId::TrAltay,
        // RU
        TankModelId::RuT55Am,
        TankModelId::RuT72Ab,
        TankModelId::RuT62M,
        TankModelId::RuT72B3M,
        TankModelId::RuT80U,
        TankModelId::RuT90MProryv,
        // US
        TankModelId::UsM48A5Patton,
        TankModelId::UsM60A3Tts,
        TankModelId::UsM60A1Aos,
        TankModelId::UsM1A1Sa,
        TankModelId::UsM1A1Abrams,
        TankModelId::UsM1A2Sepv3,
        // DE
        TankModelId::DeLeopard1A1,
        TankModelId::DeLeopard1A5,
        TankModelId::DeLeopard1A3,
        TankModelId::DeLeopard2A5,
        TankModelId::DeLeopard2A4,
        TankModelId::DeLeopard2A7Plus,
        // UK
        TankModelId::UkCenturionMk10,
        TankModelId::UkChieftainMk10,
        TankModelId::UkVickersMbtMk3,
        TankModelId::UkChallenger2,
        TankModelId::UkChallenger1,
        TankModelId::UkChallenger3,
    ];

    pub const ALL_LIGHT_IFVS: [TankModelId; 10] = [
        TankModelId::TrAcv15Aic,
        TankModelId::TrParsIv8x8,
        TankModelId::RuBmp2m,
        TankModelId::RuBtr90,
        TankModelId::UsM3a3Bradley,
        TankModelId::UsStrykerM1134,
        TankModelId::DeMarder1a3,
        TankModelId::DeWiesel1a2Tow,
        TankModelId::UkFv510Warrior,
        TankModelId::UkAjax,
    ];

    pub const fn spec(self) -> crate::config::TankSpec {
        crate::config::TankSpec::for_model(self)
    }

    pub const fn tank_class(self) -> TankClass {
        self.spec().class
    }

    pub const fn name(self) -> &'static str {
        self.spec().name
    }

    pub const fn nation(self) -> Nation {
        self.spec().nation
    }

    pub const fn tier(self) -> u8 {
        self.spec().tier
    }

    pub const fn unlock_cost(self) -> u32 {
        self.spec().unlock_cost
    }

    pub const fn label_tr(self) -> &'static str {
        self.spec().name
    }

    pub const fn short_label_tr(self) -> &'static str {
        self.spec().name
    }

    pub const fn visual_style(self) -> TankVisualStyle {
        match self {
            TankModelId::TrM48A5T2 | TankModelId::UsM48A5Patton => TankVisualStyle::M48Patton,

            TankModelId::TrM60A3Tts | TankModelId::UsM60A3Tts | TankModelId::UsM60A1Aos => {
                TankVisualStyle::M60Patton
            }

            TankModelId::TrM60Tm => TankVisualStyle::M60TmSabra,

            TankModelId::UsM1A1Sa | TankModelId::UsM1A1Abrams | TankModelId::UsM1A2Sepv3 => {
                TankVisualStyle::Abrams
            }

            TankModelId::RuT55Am | TankModelId::RuT62M => TankVisualStyle::SovietEarly,
            TankModelId::RuT72Ab | TankModelId::RuT72B3M => TankVisualStyle::T72Series,
            TankModelId::RuT80U => TankVisualStyle::T80U,
            TankModelId::RuT90MProryv => TankVisualStyle::T90MProryv,

            TankModelId::TrLeopard1A3
            | TankModelId::DeLeopard1A1
            | TankModelId::DeLeopard1A5
            | TankModelId::DeLeopard1A3 => TankVisualStyle::Leopard1,

            TankModelId::TrLeopard2A4 | TankModelId::DeLeopard2A4 => TankVisualStyle::Leopard2A4,

            TankModelId::DeLeopard2A5 | TankModelId::DeLeopard2A7Plus => {
                TankVisualStyle::Leopard2Arrow
            }

            TankModelId::TrAltay => TankVisualStyle::Altay,

            TankModelId::UkCenturionMk10 | TankModelId::UkVickersMbtMk3 => {
                TankVisualStyle::CenturionVickers
            }

            TankModelId::UkChieftainMk10 => TankVisualStyle::Chieftain,

            TankModelId::UkChallenger2
            | TankModelId::UkChallenger1
            | TankModelId::UkChallenger3 => TankVisualStyle::Challenger,

            TankModelId::TrAcv15Aic
            | TankModelId::RuBmp2m
            | TankModelId::UsM3a3Bradley
            | TankModelId::DeMarder1a3
            | TankModelId::DeWiesel1a2Tow
            | TankModelId::UkFv510Warrior
            | TankModelId::UkAjax => TankVisualStyle::LightIfvTracked,

            TankModelId::TrParsIv8x8 | TankModelId::RuBtr90 | TankModelId::UsStrykerM1134 => {
                TankVisualStyle::LightIfvWheeled
            }
        }
    }

    pub const fn for_bot_index(idx: usize) -> Self {
        let nation = Nation::ALL[idx % Nation::ALL.len()];
        nation.tank_for_tier(6)
    }

    /// Selects a bot tank of the same `target_tier` from different nations
    /// (skipping `exclude_nation` when possible so opponents are varied).
    pub fn for_bot_matching(target_tier: u8, exclude_nation: Option<Nation>, bot_index: usize) -> Self {
        let mut pool = [Nation::Turkey; 5];
        let mut count = 0usize;
        for &n in &Nation::ALL {
            if Some(n) != exclude_nation {
                pool[count] = n;
                count += 1;
            }
        }
        if count == 0 {
            Nation::ALL[bot_index % Nation::ALL.len()].tank_for_tier(target_tier)
        } else {
            pool[bot_index % count].tank_for_tier(target_tier)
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DropItemKind {
    HighPenShell,
    RicochetShell,
    TripleShot,
    StealthMine,
    Repair,
    Nitro,
}

impl DropItemKind {
    pub const ALL: [DropItemKind; 6] = [
        DropItemKind::HighPenShell,
        DropItemKind::RicochetShell,
        DropItemKind::TripleShot,
        DropItemKind::StealthMine,
        DropItemKind::Repair,
        DropItemKind::Nitro,
    ];

    pub const fn label_tr(self) -> &'static str {
        match self {
            DropItemKind::HighPenShell => "1x Özel Mermi",
            DropItemKind::RicochetShell => "1x Seken Mermi",
            DropItemKind::TripleShot => "1x 3'lü Mermi",
            DropItemKind::StealthMine => "1x Gizli Mayın",
            DropItemKind::Repair => "Tamir (+%10 HP)",
            DropItemKind::Nitro => "1x Nitro",
        }
    }

    pub const fn short_code(self) -> &'static str {
        match self {
            DropItemKind::HighPenShell => "AP+",
            DropItemKind::RicochetShell => "5x",
            DropItemKind::TripleShot => "3x",
            DropItemKind::StealthMine => "MYN",
            DropItemKind::Repair => "+HP",
            DropItemKind::Nitro => "N2O",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpecialShellKind {
    #[default]
    Normal,
    HighPen,
    Ricochet5,
    TripleShot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActiveItemKind {
    StealthMine,
    Nitro,
}

impl ActiveItemKind {
    pub const fn label_tr(self) -> &'static str {
        match self {
            ActiveItemKind::StealthMine => "Gizli Mayın [E]",
            ActiveItemKind::Nitro => "Nitro [E]",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupplyDropSnapshot {
    pub id: u64,
    pub x: f32,
    pub y: f32,
    pub item: DropItemKind,
    pub age: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MineSnapshot {
    pub id: u64,
    pub owner_id: String,
    pub owner_team: Team,
    pub x: f32,
    pub y: f32,
    pub armed: bool,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct PlayerInput {
    pub seq: u32,
    pub throttle: f32,
    pub steer: f32,
    pub aim_x: f32,
    pub aim_y: f32,
    pub fire: bool,
    #[serde(default)]
    pub fire_atgm: bool,
    #[serde(default)]
    pub use_item: bool,
}

fn default_drops_enabled() -> bool {
    true
}

fn default_drop_interval_secs() -> u16 {
    25
}

fn default_wall_bounce_limit() -> u8 {
    3
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomBotSpec {
    pub name: String,
    pub team: Team,
    pub tank_model: TankModelId,
    pub difficulty: Difficulty,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomConfig {
    pub mode: GameMode,
    #[serde(default)]
    pub map: MapId,
    pub bot_fill: bool,
    pub difficulty: Difficulty,
    pub friendly_fire: bool,
    pub max_players: u8,
    #[serde(default = "default_drops_enabled")]
    pub drops_enabled: bool,
    #[serde(default = "default_drop_interval_secs")]
    pub drop_interval_secs: u16,
    #[serde(default)]
    pub bouncy_walls: bool,
    #[serde(default = "default_wall_bounce_limit")]
    pub wall_bounce_limit: u8,
    #[serde(default)]
    pub custom_bots: Vec<CustomBotSpec>,
}

impl RoomConfig {
    pub fn for_mode(mode: GameMode) -> Self {
        Self {
            mode,
            map: MapId::SteelArena,
            bot_fill: true,
            difficulty: Difficulty::Medium,
            friendly_fire: false,
            max_players: mode.max_players(),
            drops_enabled: true,
            drop_interval_secs: 25,
            bouncy_walls: false,
            wall_bounce_limit: 3,
            custom_bots: Vec::new(),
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
    #[serde(default)]
    pub tank_model: TankModel,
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
pub struct RoomListing {
    pub room_code: String,
    pub host_name: String,
    pub mode: GameMode,
    pub map: MapId,
    pub player_count: u8,
    pub max_players: u8,
    pub in_match: bool,
    pub drops_enabled: bool,
    /// Optional direct IP:Port when registered by a friend's own PC server.
    #[serde(default)]
    pub connect_addr: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    ListRooms,
    RegisterExternalRoom {
        listing: RoomListing,
    },
    CreateRoom {
        player_name: String,
        config: RoomConfig,
        #[serde(default)]
        tank_model: TankModel,
    },
    JoinRoom {
        room_code: String,
        player_name: String,
        #[serde(default)]
        tank_model: TankModel,
    },
    SetTeam {
        team: Team,
    },
    SetTankModel {
        tank_model: TankModel,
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
    RoomList {
        rooms: Vec<RoomListing>,
    },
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
    #[serde(default)]
    pub tank_model: TankModel,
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
    #[serde(default)]
    pub atgm_cooldown: f32,
    pub recoil: f32,
    pub hit_flash: f32,
    pub ricochet_flash: f32,
    pub ai_state_label: String,
    pub stats: TankStats,
    #[serde(default)]
    pub loaded_special_shell: SpecialShellKind,
    #[serde(default)]
    pub active_item: Option<ActiveItemKind>,
    #[serde(default)]
    pub nitro_timer: f32,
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
    #[serde(default)]
    pub special: SpecialShellKind,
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
pub struct AtgmSnapshot {
    pub id: u64,
    pub owner_id: String,
    pub owner_team: Team,
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub guidance: GuidanceKind,
    pub guided: bool,
    pub aim_x: f32,
    pub aim_y: f32,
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
    #[serde(default)]
    pub drops: Vec<SupplyDropSnapshot>,
    #[serde(default)]
    pub mines: Vec<MineSnapshot>,
    #[serde(default)]
    pub atgms: Vec<AtgmSnapshot>,
    #[serde(default)]
    pub drops_enabled: bool,
    #[serde(default)]
    pub next_drop_timer: f32,
    #[serde(default)]
    pub bouncy_walls: bool,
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
    DropSpawned {
        x: f32,
        y: f32,
        item: DropItemKind,
    },
    DropPickedUp {
        tank_id: String,
        x: f32,
        y: f32,
        item: DropItemKind,
    },
    MinePlanted {
        tank_id: String,
        x: f32,
        y: f32,
    },
    MineDetonated {
        owner_id: String,
        victim_id: String,
        x: f32,
        y: f32,
        damage: i32,
    },
    NitroActivated {
        tank_id: String,
        x: f32,
        y: f32,
    },
    AtgmFired {
        tank_id: String,
        x: f32,
        y: f32,
        angle: f32,
        guidance: GuidanceKind,
    },
    AtgmGuidanceLost {
        tank_id: String,
        x: f32,
        y: f32,
        guidance: GuidanceKind,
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
