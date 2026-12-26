use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

use crate::protocol::{ArmorFace, GameMode, Team};

pub const TICK_RATE_HZ: u32 = 60;
pub const FIXED_DT: f32 = 1.0 / 60.0;

pub const WORLD_WIDTH_1V1: f32 = 1800.0;
pub const WORLD_HEIGHT_1V1: f32 = 1100.0;

pub const WORLD_WIDTH_2V2: f32 = 2000.0;
pub const WORLD_HEIGHT_2V2: f32 = 1260.0;

pub const WORLD_WIDTH_FFA: f32 = 2200.0;
pub const WORLD_HEIGHT_FFA: f32 = 1500.0;

#[derive(Debug, Clone, Copy)]
pub struct TankSpec {
    pub half_length: f32,
    pub half_width: f32,
    pub turret_radius: f32,
    pub barrel_length: f32,
    pub max_hp: i32,
    pub max_forward_speed: f32,
    pub max_reverse_speed: f32,
    pub accel: f32,
    pub drag: f32,
    pub hull_turn_speed: f32,
    pub turret_turn_speed: f32,
    pub reload_time: f32,
    pub armor_front: f32,
    pub armor_side: f32,
    pub armor_rear: f32,
}

impl TankSpec {
    pub const fn armor_for(&self, face: ArmorFace) -> f32 {
        match face {
            ArmorFace::Front => self.armor_front,
            ArmorFace::Side => self.armor_side,
            ArmorFace::Rear => self.armor_rear,
        }
    }
}

pub const TANK_SPEC: TankSpec = TankSpec {
    half_length: 38.0,
    half_width: 24.0,
    turret_radius: 17.0,
    barrel_length: 54.0,
    max_hp: 1000,
    max_forward_speed: 195.0,
    max_reverse_speed: 118.0,
    accel: 460.0,
    drag: 5.2,
    hull_turn_speed: 1.95,
    turret_turn_speed: 2.85,
    reload_time: 2.2,
    armor_front: 105.0,
    armor_side: 60.0,
    armor_rear: 32.0,
};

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
    pen_drop_per_unit: 0.022,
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObstacleKind {
    Bunker,
    Concrete,
    Steel,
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
            kind,
        }
    }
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
    pub world_width: f32,
    pub world_height: f32,
    pub obstacles: Vec<Obstacle>,
    pub spawns: Vec<SpawnPoint>,
}

/// Returns the deterministic arena layout (obstacles + spawns) for the given game mode.
pub fn arena_for_mode(mode: GameMode) -> ArenaConfig {
    match mode {
        GameMode::OneVsOne => ArenaConfig {
            mode,
            world_width: WORLD_WIDTH_1V1,
            world_height: WORLD_HEIGHT_1V1,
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
            world_width: WORLD_WIDTH_2V2,
            world_height: WORLD_HEIGHT_2V2,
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
                world_width: WORLD_WIDTH_FFA,
                world_height: WORLD_HEIGHT_FFA,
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
