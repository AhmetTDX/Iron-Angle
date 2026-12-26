use std::collections::HashMap;

use crate::ballistics::{
    compute_impact_angle_deg, compute_shell_penetration, evaluate_armor_impact, reflect_vector,
    ImpactOutcome,
};
use crate::bot::{compute_bot_input, BotBrain};
use crate::config::{arena_for_mode, ArenaConfig, SpawnPoint, SHELL_SPEC, TANK_SPEC};
use crate::math::{
    clamp, move_angle_towards, normalize_angle, resolve_obb_vs_aabb, resolve_obb_vs_obb,
    segment_vs_aabb, segment_vs_obb,
};
use crate::protocol::{
    CombatEvent, Difficulty, GameMode, LeaderboardEntry, MatchPhase, PlayerInput, RoomConfig,
    RoundSummary, Scoreboard, ShellSnapshot, TankSnapshot, TankStats, Team, Winner, WorldSnapshot,
};

#[derive(Debug, Clone)]
pub struct ParticipantSpec {
    pub id: String,
    pub name: String,
    pub team: Team,
    pub is_bot: bool,
}

#[derive(Debug, Clone)]
pub struct TankState {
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
    pub tread_accum: f32,
    pub ai_state_label: String,
    pub stats: TankStats,
}

impl TankState {
    fn from_spawn(spec: &ParticipantSpec, spawn: SpawnPoint) -> Self {
        Self {
            id: spec.id.clone(),
            name: spec.name.clone(),
            team: spec.team,
            is_bot: spec.is_bot,
            x: spawn.x,
            y: spawn.y,
            vx: 0.0,
            vy: 0.0,
            speed: 0.0,
            hull_angle: spawn.hull_angle,
            turret_angle: spawn.turret_angle,
            hp: TANK_SPEC.max_hp,
            max_hp: TANK_SPEC.max_hp,
            alive: true,
            reload_timer: 0.4,
            recoil: 0.0,
            hit_flash: 0.0,
            ricochet_flash: 0.0,
            tread_accum: 0.0,
            ai_state_label: if spec.is_bot {
                "HAZIRLANIYOR".to_string()
            } else {
                String::new()
            },
            stats: TankStats::default(),
        }
    }

