use serde::{Deserialize, Serialize};

use crate::config::{Obstacle, SHELL_SPEC, TANK_SPEC};
use crate::math::{
    angle_diff, clamp, deg_to_rad, rad_to_deg, segment_vs_aabb, segment_vs_obb, Vec2,
};
use crate::protocol::{ArmorFace, TankSnapshot};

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

/// Compute shell penetration after distance falloff and prior ricochet loss.
pub fn compute_shell_penetration(base_pen: f32, distance_traveled: f32, bounces: u8) -> f32 {
    let bounce_mult = SHELL_SPEC.ricochet_pen_mult.powi(i32::from(bounces));
    let raw = (base_pen - distance_traveled * SHELL_SPEC.pen_drop_per_unit) * bounce_mult;
    raw.max(SHELL_SPEC.min_pen * bounce_mult)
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

/// Core armor penetration & ricochet resolver.
/// Shared between live physics simulation AND tactical aiming overlay.
pub fn evaluate_armor_impact(
    face: ArmorFace,
    impact_angle_deg: f32,
    shell_pen: f32,
) -> ArmorEval {
    let base_armor = TANK_SPEC.armor_for(face);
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
        let damage = (SHELL_SPEC.damage as f32 * mult).round() as i32;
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
    let dir_x = shooter.turret_angle.cos();
    let dir_y = shooter.turret_angle.sin();
    let start_x = shooter.x + dir_x * TANK_SPEC.barrel_length;
    let start_y = shooter.y + dir_y * TANK_SPEC.barrel_length;

    // Check if the barrel itself is clipped inside an obstacle
    for o in obstacles {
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
    let mut best_target_id: Option<&str> = None;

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
                best_target_id = Some(target.id.as_str());
            }
        }
    }

    if let (Some(tank_hit), Some(target_id)) = (best_tank_hit, best_target_id) {
        let travel_dist = tank_hit.t * max_range;
        let impact_angle_deg =
            compute_impact_angle_deg(dir_x, dir_y, tank_hit.world_nx, tank_hit.world_ny);
        let shell_pen = compute_shell_penetration(SHELL_SPEC.base_pen, travel_dist, 0);
        let eval = evaluate_armor_impact(tank_hit.face, impact_angle_deg, shell_pen);
        let bounce_dir = reflect_vector(dir_x, dir_y, tank_hit.world_nx, tank_hit.world_ny);
        return ShotPreview::Tank {
            target_id: target_id.to_string(),
            start: Vec2::new(start_x, start_y),
            hit: Vec2::new(tank_hit.hit_x, tank_hit.hit_y),
            normal: Vec2::new(tank_hit.world_nx, tank_hit.world_ny),
            bounce_dir,
            eval,
        };
    }

    if let Some(h) = obs_hit {
        let impact_angle_deg = compute_impact_angle_deg(dir_x, dir_y, h.nx, h.ny);
        let wall_bounces = impact_angle_deg >= SHELL_SPEC.wall_ricochet_deg;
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
