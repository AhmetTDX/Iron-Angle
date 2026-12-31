use std::f32::consts::PI;

use crate::config::{Obstacle, TANK_SPEC};
use crate::math::{
    angle_diff, clamp, deg_to_rad, dist, has_line_of_sight, normalize_angle, segment_vs_aabb,
    segment_vs_obb, Vec2,
};
use crate::protocol::{Difficulty, GameMode, PlayerInput, TankSnapshot};

#[derive(Debug, Clone, Copy)]
struct DifficultyProfile {
    ideal_angle_deg: f32,
    lead_factor: f32,
    aim_jitter_rad: f32,
    fire_alignment_rad: f32,
    reaction_interval: f32,
    wiggle_amp_deg: f32,
}

fn profile_for(difficulty: Difficulty) -> DifficultyProfile {
    match difficulty {
        Difficulty::Easy => DifficultyProfile {
            ideal_angle_deg: 22.0, // Light angling so player can penetrate with clean shots
            lead_factor: 0.25,
            aim_jitter_rad: 0.085,
            fire_alignment_rad: 0.14,
            reaction_interval: 0.45,
            wiggle_amp_deg: 4.0,
        },
        Difficulty::Medium => DifficultyProfile {
            ideal_angle_deg: 30.0, // Tactical 25°–35° diamond angling to bounce incoming AP
            lead_factor: 0.65,
            aim_jitter_rad: 0.032,
            fire_alignment_rad: 0.075,
            reaction_interval: 0.22,
            wiggle_amp_deg: 5.0,
        },
        Difficulty::Hard => DifficultyProfile {
            ideal_angle_deg: 34.0, // Sharp ~30°–35° tactical diamond angling + sidescrape
            lead_factor: 0.92,
            aim_jitter_rad: 0.01,
            fire_alignment_rad: 0.045,
            reaction_interval: 0.10,
            wiggle_amp_deg: 6.0,
        },
    }
}

#[derive(Debug, Clone)]
pub struct BotBrain {
    pub angle_side: f32,
    pub side_switch_timer: f32,
    pub unstuck_timer: f32,
    pub unstuck_turn: f32,
    pub last_check_pos: Option<Vec2>,
    pub stuck_check_timer: f32,
    pub aim_offset: f32,
    pub aim_refresh_timer: f32,
    pub phase_seed: f32,
}

impl BotBrain {
    pub fn new(seed: u64) -> Self {
        let side = if seed % 2 == 0 { 1.0 } else { -1.0 };
        let phase = ((seed % 37) as f32) * 0.47;
        Self {
            angle_side: side,
            side_switch_timer: 3.0 + ((seed % 5) as f32) * 0.45,
            unstuck_timer: 0.0,
            unstuck_turn: side,
            last_check_pos: None,
            stuck_check_timer: 0.6,
            aim_offset: 0.0,
            aim_refresh_timer: 0.0,
            phase_seed: phase,
        }
    }
}

impl Default for BotBrain {
    fn default() -> Self {
        Self::new(0)
    }
}

fn cast_whisker(
    x: f32,
    y: f32,
    angle: f32,
    length: f32,
    obstacles: &[Obstacle],
    world_w: f32,
    world_h: f32,
) -> f32 {
    let ex = x + angle.cos() * length;
    let ey = y + angle.sin() * length;
    let mut best = 1.0_f32;

    if ex < 45.0 || ex > world_w - 45.0 || ey < 45.0 || ey > world_h - 45.0 {
        best = best.min(0.45);
    }

    let pad = 34.0;
    for o in obstacles {
        if let Some(hit) = segment_vs_aabb(
            x,
            y,
            ex,
            ey,
            o.x - pad,
            o.y - pad,
            o.x + o.w + pad,
            o.y + o.h + pad,
        ) {
            if hit.t < best {
                best = hit.t;
            }
        }
    }
    best
}

/// Select the highest-priority valid enemy target for a bot in 1v1, 2v2, or FFA.
/// - Team-aware in 1v1 and 2v2 (never targets teammates).
/// - Threat & opportunity weighted in 2v2 and FFA (proximity, clear LOS, low HP finish).
pub fn select_bot_target<'a>(
    bot: &TankSnapshot,
    tanks: &'a [TankSnapshot],
    mode: GameMode,
    obstacles: &[Obstacle],
) -> Option<&'a TankSnapshot> {
    let mut best: Option<(&TankSnapshot, f32)> = None;

    for candidate in tanks {
        if !candidate.alive || candidate.id == bot.id {
            continue;
        }
        if mode.is_team_mode() && bot.team.is_ally_of(candidate.team) {
            continue;
        }

        let d = dist(bot.x, bot.y, candidate.x, candidate.y);
        let los = has_line_of_sight(bot.x, bot.y, candidate.x, candidate.y, obstacles);

        // Lower score = higher priority
        let mut score = d;
        if los {
            score -= 260.0;
        }
        // Prefer finishing wounded enemies
        let hp_ratio = (candidate.hp as f32 / candidate.max_hp.max(1) as f32).clamp(0.0, 1.0);
        score -= (1.0 - hp_ratio) * 180.0;

        // In FFA, strongly prioritize immediate close-range threats
        if mode == GameMode::FreeForAll && d < 420.0 {
            score -= 150.0;
        }

        match best {
            None => best = Some((candidate, score)),
            Some((_, best_score)) if score < best_score => best = Some((candidate, score)),
            _ => {}
        }
    }

    best.map(|(t, _)| t)
}