    pub fn to_snapshot(&self) -> TankSnapshot {
        TankSnapshot {
            id: self.id.clone(),
            name: self.name.clone(),
            team: self.team,
            is_bot: self.is_bot,
            x: self.x,
            y: self.y,
            vx: self.vx,
            vy: self.vy,
            speed: self.speed,
            hull_angle: self.hull_angle,
            turret_angle: self.turret_angle,
            hp: self.hp,
            max_hp: self.max_hp,
            alive: self.alive,
            reload_timer: self.reload_timer,
            recoil: self.recoil,
            hit_flash: self.hit_flash,
            ricochet_flash: self.ricochet_flash,
            ai_state_label: self.ai_state_label.clone(),
            stats: self.stats.clone(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ShellState {
    pub id: u64,
    pub owner_id: String,
    pub owner_team: Team,
    pub x: f32,
    pub y: f32,
    pub prev_x: f32,
    pub prev_y: f32,
    pub vx: f32,
    pub vy: f32,
    pub speed: f32,
    pub base_pen: f32,
    pub distance_traveled: f32,
    pub bounces: u8,
    pub age: f32,
    pub alive: bool,
}

impl ShellState {
    pub fn to_snapshot(&self) -> ShellSnapshot {
        ShellSnapshot {
            id: self.id,
            owner_id: self.owner_id.clone(),
            owner_team: self.owner_team,
            x: self.x,
            y: self.y,
            prev_x: self.prev_x,
            prev_y: self.prev_y,
            vx: self.vx,
            vy: self.vy,
            bounces: self.bounces,
        }
    }
}

#[derive(Debug, Clone)]
pub struct GameSimulation {
    config: RoomConfig,
    arena: ArenaConfig,
    tick: u64,
    time: f32,
    round: u32,
    phase: MatchPhase,
    winner: Option<Winner>,
    round_end_timer: f32,
    tanks: Vec<TankState>,
    shells: Vec<ShellState>,
    next_shell_id: u64,
    blue_score: u32,
    red_score: u32,
    player_scores: HashMap<String, u32>,
    bot_brains: HashMap<String, BotBrain>,
}

impl GameSimulation {
    pub fn new(config: RoomConfig, participants: &[ParticipantSpec], round: u32) -> Self {
        Self::new_with_scores(config, participants, round, 0, 0, HashMap::new())
    }

    pub fn new_with_scores(
        config: RoomConfig,
        participants: &[ParticipantSpec],
        round: u32,
        blue_score: u32,
        red_score: u32,
        player_scores: HashMap<String, u32>,
    ) -> Self {
        let arena = arena_for_mode(config.mode);
        let (tanks, bot_brains) = build_tanks_and_brains(&arena, participants);

        Self {
            config,
            arena,
            tick: 0,
            time: 0.0,
            round,
            phase: MatchPhase::Playing,
            winner: None,
            round_end_timer: 0.0,
            tanks,
            shells: Vec::new(),
            next_shell_id: 1,
            blue_score,
            red_score,
            player_scores,
            bot_brains,
        }
    }

    /// Starts the next round while preserving accumulated scores.
    pub fn reset_round(&mut self, participants: &[ParticipantSpec]) {
        self.round += 1;
        self.tick = 0;
        self.time = 0.0;
        self.phase = MatchPhase::Playing;
        self.winner = None;
        self.round_end_timer = 0.0;
        self.shells.clear();
        let (tanks, bot_brains) = build_tanks_and_brains(&self.arena, participants);
        self.tanks = tanks;
        self.bot_brains = bot_brains;
    }

    pub fn set_tank_is_bot(&mut self, tank_id: &str, is_bot: bool) {
        if let Some(tank) = self.tanks.iter_mut().find(|t| t.id == tank_id) {
            tank.is_bot = is_bot;
            if is_bot {
                let seed = hash_id(tank_id);
                self.bot_brains
                    .entry(tank_id.to_string())
                    .or_insert_with(|| BotBrain::new(seed));
            } else {
                tank.ai_state_label.clear();
            }
        }
    }

    pub fn update_difficulty(&mut self, difficulty: Difficulty) {
        self.config.difficulty = difficulty;
    }

    pub fn arena(&self) -> &ArenaConfig {
        &self.arena
    }

    pub fn config(&self) -> &RoomConfig {
        &self.config
    }

    pub fn phase(&self) -> MatchPhase {
        self.phase
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn time(&self) -> f32 {
        self.time
    }

    pub fn round(&self) -> u32 {
        self.round
    }

    pub fn tanks(&self) -> &[TankState] {
        &self.tanks
    }

    pub fn shells(&self) -> &[ShellState] {
        &self.shells
    }

    pub fn tank_by_id(&self, id: &str) -> Option<&TankState> {
        self.tanks.iter().find(|t| t.id == id)
    }

    pub fn tank_by_id_mut(&mut self, id: &str) -> Option<&mut TankState> {
        self.tanks.iter_mut().find(|t| t.id == id)
    }

    pub fn round_summary(&self) -> Option<RoundSummary> {
        self.winner.as_ref().map(|winner| RoundSummary {
            round: self.round,
            mode: self.config.mode,
            winner: winner.clone(),
            scoreboard: self.build_scoreboard(),
            duration_secs: self.time,
        })
    }

    pub fn build_scoreboard(&self) -> Scoreboard {
        let mut entries: Vec<LeaderboardEntry> = self
            .tanks
            .iter()
            .map(|t| {
                let score = match self.config.mode {
                    GameMode::FreeForAll => *self.player_scores.get(&t.id).unwrap_or(&0),
                    GameMode::OneVsOne | GameMode::TwoVsTwo => match t.team {
                        Team::Blue => self.blue_score,
                        Team::Red => self.red_score,
                        Team::Free(_) => 0,
                    },
                };
                LeaderboardEntry {
                    player_id: t.id.clone(),
                    name: t.name.clone(),
                    team: t.team,
                    is_bot: t.is_bot,
                    alive: t.alive,
                    hp: t.hp,
                    max_hp: t.max_hp,
                    kills: t.stats.kills,
                    damage_dealt: t.stats.damage_dealt,
                    damage_blocked: t.stats.damage_blocked,
                    ricochets_deflected: t.stats.ricochets_deflected,
                    score,
                }
            })
            .collect();

        if self.config.mode == GameMode::FreeForAll {
            entries.sort_by(|a, b| {
                b.kills
                    .cmp(&a.kills)
                    .then_with(|| b.alive.cmp(&a.alive))
                    .then_with(|| b.damage_dealt.cmp(&a.damage_dealt))
                    .then_with(|| b.hp.cmp(&a.hp))
                    .then_with(|| a.name.cmp(&b.name))
            });
        } else {
            entries.sort_by(|a, b| {
                team_sort_key(a.team)
                    .cmp(&team_sort_key(b.team))
                    .then_with(|| b.alive.cmp(&a.alive))
                    .then_with(|| b.kills.cmp(&a.kills))
                    .then_with(|| b.damage_dealt.cmp(&a.damage_dealt))
                    .then_with(|| a.name.cmp(&b.name))
            });
        }

        Scoreboard {
            blue_score: self.blue_score,
            red_score: self.red_score,
            entries,
        }
    }

    pub fn snapshot(&self) -> WorldSnapshot {
        WorldSnapshot {
            tick: self.tick,
            time: self.time,
            round: self.round,
            mode: self.config.mode,
            phase: self.phase,
            world_width: self.arena.world_width,
            world_height: self.arena.world_height,
            winner: self.winner.clone(),
            tanks: self.tanks.iter().map(TankState::to_snapshot).collect(),
            shells: self.shells.iter().map(ShellState::to_snapshot).collect(),
            scoreboard: self.build_scoreboard(),
        }
    }

    /// Pure deterministic fixed-timestep simulation step.
    /// For any bot tank without an explicit entry in `inputs`, internal tactical AI computes its input.
    pub fn step(&mut self, inputs: &HashMap<String, PlayerInput>, dt: f32) -> Vec<CombatEvent> {
        let mut events = Vec::new();
        self.tick += 1;
        self.time += dt;

        if self.phase == MatchPhase::Playing {
            // Pre-compute bot inputs against a consistent snapshot of all tanks
            let needs_bot_ai = self
                .tanks
                .iter()
                .any(|t| t.alive && t.is_bot && !inputs.contains_key(&t.id));

            let mut resolved_inputs: Vec<(PlayerInput, Option<String>)> =
                Vec::with_capacity(self.tanks.len());

            if needs_bot_ai {
                let tank_snaps: Vec<TankSnapshot> =
                    self.tanks.iter().map(TankState::to_snapshot).collect();
                for (idx, tank) in self.tanks.iter().enumerate() {
                    if let Some(inp) = inputs.get(&tank.id) {
                        resolved_inputs.push((*inp, None));
                    } else if tank.is_bot && tank.alive {
                        let seed = hash_id(&tank.id);
                        let brain = self
                            .bot_brains
                            .entry(tank.id.clone())
                            .or_insert_with(|| BotBrain::new(seed));
                        let (bot_inp, label) = compute_bot_input(
                            &tank_snaps,
                            &tank_snaps[idx],
                            brain,
                            self.config.mode,
                            self.config.difficulty,
                            self.config.friendly_fire,
                            &self.arena.obstacles,
                            self.arena.world_width,
                            self.arena.world_height,
                            self.tick,
                            self.time,
                            dt,
                        );
                        resolved_inputs.push((bot_inp, Some(label)));
                    } else {
                        resolved_inputs.push((PlayerInput::default(), None));
                    }
                }
            } else {
                for tank in &self.tanks {
                    let inp = inputs.get(&tank.id).copied().unwrap_or_default();
                    resolved_inputs.push((inp, None));
                }
            }

            let mut spawned_shells = Vec::new();
            for (idx, (inp, ai_label)) in resolved_inputs.into_iter().enumerate() {
                if let Some(label) = ai_label {
                    self.tanks[idx].ai_state_label = label;
                }
                if let Some(shell) = step_tank(
                    &mut self.tanks[idx],
                    inp,
                    &self.arena,
                    &mut self.next_shell_id,
                    dt,
                    &mut events,
                ) {
                    spawned_shells.push(shell);
                }
            }
            self.shells.extend(spawned_shells);

            resolve_tank_to_tank_collisions(&mut self.tanks, &self.arena);
        }

        // Always keep active shells flying cleanly even right after destruction
        for shell_idx in 0..self.shells.len() {
            step_shell(
                &mut self.shells[shell_idx],
                &mut self.tanks,
                &self.arena,
                self.config.friendly_fire,
                dt,
                &mut events,
            );
        }
        self.shells.retain(|s| s.alive);

        // Evaluate mode-specific win condition
        if self.phase == MatchPhase::Playing {
            self.check_win_condition(&mut events);
        } else if self.phase == MatchPhase::RoundOver {
            self.round_end_timer += dt;
        }

        events
    }

    fn check_win_condition(&mut self, events: &mut Vec<CombatEvent>) {
        if self.tanks.len() < 2 {
            return;
        }

        match self.config.mode {
            GameMode::OneVsOne | GameMode::TwoVsTwo => {
                let blue_alive = self
                    .tanks
                    .iter()
                    .filter(|t| t.alive && t.team == Team::Blue)
                    .count();
                let red_alive = self
                    .tanks
                    .iter()
                    .filter(|t| t.alive && t.team == Team::Red)
                    .count();

                if blue_alive == 0 || red_alive == 0 {
                    self.phase = MatchPhase::RoundOver;
                    self.round_end_timer = 0.0;
                    let winner = if blue_alive > 0 && red_alive == 0 {
                        self.blue_score += 1;
                        Winner::Team { team: Team::Blue }
                    } else if red_alive > 0 && blue_alive == 0 {
                        self.red_score += 1;
                        Winner::Team { team: Team::Red }
                    } else {
                        Winner::Draw
                    };
                    self.winner = Some(winner.clone());
                    let summary = RoundSummary {
                        round: self.round,
                        mode: self.config.mode,
                        winner,
                        scoreboard: self.build_scoreboard(),
                        duration_secs: self.time,
                    };
                    events.push(CombatEvent::RoundOver { summary });
                }
            }
            GameMode::FreeForAll => {
                let alive_indices: Vec<usize> = self
                    .tanks
                    .iter()
                    .enumerate()
                    .filter(|(_, t)| t.alive)
                    .map(|(i, _)| i)
                    .collect();

                if alive_indices.len() <= 1 {
                    self.phase = MatchPhase::RoundOver;
                    self.round_end_timer = 0.0;
                    let winner = if alive_indices.len() == 1 {
                        let w = &self.tanks[alive_indices[0]];
                        *self.player_scores.entry(w.id.clone()).or_insert(0) += 1;
                        Winner::Player {
                            player_id: w.id.clone(),
                            name: w.name.clone(),
                        }
                    } else {
                        Winner::Draw
                    };
                    self.winner = Some(winner.clone());
                    let summary = RoundSummary {
                        round: self.round,
                        mode: self.config.mode,
                        winner,
                        scoreboard: self.build_scoreboard(),
                        duration_secs: self.time,
                    };
                    events.push(CombatEvent::RoundOver { summary });
                }
            }
        }
    }
}

fn team_sort_key(team: Team) -> u8 {
    match team {
        Team::Blue => 0,
        Team::Red => 1,
        Team::Free(s) => 2 + s,
    }
}

fn hash_id(id: &str) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for b in id.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(1099511628211);
    }
    h
}

fn build_tanks_and_brains(
    arena: &ArenaConfig,
    participants: &[ParticipantSpec],
) -> (Vec<TankState>, HashMap<String, BotBrain>) {
    let mut used = vec![false; arena.spawns.len()];
    let mut tanks = Vec::with_capacity(participants.len());
    let mut brains = HashMap::new();

    for (idx, p) in participants.iter().enumerate() {
        let spawn = pick_spawn(arena, p.team, &mut used, idx);
        let tank = TankState::from_spawn(p, spawn);
        if p.is_bot {
            brains.insert(p.id.clone(), BotBrain::new(hash_id(&p.id) ^ (idx as u64)));
        }
        tanks.push(tank);
    }

    (tanks, brains)
}

fn pick_spawn(
    arena: &ArenaConfig,
    team: Team,
    used: &mut [bool],
    fallback_idx: usize,
) -> SpawnPoint {
    // Prefer an unused spawn matching the participant's team
    for (i, sp) in arena.spawns.iter().enumerate() {
        if !used[i] && sp.team == team {
            used[i] = true;
            return *sp;
        }
    }
    // Otherwise pick the first unused spawn
    for (i, sp) in arena.spawns.iter().enumerate() {
        if !used[i] {
            used[i] = true;
            return *sp;
        }
    }
    // Fallback if more participants than spawn slots
    arena.spawns[fallback_idx % arena.spawns.len()]
}

fn step_tank(
    tank: &mut TankState,
    input: PlayerInput,
    arena: &ArenaConfig,
    next_shell_id: &mut u64,
    dt: f32,
    events: &mut Vec<CombatEvent>,
) -> Option<ShellState> {
    if !tank.alive {
        return None;
    }

    // Cooldowns and visual decay timers
    if tank.reload_timer > 0.0 {
        tank.reload_timer = (tank.reload_timer - dt).max(0.0);
    }
    if tank.recoil > 0.0 {
        tank.recoil = (tank.recoil - dt * 5.2).max(0.0);
    }
    if tank.hit_flash > 0.0 {
        tank.hit_flash = (tank.hit_flash - dt * 4.5).max(0.0);
    }
    if tank.ricochet_flash > 0.0 {
        tank.ricochet_flash = (tank.ricochet_flash - dt * 3.5).max(0.0);
    }

    let throttle = clamp(input.throttle, -1.0, 1.0);
    let steer = clamp(input.steer, -1.0, 1.0);

    // Tracked tank neutral-steer: A=CCW, D=CW consistently for precise angling
    tank.hull_angle = normalize_angle(tank.hull_angle + steer * TANK_SPEC.hull_turn_speed * dt);

    if throttle > 0.05 {
        tank.speed += throttle * TANK_SPEC.accel * dt;
    } else if throttle < -0.05 {
        tank.speed += throttle * TANK_SPEC.accel * 0.85 * dt;
    } else {
        let decay = (-TANK_SPEC.drag * dt).exp();
        tank.speed *= decay;
        if tank.speed.abs() < 2.0 {
            tank.speed = 0.0;
        }
    }

    tank.speed = clamp(
        tank.speed,
        -TANK_SPEC.max_reverse_speed,
        TANK_SPEC.max_forward_speed,
    );

    let fx = tank.hull_angle.cos();
    let fy = tank.hull_angle.sin();
    tank.vx = fx * tank.speed;
    tank.vy = fy * tank.speed;

    let prev_x = tank.x;
    let prev_y = tank.y;
    tank.x += tank.vx * dt;
    tank.y += tank.vy * dt;

    clamp_and_resolve_obstacles(tank, arena, true);

    // Track tread accumulation
    let moved = (tank.x - prev_x).hypot(tank.y - prev_y);
    tank.tread_accum += moved;
    if tank.tread_accum >= 11.0 {
        tank.tread_accum = 0.0;
        events.push(CombatEvent::Tread {
            tank_id: tank.id.clone(),
            x: tank.x,
            y: tank.y,
            angle: tank.hull_angle,
        });
    }

    // Rotate turret smoothly toward aim point (ignore default 0,0 when unset & not moving aim)
    if input.aim_x.is_finite()
        && input.aim_y.is_finite()
        && (input.aim_x != 0.0 || input.aim_y != 0.0)
    {
        let desired_turret = (input.aim_y - tank.y).atan2(input.aim_x - tank.x);
        tank.turret_angle = move_angle_towards(
            tank.turret_angle,
            desired_turret,
            TANK_SPEC.turret_turn_speed * dt,
        );
    }

    // Fire cannon
    if input.fire && tank.reload_timer <= 0.0 {
        let dir_x = tank.turret_angle.cos();
        let dir_y = tank.turret_angle.sin();
        let muzzle_x = tank.x + dir_x * TANK_SPEC.barrel_length;
        let muzzle_y = tank.y + dir_y * TANK_SPEC.barrel_length;

        let mut spawn_x = muzzle_x;
        let mut spawn_y = muzzle_y;
        for o in &arena.obstacles {
            if let Some(clip) = segment_vs_aabb(
                tank.x,
                tank.y,
                muzzle_x,
                muzzle_y,
                o.x,
                o.y,
                o.x + o.w,
                o.y + o.h,
            ) {
                spawn_x = clip.hit_x + clip.nx * 2.0;
                spawn_y = clip.hit_y + clip.ny * 2.0;
                break;
            }
        }

        tank.reload_timer = TANK_SPEC.reload_time;
        tank.recoil = 1.0;
        tank.stats.shots_fired += 1;

        // Small physical hull kickback on fire
        tank.speed -= (dir_x * fx + dir_y * fy) * 18.0;

        let shell_id = *next_shell_id;
        *next_shell_id += 1;

        events.push(CombatEvent::Fired {
            tank_id: tank.id.clone(),
            x: spawn_x,
            y: spawn_y,
            angle: tank.turret_angle,
        });

        return Some(ShellState {
            id: shell_id,
            owner_id: tank.id.clone(),
            owner_team: tank.team,
            x: spawn_x,
            y: spawn_y,
            prev_x: spawn_x,
            prev_y: spawn_y,
            vx: dir_x * SHELL_SPEC.speed,
            vy: dir_y * SHELL_SPEC.speed,
            speed: SHELL_SPEC.speed,
            base_pen: SHELL_SPEC.base_pen,
            distance_traveled: 0.0,
            bounces: 0,
            age: 0.0,
            alive: true,
        });
    }

    None
}

fn clamp_and_resolve_obstacles(tank: &mut TankState, arena: &ArenaConfig, dampen_on_hit: bool) {
    let margin = TANK_SPEC.half_length.max(TANK_SPEC.half_width) + 6.0;
    tank.x = clamp(tank.x, margin, arena.world_width - margin);
    tank.y = clamp(tank.y, margin, arena.world_height - margin);

    for o in &arena.obstacles {
        if let Some(push) = resolve_obb_vs_aabb(
            tank.x,
            tank.y,
            tank.hull_angle,
            TANK_SPEC.half_length,
            TANK_SPEC.half_width,
            o,
        ) {
            tank.x += push.push_x;
            tank.y += push.push_y;
            if dampen_on_hit {
                tank.speed *= 0.85;
            }
        }
    }
}

fn resolve_tank_to_tank_collisions(tanks: &mut [TankState], arena: &ArenaConfig) {
    let n = tanks.len();
    if n < 2 {
        return;
    }

    for i in 0..n {
        for j in (i + 1)..n {
            if !tanks[i].alive || !tanks[j].alive {
                continue;
            }
            if let Some(push) = resolve_obb_vs_obb(
                tanks[i].x,
                tanks[i].y,
                tanks[i].hull_angle,
                tanks[j].x,
                tanks[j].y,
                tanks[j].hull_angle,
                TANK_SPEC.half_length,
                TANK_SPEC.half_width,
            ) {
                tanks[i].x += push.push_x * 0.5;
                tanks[i].y += push.push_y * 0.5;
                tanks[j].x -= push.push_x * 0.5;
                tanks[j].y -= push.push_y * 0.5;
                tanks[i].speed *= 0.7;
                tanks[j].speed *= 0.7;

                clamp_and_resolve_obstacles(&mut tanks[i], arena, false);
                clamp_and_resolve_obstacles(&mut tanks[j], arena, false);
            }
        }
    }
}

enum HitKind {
    Tank {
        tank_idx: usize,
        hit_x: f32,
        hit_y: f32,
        nx: f32,
        ny: f32,
        face: crate::protocol::ArmorFace,
    },
    Obstacle {
        hit_x: f32,
        hit_y: f32,
        nx: f32,
        ny: f32,
    },
    Border {
        hit_x: f32,
        hit_y: f32,
        nx: f32,
        ny: f32,
    },
}

fn step_shell(
    shell: &mut ShellState,
    tanks: &mut [TankState],
    arena: &ArenaConfig,
    friendly_fire: bool,
    dt: f32,
    events: &mut Vec<CombatEvent>,
) {
    if !shell.alive {
        return;
    }

    shell.age += dt;
    if shell.age >= SHELL_SPEC.max_lifetime {
        shell.alive = false;
        return;
    }

    let mut remaining_dt = dt;
    for _iter in 0..3 {
        if !shell.alive || remaining_dt <= 1e-6 {
            break;
        }

        let start_x = shell.x;
        let start_y = shell.y;
        let end_x = start_x + shell.vx * remaining_dt;
        let end_y = start_y + shell.vy * remaining_dt;
        let seg_len = (end_x - start_x).hypot(end_y - start_y);
        if seg_len < 1e-5 {
            break;
        }

        let dir_x = (end_x - start_x) / seg_len;
        let dir_y = (end_y - start_y) / seg_len;

        let mut best_t = 1.0001_f32;
        let mut best_hit: Option<HitKind> = None;

        // 1. Obstacles
        for o in &arena.obstacles {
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
                if h.t < best_t {
                    best_t = h.t;
                    best_hit = Some(HitKind::Obstacle {
                        hit_x: h.hit_x,
                        hit_y: h.hit_y,
                        nx: h.nx,
                        ny: h.ny,
                    });
                }
            }
        }

        // 2. Tanks
        for (idx, tank) in tanks.iter().enumerate() {
            if !tank.alive {
                continue;
            }
            // Ignore shooter on fresh unbounced shot (can still hit self after a wall ricochet!)
            if tank.id == shell.owner_id && shell.bounces == 0 && shell.age < 0.12 {
                continue;
            }
            // Skip teammates when friendly fire is disabled
            if !friendly_fire && tank.id != shell.owner_id && shell.owner_team.is_ally_of(tank.team)
            {
                continue;
            }

            if let Some(h) = segment_vs_obb(
                start_x,
                start_y,
                end_x,
                end_y,
                tank.x,
                tank.y,
                tank.hull_angle,
                TANK_SPEC.half_length,
                TANK_SPEC.half_width,
            ) {
                if h.t < best_t {
                    best_t = h.t;
                    best_hit = Some(HitKind::Tank {
                        tank_idx: idx,
                        hit_x: h.hit_x,
                        hit_y: h.hit_y,
                        nx: h.world_nx,
                        ny: h.world_ny,
                        face: h.face,
                    });
                }
            }
        }

        // 3. Outer arena borders
        if end_x < 0.0 || end_x > arena.world_width || end_y < 0.0 || end_y > arena.world_height {
            let mut candidates = [(0.0_f32, 0.0_f32, 0.0_f32); 4];
            let mut count = 0;
            if end_x < 0.0 && shell.vx < 0.0 {
                candidates[count] = ((0.0 - start_x) / (end_x - start_x), 1.0, 0.0);
                count += 1;
            }
            if end_x > arena.world_width && shell.vx > 0.0 {
                candidates[count] = (
                    (arena.world_width - start_x) / (end_x - start_x),
                    -1.0,
                    0.0,
                );
                count += 1;
            }
            if end_y < 0.0 && shell.vy < 0.0 {
                candidates[count] = ((0.0 - start_y) / (end_y - start_y), 0.0, 1.0);
                count += 1;
            }
            if end_y > arena.world_height && shell.vy > 0.0 {
                candidates[count] = (
                    (arena.world_height - start_y) / (end_y - start_y),
                    0.0,
                    -1.0,
                );
                count += 1;
            }
            for &(t, nx, ny) in &candidates[..count] {
                if t >= 0.0 && t < best_t {
                    best_t = t;
                    best_hit = Some(HitKind::Border {
                        hit_x: start_x + (end_x - start_x) * t,
                        hit_y: start_y + (end_y - start_y) * t,
                        nx,
                        ny,
                    });
                }
            }
        }

        let Some(hit) = best_hit else {
            shell.prev_x = start_x;
            shell.prev_y = start_y;
            shell.x = end_x;
            shell.y = end_y;
            shell.distance_traveled += seg_len;
            break;
        };

        let traveled = seg_len * best_t;
        shell.distance_traveled += traveled;
        shell.prev_x = start_x;
        shell.prev_y = start_y;

        match hit {
            HitKind::Tank {
                tank_idx,
                hit_x,
                hit_y,
                nx,
                ny,
                face,
            } => {
                shell.x = hit_x;
                shell.y = hit_y;

                let impact_angle_deg = compute_impact_angle_deg(dir_x, dir_y, nx, ny);
                let shell_pen = compute_shell_penetration(
                    shell.base_pen,
                    shell.distance_traveled,
                    shell.bounces,
                );
                let result = evaluate_armor_impact(face, impact_angle_deg, shell_pen);
                let target_id = tanks[tank_idx].id.clone();

                if result.outcome == ImpactOutcome::Penetration {
                    tanks[tank_idx].hp = (tanks[tank_idx].hp - result.damage).max(0);
                    tanks[tank_idx].hit_flash = 1.0;
                    let killed = tanks[tank_idx].hp <= 0;
                    let dead_x = tanks[tank_idx].x;
                    let dead_y = tanks[tank_idx].y;
                    if killed {
                        tanks[tank_idx].alive = false;
                    }

                    if shell.owner_id != target_id {
                        if let Some(shooter) = tanks.iter_mut().find(|t| t.id == shell.owner_id) {
                            shooter.stats.pens += 1;
                            shooter.stats.damage_dealt += result.damage;
                            if killed {
                                shooter.stats.kills += 1;
                            }
                        }
                    }

                    shell.alive = false;

                    events.push(CombatEvent::Penetration {
                        x: hit_x,
                        y: hit_y,
                        nx,
                        ny,
                        target_id: target_id.clone(),
                        shooter_id: shell.owner_id.clone(),
                        face,
                        damage: result.damage,
                        is_crit: result.is_crit,
                        impact_angle_deg: impact_angle_deg.round() as i32,
                        effective_armor: result.effective_armor.round() as i32,
                        shell_pen: shell_pen.round() as i32,
                    });

                    if killed {
                        let killer_id = if shell.owner_id != target_id {
                            Some(shell.owner_id.clone())
                        } else {
                            None
                        };
                        events.push(CombatEvent::Destroyed {
                            tank_id: target_id,
                            killer_id,
                            x: dead_x,
                            y: dead_y,
                        });
                    }
                    break;
                } else {
                    tanks[tank_idx].ricochet_flash = 1.0;
                    tanks[tank_idx].stats.ricochets_deflected += 1;
                    tanks[tank_idx].stats.damage_blocked += SHELL_SPEC.damage;

                    let refl = reflect_vector(dir_x, dir_y, nx, ny);
                    let can_continue =
                        result.bounces_off && shell.bounces < SHELL_SPEC.max_bounces;

                    if result.bounces_off {
                        events.push(CombatEvent::Ricochet {
                            x: hit_x,
                            y: hit_y,
                            nx,
                            ny,
                            refl_x: refl.x,
                            refl_y: refl.y,
                            target_id,
                            shooter_id: shell.owner_id.clone(),
                            face,
                            impact_angle_deg: impact_angle_deg.round() as i32,
                            effective_armor: result.effective_armor.round() as i32,
                            shell_pen: shell_pen.round() as i32,
                            is_auto: result.outcome == ImpactOutcome::AutoRicochet,
                        });
                    } else {
                        events.push(CombatEvent::NonPen {
                            x: hit_x,
                            y: hit_y,
                            nx,
                            ny,
                            target_id,
                            shooter_id: shell.owner_id.clone(),
                            face,
                            impact_angle_deg: impact_angle_deg.round() as i32,
                            effective_armor: result.effective_armor.round() as i32,
                            shell_pen: shell_pen.round() as i32,
                        });
                    }

                    if can_continue {
                        shell.bounces += 1;
                        shell.speed *= SHELL_SPEC.ricochet_speed_mult;
                        shell.vx = refl.x * shell.speed;
                        shell.vy = refl.y * shell.speed;
                        shell.x = hit_x + nx * 3.5;
                        shell.y = hit_y + ny * 3.5;
                        remaining_dt *= 1.0 - best_t;
                        continue;
                    } else {
                        shell.alive = false;
                        break;
                    }
                }
            }
            HitKind::Obstacle {
                hit_x,
                hit_y,
                nx,
                ny,
            } => {
                shell.x = hit_x;
                shell.y = hit_y;

                let impact_angle_deg = compute_impact_angle_deg(dir_x, dir_y, nx, ny);
                let refl = reflect_vector(dir_x, dir_y, nx, ny);
                let can_bounce_wall = impact_angle_deg >= SHELL_SPEC.wall_ricochet_deg
                    && shell.bounces < SHELL_SPEC.max_bounces;

                if can_bounce_wall {
                    shell.bounces += 1;
                    shell.speed *= SHELL_SPEC.ricochet_speed_mult;
                    shell.vx = refl.x * shell.speed;
                    shell.vy = refl.y * shell.speed;
                    shell.x = hit_x + nx * 3.5;
                    shell.y = hit_y + ny * 3.5;
                    remaining_dt *= 1.0 - best_t;

                    events.push(CombatEvent::WallRicochet {
                        x: hit_x,
                        y: hit_y,
                        nx,
                        ny,
                        refl_x: refl.x,
                        refl_y: refl.y,
                        impact_angle_deg: impact_angle_deg.round() as i32,
                    });
                    continue;
                } else {
                    shell.alive = false;
                    events.push(CombatEvent::WallHit {
                        x: hit_x,
                        y: hit_y,
                        nx,
                        ny,
                    });
                    break;
                }
            }
            HitKind::Border {
                hit_x,
                hit_y,
                nx,
                ny,
            } => {
                shell.x = hit_x;
                shell.y = hit_y;
                shell.alive = false;
                events.push(CombatEvent::WallHit {
                    x: hit_x,
                    y: hit_y,
                    nx,
                    ny,
                });
                break;
            }
        }
    }
}
