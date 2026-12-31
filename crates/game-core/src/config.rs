use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

use crate::protocol::{
    ArmorFace, GameMode, GuidanceKind, MapId, Nation, TankClass, TankModelId, Team,
};

pub const TICK_RATE_HZ: u32 = 60;
pub const FIXED_DT: f32 = 1.0 / 60.0;

pub const WORLD_WIDTH_1V1: f32 = 1800.0;
pub const WORLD_HEIGHT_1V1: f32 = 1100.0;

pub const WORLD_WIDTH_2V2: f32 = 2000.0;
pub const WORLD_HEIGHT_2V2: f32 = 1260.0;

pub const WORLD_WIDTH_FFA: f32 = 2200.0;
pub const WORLD_HEIGHT_FFA: f32 = 1500.0;

#[derive(Debug, Clone, Copy)]
pub struct AtgmSpec {
    pub damage: i32,
    pub penetration: f32,
    pub reload_secs: f32,
    pub speed: f32,
    pub turn_rate_rad: f32,
    pub max_wire_angle_deg: f32,
    pub guidance: GuidanceKind,
}

#[derive(Debug, Clone, Copy)]
pub struct TankSpec {
    // Identity & progression
    pub id: TankModelId,
    pub name: &'static str,
    pub nation: Nation,
    pub tier: u8,
    pub class: TankClass,
    // Physical footprint (consistent across all models for fair collision/angling)
    pub half_length: f32,
    pub half_width: f32,
    pub turret_radius: f32,
    pub barrel_length: f32,
    // Core combat & mobility stats
    pub max_hp: i32,
    pub armor_front: f32,
    pub armor_side: f32,
    pub armor_rear: f32,
    pub penetration: f32,
    pub damage: i32,
    pub reload_secs: f32,
    pub move_speed: f32,
    pub hull_turn_speed: f32,
    pub turret_turn_speed: f32,
    // Optional SACLOS ATGM/TOW launcher (Light/IFV class)
    pub atgm: Option<AtgmSpec>,
    // Progression / economy
    pub unlock_cost: u32,
    // Derived arena physics speeds
    pub max_forward_speed: f32,
    pub max_reverse_speed: f32,
    pub accel: f32,
    pub drag: f32,
    pub shell_speed: f32,
}

impl TankSpec {
    pub const fn armor_for(&self, face: ArmorFace) -> f32 {
        match face {
            ArmorFace::Front => self.armor_front,
            ArmorFace::Side => self.armor_side,
            ArmorFace::Rear => self.armor_rear,
        }
    }

    pub const fn unlock_cost_for_tier(tier: u8) -> u32 {
        match tier {
            1 => 0,
            2 => 1500,
            3 => 4000,
            4 => 9000,
            5 => 18000,
            6 => 35000,
            _ => 0,
        }
    }

    #[allow(clippy::too_many_arguments)]
    const fn build(
        id: TankModelId,
        name: &'static str,
        nation: Nation,
        tier: u8,
        max_hp: i32,
        armor_front: f32,
        armor_side: f32,
        armor_rear: f32,
        penetration: f32,
        damage: i32,
        reload_secs: f32,
        move_speed: f32,
    ) -> Self {
        let max_forward_speed = move_speed * 4.2;
        let max_reverse_speed = max_forward_speed * 0.60;
        let accel = max_forward_speed * 2.35;
        let hull_turn_speed = 1.45 + (move_speed - 38.0) * 0.036;
        let turret_turn_speed = hull_turn_speed * 1.48;
        let shell_speed = 1020.0 + (tier as f32 - 1.0) * 35.0;
        let barrel_length = 53.0 + (tier as f32) * 0.8;
        let unlock_cost = Self::unlock_cost_for_tier(tier);

        Self {
            id,
            name,
            nation,
            tier,
            class: TankClass::Mbt,
            half_length: 38.0,
            half_width: 24.0,
            turret_radius: 17.0,
            barrel_length,
            max_hp,
            armor_front,
            armor_side,
            armor_rear,
            penetration,
            damage,
            reload_secs,
            move_speed,
            hull_turn_speed,
            turret_turn_speed,
            atgm: None,
            unlock_cost,
            max_forward_speed,
            max_reverse_speed,
            accel,
            drag: 5.2,
            shell_speed,
        }
    }

    #[allow(clippy::too_many_arguments)]
    const fn build_ifv(
        id: TankModelId,
        name: &'static str,
        nation: Nation,
        tier: u8,
        max_hp: i32,
        armor_front: f32,
        armor_side: f32,
        armor_rear: f32,
        penetration: f32,
        damage: i32,
        reload_secs: f32,
        move_speed: f32,
        atgm: AtgmSpec,
    ) -> Self {
        let max_forward_speed = move_speed * 4.2;
        let max_reverse_speed = max_forward_speed * 0.65;
        let accel = max_forward_speed * 2.65;
        // ~35% faster hull & turret traverse than comparable MBTs
        let base_hull_turn = 1.45 + (move_speed - 38.0) * 0.030;
        let hull_turn_speed = base_hull_turn * 1.35;
        let turret_turn_speed = hull_turn_speed * 1.52;
        let shell_speed = 1140.0 + (tier as f32 - 1.0) * 25.0;
        let unlock_cost = Self::unlock_cost_for_tier(tier);

        Self {
            id,
            name,
            nation,
            tier,
            class: TankClass::LightIfv,
            half_length: 38.0,
            half_width: 24.0,
            turret_radius: 14.5,
            barrel_length: 48.0,
            max_hp,
            armor_front,
            armor_side,
            armor_rear,
            penetration,
            damage,
            reload_secs,
            move_speed,
            hull_turn_speed,
            turret_turn_speed,
            atgm: Some(atgm),
            unlock_cost,
            max_forward_speed,
            max_reverse_speed,
            accel,
            drag: 5.4,
            shell_speed,
        }
    }

