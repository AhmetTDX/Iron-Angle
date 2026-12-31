use serde::{Deserialize, Serialize};

use crate::config::{Obstacle, SHELL_SPEC, TANK_SPEC};
use crate::math::{
    angle_diff, clamp, deg_to_rad, rad_to_deg, segment_vs_aabb, segment_vs_obb, Vec2,
};
use crate::protocol::{ArmorFace, SpecialShellKind, TankModel, TankSnapshot};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImpactOutcome {
    AutoRicochet,
    Penetration,
    Ricochet,
    NonPen,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct ArmorEval {
    pub outcome: ImpactOutcome,
    pub bounces_off: bool,
    pub face: ArmorFace,
    pub base_armor: f32,
    pub effective_armor: f32,
    pub shell_pen: f32,
    pub impact_angle_deg: f32,
    pub damage: i32,
    pub is_crit: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ShotPreview {
    Tank {
        target_id: String,
        start: Vec2,
        hit: Vec2,
        normal: Vec2,
        bounce_dir: Vec2,
        eval: ArmorEval,
    },
    Obstacle {
        start: Vec2,
        hit: Vec2,
        normal: Vec2,
        impact_angle_deg: f32,
        wall_bounces: bool,
        bounce_dir: Vec2,
    },
    None {
        start: Vec2,
        end: Vec2,
    },
}

/// Flat-shot penetration calibration so same-tier guns cleanly penetrate unangled
/// front armor (~0°–24°) while proper diamond angling (~30°–40°) reliably ricochets,
/// matching the classic Iron Angle feel across all 6 tiers.
const COMBAT_PEN_CALIBRATION: f32 = 1.22;

/// Compute shell penetration after distance falloff and prior ricochet loss.
pub fn compute_shell_penetration(base_pen: f32, distance_traveled: f32, bounces: u8) -> f32 {
    let bounce_mult = SHELL_SPEC.ricochet_pen_mult.powi(i32::from(bounces));
    let calibrated = base_pen * COMBAT_PEN_CALIBRATION;
    let raw = (calibrated - distance_traveled * SHELL_SPEC.pen_drop_per_unit) * bounce_mult;
    let min_pen = (base_pen * 1.05).max(80.0);
    raw.max(min_pen * bounce_mult)
}

/// Calculate impact angle from outward surface normal in degrees.
/// 0 deg = flat perpendicular impact; 90 deg = parallel grazing impact.
pub fn compute_impact_angle_deg(dir_x: f32, dir_y: f32, normal_x: f32, normal_y: f32) -> f32 {
    let dot = dir_x * normal_x + dir_y * normal_y;
    let cos_theta = clamp(-dot, 0.0, 1.0);
    rad_to_deg(cos_theta.acos())
}

/// Reflect unit direction vector across outward unit normal.
pub fn reflect_vector(dir_x: f32, dir_y: f32, normal_x: f32, normal_y: f32) -> Vec2 {
    let dot = dir_x * normal_x + dir_y * normal_y;
    Vec2::new(dir_x - 2.0 * dot * normal_x, dir_y - 2.0 * dot * normal_y)
}

/// Core armor penetration & ricochet resolver (default Altay armor & damage).
pub fn evaluate_armor_impact(
    face: ArmorFace,
    impact_angle_deg: f32,
    shell_pen: f32,
) -> ArmorEval {
    evaluate_armor_impact_for(
        TankModel::default(),
        face,
        impact_angle_deg,
        shell_pen,
        TANK_SPEC.damage,
    )
}

/// Core armor penetration & ricochet resolver parameterized by target tank model & shell base damage.
/// Shared between live physics simulation AND tactical aiming overlay.
pub fn evaluate_armor_impact_for(
    target_model: TankModel,
    face: ArmorFace,
    impact_angle_deg: f32,
    shell_pen: f32,
    base_damage: i32,
) -> ArmorEval {
    let base_armor = target_model.spec().armor_for(face);
    let cos_theta = deg_to_rad(impact_angle_deg).cos().max(0.08);
    let effective_armor = base_armor / cos_theta;

    if impact_angle_deg >= SHELL_SPEC.auto_ricochet_deg {
        return ArmorEval {
            outcome: ImpactOutcome::AutoRicochet,
            bounces_off: true,
            face,
            base_armor,
            effective_armor,
            shell_pen,
            impact_angle_deg,
            damage: 0,
            is_crit: false,
        };
    }

    if shell_pen >= effective_armor {
        let is_crit = face == ArmorFace::Rear;
        let mult = if is_crit {
            SHELL_SPEC.rear_crit_multiplier
        } else {
            1.0
        };
        let damage = (base_damage as f32 * mult).round() as i32;
        return ArmorEval {
            outcome: ImpactOutcome::Penetration,
            bounces_off: false,
            face,
            base_armor,
            effective_armor,
            shell_pen,
            impact_angle_deg,
            damage,
            is_crit,
        };
    }

    let bounces_off = impact_angle_deg >= SHELL_SPEC.non_pen_ricochet_deg;
    ArmorEval {
        outcome: if bounces_off {
            ImpactOutcome::Ricochet
        } else {
            ImpactOutcome::NonPen
        },
        bounces_off,
        face,
        base_armor,
        effective_armor,
        shell_pen,
        impact_angle_deg,
        damage: 0,
        is_crit: false,
    }
}

/// Signed angle (in degrees, -180..180) from a defender's hull forward vector toward a threat position.
/// Useful for the HUD Armor Angle Compass (Zirh Aci Radari): ~35-42 deg is the diamond sweet spot.
pub fn hull_angle_to_threat_deg(
    defender_pos: Vec2,
    defender_hull_angle: f32,
    threat_pos: Vec2,
) -> f32 {
    let to_threat = (threat_pos.y - defender_pos.y).atan2(threat_pos.x - defender_pos.x);
    rad_to_deg(angle_diff(defender_hull_angle, to_threat))
}

/// Raycast along a shooter's current turret line to preview exact impact
/// on the closest enemy tank (or obstacle) for the Tactical Armor Overlay.
pub fn preview_turret_shot(
    shooter: &TankSnapshot,
    targets: &[TankSnapshot],
    obstacles: &[Obstacle],
    max_range: f32,
) -> ShotPreview {
    preview_turret_shot_with_rules(shooter, targets, obstacles, max_range, false)
}

/// Same as `preview_turret_shot`, also reflecting off walls at any angle when `bouncy_walls` is enabled.
pub fn preview_turret_shot_with_rules(
    shooter: &TankSnapshot,
    targets: &[TankSnapshot],
    obstacles: &[Obstacle],
    max_range: f32,
    bouncy_walls: bool,
) -> ShotPreview {
    let shooter_spec = shooter.tank_model.spec();
    let dir_x = shooter.turret_angle.cos();
    let dir_y = shooter.turret_angle.sin();
    let start_x = shooter.x + dir_x * shooter_spec.barrel_length;
    let start_y = shooter.y + dir_y * shooter_spec.barrel_length;

    // Check if the barrel itself is clipped inside a solid obstacle (water does not block barrels)
    for o in obstacles {
        if !o.blocks_shells {
            continue;
        }
        if let Some(clip) = segment_vs_aabb(
            shooter.x,
            shooter.y,
            start_x,
            start_y,
            o.x,
            o.y,
            o.x + o.w,
            o.y + o.h,
        ) {
            let impact_angle_deg = compute_impact_angle_deg(dir_x, dir_y, clip.nx, clip.ny);
            let wall_bounces = impact_angle_deg >= SHELL_SPEC.wall_ricochet_deg;
            let bounce_dir = reflect_vector(dir_x, dir_y, clip.nx, clip.ny);
            return ShotPreview::Obstacle {
                start: Vec2::new(shooter.x, shooter.y),
                hit: Vec2::new(clip.hit_x, clip.hit_y),
                normal: Vec2::new(clip.nx, clip.ny),
                impact_angle_deg,
                wall_bounces,
                bounce_dir,
            };
        }
    }

    let end_x = start_x + dir_x * max_range;
    let end_y = start_y + dir_y * max_range;

    let mut best_obs_t = 1.0_f32;
    let mut obs_hit = None;
    for o in obstacles {
        if !o.blocks_shells {
            continue;
        }
        if let Some(h) = segment_vs_aabb(
            start_x,
            start_y,
            end_x,
            end_y,
            o.x,
            o.y,
            o.x + o.w,
            o.y + o.h,
        ) {
            if h.t < best_obs_t {
                best_obs_t = h.t;
                obs_hit = Some(h);
            }
        }
    }

    let mut best_tank_t = best_obs_t;
    let mut best_tank_hit = None;
    let mut best_target: Option<&TankSnapshot> = None;

    for target in targets {
        if !target.alive || target.id == shooter.id || shooter.team.is_ally_of(target.team) {
            continue;
        }
        if let Some(h) = segment_vs_obb(
            start_x,
            start_y,
            end_x,
            end_y,
            target.x,
            target.y,
            target.hull_angle,
            TANK_SPEC.half_length,
            TANK_SPEC.half_width,
        ) {
            if h.t < best_tank_t {
                best_tank_t = h.t;
                best_tank_hit = Some(h);
                best_target = Some(target);
            }
        }
    }

    if let (Some(tank_hit), Some(target)) = (best_tank_hit, best_target) {
        let travel_dist = tank_hit.t * max_range;
        let impact_angle_deg =
            compute_impact_angle_deg(dir_x, dir_y, tank_hit.world_nx, tank_hit.world_ny);
        let base_pen = if shooter.loaded_special_shell == SpecialShellKind::HighPen {
            shooter_spec.penetration * 1.45
        } else {
            shooter_spec.penetration
        };
        let shell_pen = compute_shell_penetration(base_pen, travel_dist, 0);
        let eval = evaluate_armor_impact_for(
            target.tank_model,
            tank_hit.face,
            impact_angle_deg,
            shell_pen,
            shooter_spec.damage,
        );
        let bounce_dir = reflect_vector(dir_x, dir_y, tank_hit.world_nx, tank_hit.world_ny);
        return ShotPreview::Tank {
            target_id: target.id.clone(),
            start: Vec2::new(start_x, start_y),
            hit: Vec2::new(tank_hit.hit_x, tank_hit.hit_y),
            normal: Vec2::new(tank_hit.world_nx, tank_hit.world_ny),
            bounce_dir,
            eval,
        };
    }

    if let Some(h) = obs_hit {
        let impact_angle_deg = compute_impact_angle_deg(dir_x, dir_y, h.nx, h.ny);
        let wall_bounces = bouncy_walls
            || shooter.loaded_special_shell == SpecialShellKind::Ricochet5
            || impact_angle_deg >= SHELL_SPEC.wall_ricochet_deg;
        let bounce_dir = reflect_vector(dir_x, dir_y, h.nx, h.ny);
        return ShotPreview::Obstacle {
            start: Vec2::new(start_x, start_y),
            hit: Vec2::new(h.hit_x, h.hit_y),
            normal: Vec2::new(h.nx, h.ny),
            impact_angle_deg,
            wall_bounces,
            bounce_dir,
        };
    }

    ShotPreview::None {
        start: Vec2::new(start_x, start_y),
        end: Vec2::new(end_x, end_y),
    }
}