/// Computes tactical AI input for 1v1, 2v2, and FFA.
/// Returns `(PlayerInput, ai_state_label)`.
#[allow(clippy::too_many_arguments)]
pub fn compute_bot_input(
    tanks: &[TankSnapshot],
    bot: &TankSnapshot,
    brain: &mut BotBrain,
    mode: GameMode,
    difficulty: Difficulty,
    friendly_fire: bool,
    obstacles: &[Obstacle],
    world_width: f32,
    world_height: f32,
    tick: u64,
    time: f32,
    dt: f32,
) -> (PlayerInput, String) {
    if !bot.alive {
        return (
            PlayerInput {
                aim_x: bot.x,
                aim_y: bot.y,
                ..PlayerInput::default()
            },
            String::new(),
        );
    }

    let Some(target) = select_bot_target(bot, tanks, mode, obstacles) else {
        return (
            PlayerInput {
                aim_x: bot.x + bot.turret_angle.cos() * 120.0,
                aim_y: bot.y + bot.turret_angle.sin() * 120.0,
                ..PlayerInput::default()
            },
            "BEKLİYOR".to_string(),
        );
    };

    let profile = profile_for(difficulty);

    // Periodic angle-side switch so the bot feels alive and unpredictable
    brain.side_switch_timer -= dt;
    if brain.side_switch_timer <= 0.0 {
        brain.angle_side *= -1.0;
        brain.side_switch_timer = 3.2 + ((tick % 5) as f32) * 0.55;
    }

    // Stuck detection
    brain.stuck_check_timer -= dt;
    if brain.stuck_check_timer <= 0.0 {
        brain.stuck_check_timer = 0.55;
        if let Some(prev) = brain.last_check_pos {
            let moved = dist(bot.x, bot.y, prev.x, prev.y);
            if moved < 10.0 && bot.speed.abs() < 25.0 {
                let los_now = has_line_of_sight(bot.x, bot.y, target.x, target.y, obstacles);
                if !los_now {
                    brain.unstuck_timer = 0.75;
                    brain.unstuck_turn = -brain.unstuck_turn;
                }
            }
        }
        brain.last_check_pos = Some(Vec2::new(bot.x, bot.y));
    }

    // Target geometry & Line of Sight
    let dx = target.x - bot.x;
    let dy = target.y - bot.y;
    let distance = dx.hypot(dy);
    let angle_to_target = dy.atan2(dx);
    let los = has_line_of_sight(bot.x, bot.y, target.x, target.y, obstacles);

    // Aim calculation with velocity lead
    brain.aim_refresh_timer -= dt;
    if brain.aim_refresh_timer <= 0.0 {
        brain.aim_refresh_timer = profile.reaction_interval;
        let wave = (time * 7.3 + (tick as f32) * 0.13 + brain.phase_seed).sin();
        brain.aim_offset = wave * profile.aim_jitter_rad;
    }

    let bot_spec = bot.tank_model.spec();
    let travel_time = (distance / bot_spec.shell_speed) * profile.lead_factor;
    let lead_x = target.x + target.vx * travel_time;
    let lead_y = target.y + target.vy * travel_time;
    let lead_angle = (lead_y - bot.y).atan2(lead_x - bot.x) + brain.aim_offset;
    let aim_dist = distance.max(120.0);
    let aim_x = bot.x + lead_angle.cos() * aim_dist;
    let aim_y = bot.y + lead_angle.sin() * aim_dist;

    let throttle: f32;
    let steer: f32;
    let ai_label: String;

    if brain.unstuck_timer > 0.0 {
        brain.unstuck_timer -= dt;
        throttle = -0.85;
        steer = brain.unstuck_turn;
        ai_label = "MANEVRA".to_string();
    } else if !los {
        ai_label = "KANAT MANEVRASI".to_string();

        let lane_offset = if bot.y < world_height * 0.5 {
            -0.68
        } else {
            0.68
        };
        let candidate_a = normalize_angle(angle_to_target + lane_offset);
        let candidate_b = normalize_angle(angle_to_target - lane_offset);
        let clear_a = cast_whisker(
            bot.x,
            bot.y,
            candidate_a,
            220.0,
            obstacles,
            world_width,
            world_height,
        );
        let clear_b = cast_whisker(
            bot.x,
            bot.y,
            candidate_b,
            220.0,
            obstacles,
            world_width,
            world_height,
        );

        let mut desired_heading = if clear_a >= clear_b {
            candidate_a
        } else {
            candidate_b
        };

        let fwd_clear = cast_whisker(
            bot.x,
            bot.y,
            bot.hull_angle,
            130.0,
            obstacles,
            world_width,
            world_height,
        );
        let left_clear = cast_whisker(
            bot.x,
            bot.y,
            bot.hull_angle - 0.55,
            135.0,
            obstacles,
            world_width,
            world_height,
        );
        let right_clear = cast_whisker(
            bot.x,
            bot.y,
            bot.hull_angle + 0.55,
            135.0,
            obstacles,
            world_width,
            world_height,
        );

        if fwd_clear < 0.7 {
            desired_heading = if left_clear > right_clear {
                bot.hull_angle - 0.95
            } else {
                bot.hull_angle + 0.95
            };
        }

        let diff = angle_diff(bot.hull_angle, desired_heading);
        steer = clamp(diff * 2.4, -1.0, 1.0);
        throttle = if diff.abs() > 1.3 { 0.2 } else { 0.95 };
    } else {
        // Line of sight is CLEAR -> Tactical Diamond Armor Angling & Range Control!
        let wiggle_mult = if bot.reload_timer > 0.4 { 1.0 } else { 0.35 };
        let wiggle =
            (time * 2.4 + brain.phase_seed).sin() * deg_to_rad(profile.wiggle_amp_deg) * wiggle_mult;
        let desired_hull_angle = normalize_angle(
            angle_to_target + brain.angle_side * deg_to_rad(profile.ideal_angle_deg) + wiggle,
        );

        let hull_diff = angle_diff(bot.hull_angle, desired_hull_angle);
        steer = clamp(hull_diff * 3.0, -1.0, 1.0);

        let ideal_min = 350.0;
        let ideal_max = 580.0;

        if distance > ideal_max {
            ai_label = "AÇILI İLERLEME".to_string();
            let fwd_clear = cast_whisker(
                bot.x,
                bot.y,
                bot.hull_angle,
                110.0,
                obstacles,
                world_width,
                world_height,
            );
            throttle = if fwd_clear > 0.45 { 0.72 } else { 0.0 };
        } else if distance < ideal_min {
            ai_label = "AÇILI GERİ ÇEKİLME".to_string();
            let back_clear = cast_whisker(
                bot.x,
                bot.y,
                normalize_angle(bot.hull_angle + PI),
                110.0,
                obstacles,
                world_width,
                world_height,
            );
            throttle = if back_clear > 0.45 { -0.7 } else { 0.0 };
        } else {
            ai_label = if bot.reload_timer > 0.5 {
                "ZIRH AÇISI (DOLUM)".to_string()
            } else {
                "AÇI VERİYOR".to_string()
            };
            let rock = (time * 1.9 + brain.phase_seed).sin();
            throttle = if hull_diff.abs() < 0.25 {
                rock * 0.32
            } else {
                0.0
            };
        }
    }

    // Decide when to fire
    let turret_aim_err = angle_diff(bot.turret_angle, lead_angle).abs();
    let muzzle_x = bot.x + bot.turret_angle.cos() * bot_spec.barrel_length;
    let muzzle_y = bot.y + bot.turret_angle.sin() * bot_spec.barrel_length;
    let mut clear_shot =
        los && has_line_of_sight(muzzle_x, muzzle_y, target.x, target.y, obstacles);

    // If friendly fire is enabled, avoid shooting through an allied tank
    if clear_shot && friendly_fire && mode.is_team_mode() {
        for ally in tanks {
            if !ally.alive || ally.id == bot.id || !bot.team.is_ally_of(ally.team) {
                continue;
            }
            if segment_vs_obb(
                muzzle_x,
                muzzle_y,
                target.x,
                target.y,
                ally.x,
                ally.y,
                ally.hull_angle,
                TANK_SPEC.half_length + 4.0,
                TANK_SPEC.half_width + 4.0,
            )
            .is_some()
            {
                clear_shot = false;
                break;
            }
        }
    }

    let fire = clear_shot && bot.reload_timer <= 0.0 && turret_aim_err <= profile.fire_alignment_rad;

    (
        PlayerInput {
            seq: tick as u32,
            throttle,
            steer,
            aim_x,
            aim_y,
            fire,
            fire_atgm: false,
            use_item: false,
        },
        ai_label,
    )
}