    /// All 30 MBTs across 5 nations (Turkey, Russia, USA, Germany, UK) and 6 tiers (Tier 1..=6).
    pub const fn for_model(model: TankModelId) -> Self {
        use Nation::*;
        use TankModelId::*;
        match model {
            // ================= TURKEY (TR) =================
            TrM48A5T2 => Self::build(TrM48A5T2, "M48A5T2", Turkey, 1, 900, 115.0, 60.0, 38.0, 120.0, 180, 3.4, 44.0),
            TrM60A3Tts => Self::build(TrM60A3Tts, "M60A3 TTS", Turkey, 2, 1080, 135.0, 68.0, 42.0, 142.0, 220, 3.3, 43.0),
            TrLeopard1A3 => Self::build(TrLeopard1A3, "Leopard 1A3", Turkey, 3, 1050, 100.0, 55.0, 40.0, 162.0, 230, 2.9, 58.0),
            TrM60Tm => Self::build(TrM60Tm, "M60TM", Turkey, 4, 1380, 180.0, 88.0, 48.0, 184.0, 275, 3.1, 44.0),
            TrLeopard2A4 => Self::build(TrLeopard2A4, "Leopard 2A4", Turkey, 5, 1520, 200.0, 92.0, 52.0, 205.0, 300, 3.0, 54.0),
            TrAltay => Self::build(TrAltay, "Altay", Turkey, 6, 1780, 235.0, 108.0, 60.0, 240.0, 345, 2.9, 52.0),

            // ================= RUSSIA (RU) =================
            RuT55Am => Self::build(RuT55Am, "T-55AM", Russia, 1, 880, 120.0, 62.0, 38.0, 118.0, 190, 3.6, 45.0),
            RuT72Ab => Self::build(RuT72Ab, "T-72A/B", Russia, 2, 1060, 145.0, 72.0, 42.0, 140.0, 230, 3.5, 46.0),
            RuT62M => Self::build(RuT62M, "T-62M", Russia, 3, 1100, 130.0, 65.0, 40.0, 152.0, 240, 3.4, 47.0),
            RuT72B3M => Self::build(RuT72B3M, "T-72B3M", Russia, 4, 1340, 185.0, 90.0, 48.0, 182.0, 285, 3.3, 48.0),
            RuT80U => Self::build(RuT80U, "T-80U", Russia, 5, 1480, 205.0, 94.0, 52.0, 202.0, 315, 3.2, 56.0),
            RuT90MProryv => Self::build(RuT90MProryv, "T-90M Proryv", Russia, 6, 1740, 245.0, 110.0, 58.0, 238.0, 360, 3.2, 50.0),

            // ================= USA (US) ====================
            UsM48A5Patton => Self::build(UsM48A5Patton, "M48A5 Patton", Usa, 1, 920, 115.0, 60.0, 38.0, 118.0, 180, 3.4, 43.0),
            UsM60A3Tts => Self::build(UsM60A3Tts, "M60A3 TTS", Usa, 2, 1100, 138.0, 68.0, 42.0, 140.0, 220, 3.3, 42.0),
            UsM60A1Aos => Self::build(UsM60A1Aos, "M60A1 AOS", Usa, 3, 1140, 132.0, 66.0, 40.0, 154.0, 232, 3.2, 46.0),
            UsM1A1Sa => Self::build(UsM1A1Sa, "M1A1 SA", Usa, 4, 1400, 190.0, 92.0, 50.0, 186.0, 275, 3.0, 49.0),
            UsM1A1Abrams => Self::build(UsM1A1Abrams, "M1A1 Abrams", Usa, 5, 1550, 210.0, 96.0, 52.0, 206.0, 300, 2.9, 54.0),
            UsM1A2Sepv3 => Self::build(UsM1A2Sepv3, "M1A2 SEPv3", Usa, 6, 1820, 248.0, 112.0, 62.0, 244.0, 345, 2.9, 50.0),

            // ================= GERMANY (DE) ================
            DeLeopard1A1 => Self::build(DeLeopard1A1, "Leopard 1A1", Germany, 1, 850, 98.0, 52.0, 35.0, 125.0, 175, 3.0, 52.0),
            DeLeopard1A5 => Self::build(DeLeopard1A5, "Leopard 1A5", Germany, 2, 1000, 118.0, 58.0, 38.0, 150.0, 215, 2.9, 54.0),
            DeLeopard1A3 => Self::build(DeLeopard1A3, "Leopard 1A3", Germany, 3, 1060, 102.0, 55.0, 40.0, 165.0, 228, 2.8, 60.0),
            DeLeopard2A5 => Self::build(DeLeopard2A5, "Leopard 2A5", Germany, 4, 1360, 178.0, 84.0, 46.0, 190.0, 270, 2.8, 50.0),
            DeLeopard2A4 => Self::build(DeLeopard2A4, "Leopard 2A4", Germany, 5, 1500, 195.0, 88.0, 50.0, 215.0, 295, 2.8, 58.0),
            DeLeopard2A7Plus => Self::build(DeLeopard2A7Plus, "Leopard 2A7+", Germany, 6, 1760, 232.0, 104.0, 58.0, 250.0, 340, 2.7, 56.0),

            // ================= UK ==========================
            UkCenturionMk10 => Self::build(UkCenturionMk10, "Centurion Mk.10", Uk, 1, 950, 120.0, 65.0, 40.0, 120.0, 185, 3.5, 40.0),
            UkChieftainMk10 => Self::build(UkChieftainMk10, "Chieftain Mk.10", Uk, 2, 1150, 150.0, 75.0, 45.0, 145.0, 225, 3.4, 39.0),
            UkVickersMbtMk3 => Self::build(UkVickersMbtMk3, "Vickers MBT Mk.3", Uk, 3, 1180, 122.0, 64.0, 42.0, 158.0, 235, 3.1, 52.0),
            UkChallenger2 => Self::build(UkChallenger2, "Challenger 2", Uk, 4, 1450, 195.0, 95.0, 55.0, 184.0, 280, 3.2, 42.0),
            UkChallenger1 => Self::build(UkChallenger1, "Challenger 1", Uk, 5, 1600, 215.0, 100.0, 55.0, 204.0, 305, 3.1, 46.0),
            UkChallenger3 => Self::build(UkChallenger3, "Challenger 3", Uk, 6, 1850, 250.0, 115.0, 65.0, 242.0, 350, 3.0, 48.0),

            // ============ LIGHT TANKS / IFVs + SACLOS ATGM (T3 & T5) ============
            TrAcv15Aic => Self::build_ifv(
                TrAcv15Aic, "ACV-15 (AİC)", Turkey, 3, 620, 38.0, 20.0, 12.0, 95.0, 32, 0.35, 66.0,
                AtgmSpec { damage: 425, penetration: 285.0, reload_secs: 10.5, speed: 470.0, turn_rate_rad: 1.95, max_wire_angle_deg: 50.0, guidance: GuidanceKind::WireGuided },
            ),
            TrParsIv8x8 => Self::build_ifv(
                TrParsIv8x8, "Pars IV 8x8", Turkey, 5, 780, 48.0, 24.0, 15.0, 118.0, 40, 0.32, 74.0,
                AtgmSpec { damage: 495, penetration: 320.0, reload_secs: 9.5, speed: 520.0, turn_rate_rad: 2.20, max_wire_angle_deg: 75.0, guidance: GuidanceKind::LaserGuided },
            ),
            RuBmp2m => Self::build_ifv(
                RuBmp2m, "BMP-2M (Berezhok)", Russia, 3, 600, 36.0, 18.0, 12.0, 98.0, 34, 0.30, 68.0,
                AtgmSpec { damage: 410, penetration: 290.0, reload_secs: 9.5, speed: 500.0, turn_rate_rad: 2.15, max_wire_angle_deg: 75.0, guidance: GuidanceKind::LaserGuided },
            ),
            RuBtr90 => Self::build_ifv(
                RuBtr90, "BTR-90", Russia, 5, 760, 45.0, 22.0, 14.0, 115.0, 38, 0.30, 78.0,
                AtgmSpec { damage: 475, penetration: 315.0, reload_secs: 9.0, speed: 525.0, turn_rate_rad: 2.25, max_wire_angle_deg: 75.0, guidance: GuidanceKind::LaserGuided },
            ),
            UsM3a3Bradley => Self::build_ifv(
                UsM3a3Bradley, "M3A3 Bradley", Usa, 3, 650, 42.0, 22.0, 14.0, 92.0, 30, 0.36, 64.0,
                AtgmSpec { damage: 440, penetration: 295.0, reload_secs: 10.0, speed: 475.0, turn_rate_rad: 1.95, max_wire_angle_deg: 52.0, guidance: GuidanceKind::WireGuided },
            ),
            UsStrykerM1134 => Self::build_ifv(
                UsStrykerM1134, "Stryker M1134 / Dragoon", Usa, 5, 770, 46.0, 23.0, 15.0, 114.0, 38, 0.33, 73.0,
                AtgmSpec { damage: 485, penetration: 325.0, reload_secs: 9.8, speed: 490.0, turn_rate_rad: 2.05, max_wire_angle_deg: 54.0, guidance: GuidanceKind::WireGuided },
            ),
            DeMarder1a3 => Self::build_ifv(
                DeMarder1a3, "Marder 1A3", Germany, 3, 640, 44.0, 22.0, 14.0, 90.0, 28, 0.28, 67.0,
                AtgmSpec { damage: 415, penetration: 280.0, reload_secs: 10.0, speed: 475.0, turn_rate_rad: 1.90, max_wire_angle_deg: 50.0, guidance: GuidanceKind::WireGuided },
            ),
            DeWiesel1a2Tow => Self::build_ifv(
                DeWiesel1a2Tow, "Wiesel 1A2 TOW", Germany, 5, 660, 30.0, 16.0, 10.0, 85.0, 25, 0.32, 76.0,
                AtgmSpec { damage: 520, penetration: 340.0, reload_secs: 8.8, speed: 495.0, turn_rate_rad: 2.10, max_wire_angle_deg: 55.0, guidance: GuidanceKind::WireGuided },
            ),
            UkFv510Warrior => Self::build_ifv(
                UkFv510Warrior, "FV510 Warrior", Uk, 3, 680, 46.0, 26.0, 16.0, 100.0, 36, 0.40, 63.0,
                AtgmSpec { damage: 425, penetration: 285.0, reload_secs: 10.5, speed: 470.0, turn_rate_rad: 1.85, max_wire_angle_deg: 50.0, guidance: GuidanceKind::WireGuided },
            ),
            UkAjax => Self::build_ifv(
                UkAjax, "Ajax", Uk, 5, 820, 54.0, 28.0, 18.0, 122.0, 44, 0.38, 68.0,
                AtgmSpec { damage: 475, penetration: 315.0, reload_secs: 10.2, speed: 515.0, turn_rate_rad: 2.20, max_wire_angle_deg: 75.0, guidance: GuidanceKind::LaserGuided },
            ),
        }
    }
}

/// Default tank specification (Altay — Tier 6 Turkey) kept backwards-compatible.
pub const TANK_SPEC: TankSpec = TankSpec::for_model(TankModelId::TrAltay);

#[derive(Debug, Clone, Copy)]
pub struct ShellSpec {
    pub speed: f32,
    pub base_pen: f32,
    pub pen_drop_per_unit: f32,
    pub min_pen: f32,
    pub damage: i32,
    pub rear_crit_multiplier: f32,
    pub auto_ricochet_deg: f32,
    pub non_pen_ricochet_deg: f32,
    pub wall_ricochet_deg: f32,
    pub max_bounces: u8,
    pub ricochet_speed_mult: f32,
    pub ricochet_pen_mult: f32,
    pub max_lifetime: f32,
}

pub const SHELL_SPEC: ShellSpec = ShellSpec {
    speed: 1040.0,
    base_pen: 128.0,
    pen_drop_per_unit: 0.008,
    min_pen: 96.0,
    damage: 240,
    rear_crit_multiplier: 1.25,
    auto_ricochet_deg: 64.0,
    non_pen_ricochet_deg: 28.0,
    wall_ricochet_deg: 66.0,
    max_bounces: 2,
    ricochet_speed_mult: 0.78,
    ricochet_pen_mult: 0.68,
    max_lifetime: 2.6,
};

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ArenaTheme {
    #[default]
    Industrial,
    Grassland,
    City,
    Desert,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObstacleKind {
    Bunker,
    Concrete,
    Steel,
    Rock,
    Water,
    Building,
    Fountain,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Obstacle {
    pub id: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub height: f32,
    pub kind: ObstacleKind,
    #[serde(default = "default_true")]
    pub blocks_shells: bool,
}

impl Obstacle {
    pub fn new(
        id: impl Into<String>,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        height: f32,
        kind: ObstacleKind,
    ) -> Self {
        Self {
            id: id.into(),
            x,
            y,
            w,
            h,
            height,
            blocks_shells: !matches!(kind, ObstacleKind::Water | ObstacleKind::Fountain),
            kind,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct RoadSegment {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub width: f32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct BridgeRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct TreeProp {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct SpawnPoint {
    pub x: f32,
    pub y: f32,
    pub hull_angle: f32,
    pub turret_angle: f32,
    pub team: Team,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArenaConfig {
    pub mode: GameMode,
    #[serde(default)]
    pub map: MapId,
    #[serde(default)]
    pub theme: ArenaTheme,
    pub world_width: f32,
    pub world_height: f32,
    pub obstacles: Vec<Obstacle>,
    #[serde(default)]
    pub bridges: Vec<BridgeRect>,
    #[serde(default)]
    pub trees: Vec<TreeProp>,
    #[serde(default)]
    pub roads: Vec<RoadSegment>,
    pub spawns: Vec<SpawnPoint>,
}

/// Returns the deterministic arena layout for the given game mode and map.
pub fn arena_for(mode: GameMode, map: MapId) -> ArenaConfig {
    match map {
        MapId::SteelArena => arena_for_mode(mode),
        MapId::TripleBridges => triple_bridges_arena(mode),
        MapId::CitySquare => city_square_arena(mode),
        MapId::DesertDunes => desert_dunes_arena(mode),
    }
}

/// "Çöl Fırtınası" — Open tactical desert warfare with symmetric sandstone mesas,
/// ruined desert concrete bunkers, oasis palm clusters, and long-range angling lanes.
fn desert_dunes_arena(mode: GameMode) -> ArenaConfig {
    let w = 2200.0;
    let h = 1360.0;

    let obstacles = vec![
        // Central desert radar/oil outpost bunker + twin angled flank walls
        Obstacle::new("desert_center_bunker", 1010.0, 595.0, 180.0, 170.0, 34.0, ObstacleKind::Bunker),
        Obstacle::new("desert_mid_north", 990.0, 275.0, 220.0, 72.0, 24.0, ObstacleKind::Concrete),
        Obstacle::new("desert_mid_south", 990.0, 1013.0, 220.0, 72.0, 24.0, ObstacleKind::Concrete),
        // Left-side sandstone mesas & tactical sidescrape walls
        Obstacle::new("mesa_lw_north", 420.0, 210.0, 145.0, 125.0, 30.0, ObstacleKind::Rock),
        Obstacle::new("mesa_lw_south", 420.0, 1025.0, 145.0, 125.0, 30.0, ObstacleKind::Rock),
        Obstacle::new("ruin_lw_mid", 640.0, 570.0, 82.0, 220.0, 26.0, ObstacleKind::Concrete),
        Obstacle::new("mesa_l_inner_n", 750.0, 390.0, 115.0, 85.0, 24.0, ObstacleKind::Rock),
        Obstacle::new("mesa_l_inner_s", 750.0, 885.0, 115.0, 85.0, 24.0, ObstacleKind::Rock),
        // Right-side mirrored sandstone mesas & sidescrape walls
        Obstacle::new("mesa_re_north", 1635.0, 210.0, 145.0, 125.0, 30.0, ObstacleKind::Rock),
        Obstacle::new("mesa_re_south", 1635.0, 1025.0, 145.0, 125.0, 30.0, ObstacleKind::Rock),
        Obstacle::new("ruin_re_mid", 1478.0, 570.0, 82.0, 220.0, 26.0, ObstacleKind::Concrete),
        Obstacle::new("mesa_r_inner_n", 1335.0, 390.0, 115.0, 85.0, 24.0, ObstacleKind::Rock),
        Obstacle::new("mesa_r_inner_s", 1335.0, 885.0, 115.0, 85.0, 24.0, ObstacleKind::Rock),
    ];

    // Desert palm oasis trees along outer flanks & ruins
    let trees = vec![
        TreeProp { x: 250.0, y: 390.0, radius: 30.0 },
        TreeProp { x: 260.0, y: 965.0, radius: 30.0 },
        TreeProp { x: 920.0, y: 150.0, radius: 28.0 },
        TreeProp { x: 1280.0, y: 150.0, radius: 28.0 },
        TreeProp { x: 920.0, y: 1210.0, radius: 28.0 },
        TreeProp { x: 1280.0, y: 1210.0, radius: 28.0 },
        TreeProp { x: 1950.0, y: 390.0, radius: 30.0 },
        TreeProp { x: 1940.0, y: 965.0, radius: 30.0 },
    ];

    let spawns = match mode {
        GameMode::OneVsOne => vec![
            SpawnPoint { x: 210.0, y: 680.0, hull_angle: 0.0, turret_angle: 0.0, team: Team::Blue },
            SpawnPoint { x: 1990.0, y: 680.0, hull_angle: PI, turret_angle: PI, team: Team::Red },
        ],
        GameMode::TwoVsTwo => vec![
            SpawnPoint { x: 220.0, y: 260.0, hull_angle: 0.0, turret_angle: 0.0, team: Team::Blue },
            SpawnPoint { x: 220.0, y: 1100.0, hull_angle: 0.0, turret_angle: 0.0, team: Team::Blue },
            SpawnPoint { x: 1980.0, y: 260.0, hull_angle: PI, turret_angle: PI, team: Team::Red },
            SpawnPoint { x: 1980.0, y: 1100.0, hull_angle: PI, turret_angle: PI, team: Team::Red },
        ],
        GameMode::FreeForAll => vec![
            SpawnPoint { x: 210.0, y: 680.0, hull_angle: 0.0, turret_angle: 0.0, team: Team::Free(0) },
            SpawnPoint { x: 1990.0, y: 680.0, hull_angle: PI, turret_angle: PI, team: Team::Free(1) },
            SpawnPoint { x: 220.0, y: 260.0, hull_angle: 0.0, turret_angle: 0.0, team: Team::Free(2) },
            SpawnPoint { x: 1980.0, y: 1100.0, hull_angle: PI, turret_angle: PI, team: Team::Free(3) },
            SpawnPoint { x: 1980.0, y: 260.0, hull_angle: PI, turret_angle: PI, team: Team::Free(4) },
            SpawnPoint { x: 220.0, y: 1100.0, hull_angle: 0.0, turret_angle: 0.0, team: Team::Free(5) },
        ],
    };

    ArenaConfig {
        mode,
        map: MapId::DesertDunes,
        theme: ArenaTheme::Desert,
        world_width: w,
        world_height: h,
        obstacles,
        bridges: Vec::new(),
        trees,
        roads: Vec::new(),
        spawns,
    }
}

/// "Şehir Meydanı" — European urban grid with asphalt streets, 14 city buildings,
/// an ornate central fountain plaza, and 6 exact tactical spawn points.
fn city_square_arena(mode: GameMode) -> ArenaConfig {
    let w = 2300.0;
    let h = 1440.0;

    let mut obstacles = Vec::with_capacity(15);
    // 2x3 building blocks on the left + 2x3 on the right (exact 5x3 grid from sketch)
    let left_cols = [175.0_f32, 585.0];
    let right_cols = [1475.0_f32, 1885.0];
    let rows = [175.0_f32, 620.0, 1065.0];
    let mut b_idx = 0usize;
    for &bx in left_cols.iter().chain(right_cols.iter()) {
        for &by in &rows {
            b_idx += 1;
            obstacles.push(Obstacle::new(
                format!("bina_{b_idx}"),
                bx,
                by,
                240.0,
                200.0,
                42.0,
                ObstacleKind::Building,
            ));
        }
    }
    // Top-center & bottom-center tall buildings flush with arena edges
    obstacles.push(Obstacle::new(
        "bina_center_north",
        1020.0,
        0.0,
        260.0,
        375.0,
        46.0,
        ObstacleKind::Building,
    ));
    obstacles.push(Obstacle::new(
        "bina_center_south",
        1020.0,
        1065.0,
        260.0,
        375.0,
        46.0,
        ObstacleKind::Building,
    ));
    // Central ornate fountain (impassable to tanks, shells can fly over the low water basin!)
    obstacles.push(Obstacle::new(
        "center_fountain",
        1045.0,
        615.0,
        210.0,
        210.0,
        14.0,
        ObstacleKind::Fountain,
    ));

    let rw = 104.0;
    let roads = vec![
        // Top & bottom perimeter avenues (left & right of center buildings)
        RoadSegment { x1: 85.0, y1: 85.0, x2: 915.0, y2: 85.0, width: rw },
        RoadSegment { x1: 1385.0, y1: 85.0, x2: 2215.0, y2: 85.0, width: rw },
        RoadSegment { x1: 85.0, y1: 1355.0, x2: 915.0, y2: 1355.0, width: rw },
        RoadSegment { x1: 1385.0, y1: 1355.0, x2: 2215.0, y2: 1355.0, width: rw },
        // Full-width mid boulevards passing north and south of the fountain plaza
        RoadSegment { x1: 85.0, y1: 498.0, x2: 2215.0, y2: 498.0, width: rw },
        RoadSegment { x1: 85.0, y1: 942.0, x2: 2215.0, y2: 942.0, width: rw },
        // 6 vertical streets
        RoadSegment { x1: 85.0, y1: 85.0, x2: 85.0, y2: 1355.0, width: rw },
        RoadSegment { x1: 500.0, y1: 85.0, x2: 500.0, y2: 1355.0, width: rw },
        RoadSegment { x1: 915.0, y1: 85.0, x2: 915.0, y2: 1355.0, width: rw },
        RoadSegment { x1: 1385.0, y1: 85.0, x2: 1385.0, y2: 1355.0, width: rw },
        RoadSegment { x1: 1800.0, y1: 85.0, x2: 1800.0, y2: 1355.0, width: rw },
        RoadSegment { x1: 2215.0, y1: 85.0, x2: 2215.0, y2: 1355.0, width: rw },
    ];

    let spawns = match mode {
        GameMode::OneVsOne => vec![
            SpawnPoint { x: 500.0, y: 720.0, hull_angle: 0.0, turret_angle: 0.0, team: Team::Blue },
            SpawnPoint { x: 1800.0, y: 720.0, hull_angle: PI, turret_angle: PI, team: Team::Red },
        ],
        GameMode::TwoVsTwo => vec![
            SpawnPoint { x: 85.0, y: 85.0, hull_angle: 0.0, turret_angle: 0.0, team: Team::Blue },
            SpawnPoint { x: 915.0, y: 1355.0, hull_angle: -PI * 0.5, turret_angle: -PI * 0.5, team: Team::Blue },
            SpawnPoint { x: 2215.0, y: 85.0, hull_angle: PI, turret_angle: PI, team: Team::Red },
            SpawnPoint { x: 1385.0, y: 1355.0, hull_angle: -PI * 0.5, turret_angle: -PI * 0.5, team: Team::Red },
        ],
        GameMode::FreeForAll => vec![
            SpawnPoint { x: 500.0, y: 720.0, hull_angle: 0.0, turret_angle: 0.0, team: Team::Free(0) },
            SpawnPoint { x: 1800.0, y: 720.0, hull_angle: PI, turret_angle: PI, team: Team::Free(1) },
            SpawnPoint { x: 85.0, y: 85.0, hull_angle: 0.0, turret_angle: 0.0, team: Team::Free(2) },
            SpawnPoint { x: 2215.0, y: 85.0, hull_angle: PI, turret_angle: PI, team: Team::Free(3) },
            SpawnPoint { x: 915.0, y: 1355.0, hull_angle: -PI * 0.5, turret_angle: -PI * 0.5, team: Team::Free(4) },
            SpawnPoint { x: 1385.0, y: 1355.0, hull_angle: -PI * 0.5, turret_angle: -PI * 0.5, team: Team::Free(5) },
        ],
    };

    ArenaConfig {
        mode,
        map: MapId::CitySquare,
        theme: ArenaTheme::City,
        world_width: w,
        world_height: h,
        obstacles,
        bridges: Vec::new(),
        trees: Vec::new(),
        roads,
        spawns,
    }
}

/// "Üçüz Köprüler" — lush meadow grassland split by a central river with 3 bridges,
/// symmetric rock boulders for angling/cover, decorative trees, and 6 spawn points.
fn triple_bridges_arena(mode: GameMode) -> ArenaConfig {
    let w = 2200.0;
    let h = 1360.0;

    let obstacles = vec![
        // Central river water segments (impassable to tanks, shells fly freely over water!)
        Obstacle::new("water_north", 910.0, 0.0, 380.0, 175.0, 0.0, ObstacleKind::Water),
        Obstacle::new("water_mid_top", 910.0, 385.0, 380.0, 185.0, 0.0, ObstacleKind::Water),
        Obstacle::new("water_mid_bot", 910.0, 780.0, 380.0, 185.0, 0.0, ObstacleKind::Water),
        Obstacle::new("water_south", 910.0, 1175.0, 380.0, 185.0, 0.0, ObstacleKind::Water),
        // Left bank rocks (KAYA)
        Obstacle::new("rock_lt", 495.0, 165.0, 115.0, 110.0, 26.0, ObstacleKind::Rock),
        Obstacle::new("rock_l_big", 265.0, 595.0, 175.0, 225.0, 34.0, ObstacleKind::Rock),
        Obstacle::new("rock_lm_up", 640.0, 445.0, 115.0, 115.0, 26.0, ObstacleKind::Rock),
        Obstacle::new("rock_lm_dn", 675.0, 845.0, 110.0, 110.0, 26.0, ObstacleKind::Rock),
        Obstacle::new("rock_lb", 485.0, 1075.0, 120.0, 115.0, 26.0, ObstacleKind::Rock),
        // Right bank rocks (mirrored KAYA)
        Obstacle::new("rock_rt", 1590.0, 165.0, 115.0, 110.0, 26.0, ObstacleKind::Rock),
        Obstacle::new("rock_r_big", 1715.0, 570.0, 175.0, 225.0, 34.0, ObstacleKind::Rock),
        Obstacle::new("rock_rm_up", 1445.0, 445.0, 115.0, 115.0, 26.0, ObstacleKind::Rock),
        Obstacle::new("rock_rm_dn", 1415.0, 845.0, 110.0, 110.0, 26.0, ObstacleKind::Rock),
        Obstacle::new("rock_rb", 1595.0, 1075.0, 120.0, 115.0, 26.0, ObstacleKind::Rock),
    ];

    let bridges = vec![
        BridgeRect { x: 895.0, y: 175.0, w: 410.0, h: 210.0 },
        BridgeRect { x: 895.0, y: 570.0, w: 410.0, h: 210.0 },
        BridgeRect { x: 895.0, y: 965.0, w: 410.0, h: 210.0 },
    ];

    let trees = vec![
        // Left bank trees
        TreeProp { x: 145.0, y: 395.0, radius: 34.0 },
        TreeProp { x: 455.0, y: 405.0, radius: 32.0 },
        TreeProp { x: 755.0, y: 165.0, radius: 34.0 },
        TreeProp { x: 465.0, y: 920.0, radius: 34.0 },
        // Right bank trees
        TreeProp { x: 1475.0, y: 175.0, radius: 34.0 },
        TreeProp { x: 1685.0, y: 405.0, radius: 32.0 },
        TreeProp { x: 2015.0, y: 425.0, radius: 34.0 },
        TreeProp { x: 1765.0, y: 920.0, radius: 34.0 },
        TreeProp { x: 1485.0, y: 1210.0, radius: 34.0 },
    ];

    let spawns = match mode {
        GameMode::OneVsOne => vec![
            SpawnPoint { x: 150.0, y: 680.0, hull_angle: 0.0, turret_angle: 0.0, team: Team::Blue },
            SpawnPoint { x: 2050.0, y: 680.0, hull_angle: PI, turret_angle: PI, team: Team::Red },
        ],
        GameMode::TwoVsTwo => vec![
            SpawnPoint { x: 330.0, y: 210.0, hull_angle: 0.0, turret_angle: 0.0, team: Team::Blue },
            SpawnPoint { x: 290.0, y: 1155.0, hull_angle: 0.0, turret_angle: 0.0, team: Team::Blue },
            SpawnPoint { x: 1885.0, y: 220.0, hull_angle: PI, turret_angle: PI, team: Team::Red },
            SpawnPoint { x: 1910.0, y: 1155.0, hull_angle: PI, turret_angle: PI, team: Team::Red },
        ],
        GameMode::FreeForAll => vec![
            SpawnPoint { x: 150.0, y: 680.0, hull_angle: 0.0, turret_angle: 0.0, team: Team::Free(0) },
            SpawnPoint { x: 2050.0, y: 680.0, hull_angle: PI, turret_angle: PI, team: Team::Free(1) },
            SpawnPoint { x: 330.0, y: 210.0, hull_angle: 0.0, turret_angle: 0.0, team: Team::Free(2) },
            SpawnPoint { x: 1910.0, y: 1155.0, hull_angle: PI, turret_angle: PI, team: Team::Free(3) },
            SpawnPoint { x: 1885.0, y: 220.0, hull_angle: PI, turret_angle: PI, team: Team::Free(4) },
            SpawnPoint { x: 290.0, y: 1155.0, hull_angle: 0.0, turret_angle: 0.0, team: Team::Free(5) },
        ],
    };

    ArenaConfig {
        mode,
        map: MapId::TripleBridges,
        theme: ArenaTheme::Grassland,
        world_width: w,
        world_height: h,
        obstacles,
        bridges,
        trees,
        roads: Vec::new(),
        spawns,
    }
}

/// Returns the deterministic arena layout (obstacles + spawns) for the given game mode.
pub fn arena_for_mode(mode: GameMode) -> ArenaConfig {
    match mode {
        GameMode::OneVsOne => ArenaConfig {
            mode,
            map: MapId::SteelArena,
            theme: ArenaTheme::Industrial,
            world_width: WORLD_WIDTH_1V1,
            world_height: WORLD_HEIGHT_1V1,
            bridges: Vec::new(),
            trees: Vec::new(),
            roads: Vec::new(),
            obstacles: vec![
                // Center heavy concrete citadel (breaks spawn-to-spawn direct fire)
                Obstacle::new("center_bunker", 815.0, 465.0, 170.0, 170.0, 34.0, ObstacleKind::Bunker),
                // Left-side cover blocks (great for sidescraping)
                Obstacle::new("left_top_wall", 430.0, 210.0, 145.0, 68.0, 26.0, ObstacleKind::Concrete),
                Obstacle::new("left_bot_wall", 430.0, 822.0, 145.0, 68.0, 26.0, ObstacleKind::Concrete),
                Obstacle::new("left_mid_pillar", 560.0, 495.0, 74.0, 110.0, 24.0, ObstacleKind::Steel),
                // Right-side mirrored cover blocks
                Obstacle::new("right_top_wall", 1225.0, 210.0, 145.0, 68.0, 26.0, ObstacleKind::Concrete),
                Obstacle::new("right_bot_wall", 1225.0, 822.0, 145.0, 68.0, 26.0, ObstacleKind::Concrete),
                Obstacle::new("right_mid_pillar", 1166.0, 495.0, 74.0, 110.0, 24.0, ObstacleKind::Steel),
                // Top and bottom flank cover
                Obstacle::new("north_barricade", 830.0, 120.0, 140.0, 58.0, 22.0, ObstacleKind::Concrete),
                Obstacle::new("south_barricade", 830.0, 922.0, 140.0, 58.0, 22.0, ObstacleKind::Concrete),
            ],
            spawns: vec![
                SpawnPoint {
                    x: 220.0,
                    y: 550.0,
                    hull_angle: 0.0,
                    turret_angle: 0.0,
                    team: Team::Blue,
                },
                SpawnPoint {
                    x: 1580.0,
                    y: 550.0,
                    hull_angle: PI,
                    turret_angle: PI,
                    team: Team::Red,
                },
            ],
        },
        GameMode::TwoVsTwo => ArenaConfig {
            mode,
            map: MapId::SteelArena,
            theme: ArenaTheme::Industrial,
            world_width: WORLD_WIDTH_2V2,
            world_height: WORLD_HEIGHT_2V2,
            bridges: Vec::new(),
            trees: Vec::new(),
            roads: Vec::new(),
            obstacles: vec![
                Obstacle::new("center_bunker", 910.0, 540.0, 180.0, 180.0, 36.0, ObstacleKind::Bunker),
                Obstacle::new("left_top_wall", 460.0, 220.0, 155.0, 70.0, 26.0, ObstacleKind::Concrete),
                Obstacle::new("left_bot_wall", 460.0, 970.0, 155.0, 70.0, 26.0, ObstacleKind::Concrete),
                Obstacle::new("left_mid_pillar", 620.0, 570.0, 78.0, 120.0, 24.0, ObstacleKind::Steel),
                Obstacle::new("right_top_wall", 1385.0, 220.0, 155.0, 70.0, 26.0, ObstacleKind::Concrete),
                Obstacle::new("right_bot_wall", 1385.0, 970.0, 155.0, 70.0, 26.0, ObstacleKind::Concrete),
                Obstacle::new("right_mid_pillar", 1302.0, 570.0, 78.0, 120.0, 24.0, ObstacleKind::Steel),
                Obstacle::new("north_barricade", 920.0, 130.0, 160.0, 62.0, 22.0, ObstacleKind::Concrete),
                Obstacle::new("south_barricade", 920.0, 1068.0, 160.0, 62.0, 22.0, ObstacleKind::Concrete),
                Obstacle::new("mid_nw_cover", 720.0, 340.0, 90.0, 60.0, 20.0, ObstacleKind::Steel),
                Obstacle::new("mid_sw_cover", 720.0, 860.0, 90.0, 60.0, 20.0, ObstacleKind::Steel),
                Obstacle::new("mid_ne_cover", 1190.0, 340.0, 90.0, 60.0, 20.0, ObstacleKind::Steel),
                Obstacle::new("mid_se_cover", 1190.0, 860.0, 90.0, 60.0, 20.0, ObstacleKind::Steel),
            ],
            spawns: vec![
                SpawnPoint {
                    x: 220.0,
                    y: 380.0,
                    hull_angle: 0.0,
                    turret_angle: 0.0,
                    team: Team::Blue,
                },
                SpawnPoint {
                    x: 220.0,
                    y: 880.0,
                    hull_angle: 0.0,
                    turret_angle: 0.0,
                    team: Team::Blue,
                },
                SpawnPoint {
                    x: 1780.0,
                    y: 380.0,
                    hull_angle: PI,
                    turret_angle: PI,
                    team: Team::Red,
                },
                SpawnPoint {
                    x: 1780.0,
                    y: 880.0,
                    hull_angle: PI,
                    turret_angle: PI,
                    team: Team::Red,
                },
            ],
        },
        GameMode::FreeForAll => {
            let cx = WORLD_WIDTH_FFA * 0.5;
            let cy = WORLD_HEIGHT_FFA * 0.5;
            let ffa_points: [(f32, f32, u8); 6] = [
                (200.0, 750.0, 0),
                (2000.0, 750.0, 1),
                (520.0, 210.0, 2),
                (1680.0, 1290.0, 3),
                (1680.0, 210.0, 4),
                (520.0, 1290.0, 5),
            ];
            let spawns = ffa_points
                .iter()
                .map(|&(x, y, slot)| {
                    let facing = (cy - y).atan2(cx - x);
                    SpawnPoint {
                        x,
                        y,
                        hull_angle: facing,
                        turret_angle: facing,
                        team: Team::Free(slot),
                    }
                })
                .collect();

            ArenaConfig {
                mode,
                map: MapId::SteelArena,
                theme: ArenaTheme::Industrial,
                world_width: WORLD_WIDTH_FFA,
                world_height: WORLD_HEIGHT_FFA,
                bridges: Vec::new(),
                trees: Vec::new(),
                roads: Vec::new(),
                obstacles: vec![
                    Obstacle::new("center_citadel", 1010.0, 660.0, 180.0, 180.0, 38.0, ObstacleKind::Bunker),
                    Obstacle::new("inner_west", 680.0, 690.0, 74.0, 120.0, 26.0, ObstacleKind::Steel),
                    Obstacle::new("inner_east", 1446.0, 690.0, 74.0, 120.0, 26.0, ObstacleKind::Steel),
                    Obstacle::new("inner_nw", 770.0, 390.0, 130.0, 64.0, 24.0, ObstacleKind::Concrete),
                    Obstacle::new("inner_ne", 1300.0, 390.0, 130.0, 64.0, 24.0, ObstacleKind::Concrete),
                    Obstacle::new("inner_sw", 770.0, 1046.0, 130.0, 64.0, 24.0, ObstacleKind::Concrete),
                    Obstacle::new("inner_se", 1300.0, 1046.0, 130.0, 64.0, 24.0, ObstacleKind::Concrete),
                    Obstacle::new("outer_north", 1030.0, 170.0, 140.0, 60.0, 22.0, ObstacleKind::Concrete),
                    Obstacle::new("outer_south", 1030.0, 1270.0, 140.0, 60.0, 22.0, ObstacleKind::Concrete),
                    Obstacle::new("outer_west_n", 410.0, 440.0, 95.0, 62.0, 22.0, ObstacleKind::Concrete),
                    Obstacle::new("outer_west_s", 410.0, 998.0, 95.0, 62.0, 22.0, ObstacleKind::Concrete),
                    Obstacle::new("outer_east_n", 1695.0, 440.0, 95.0, 62.0, 22.0, ObstacleKind::Concrete),
                    Obstacle::new("outer_east_s", 1695.0, 998.0, 95.0, 62.0, 22.0, ObstacleKind::Concrete),
                ],
                spawns,
            }
        }
    }
}
