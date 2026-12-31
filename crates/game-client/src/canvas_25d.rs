use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::f32::consts::TAU;
use std::rc::Rc;
use std::sync::Arc;

#[path = "tank_models_tr_ru.rs"]
mod tank_models_tr_ru;
#[path = "tank_models_us_de.rs"]
mod tank_models_us_de;
#[path = "tank_models_uk.rs"]
mod tank_models_uk;
#[path = "tank_sprites.rs"]
mod tank_sprites;

use game_core::ballistics::{ImpactOutcome, ShotPreview};
use game_core::config::{ArenaConfig, ArenaTheme, Obstacle, ObstacleKind, TreeProp, TANK_SPEC};
use game_core::math::{clamp, lerp};
use game_core::protocol::{
    AtgmSnapshot, CombatEvent, DropItemKind, GameMode, GuidanceKind, MineSnapshot, Nation,
    ShellSnapshot, SpecialShellKind, SupplyDropSnapshot, TankModel, TankModelId, TankSnapshot,
    TankStats, TankVisualStyle, Team, WorldSnapshot,
};
use gpui::{
    canvas, div, fill, font, hsla, point, px, quad, size, transparent_black, App, BorderStyle,
    Bounds, Corners, Edges, FontWeight, Hsla, IntoElement, ParentElement, PathBuilder, Pixels,
    Point, SharedString, Styled, TextAlign, TextRun, Window,
};

#[derive(Clone, Debug)]
pub struct CameraState {
    pub cam_x: f32,
    pub cam_y: f32,
    pub zoom: f32,
    pub shake: f32,
    pub origin_x: f32,
    pub origin_y: f32,
    pub viewport_w: f32,
    pub viewport_h: f32,
}

impl Default for CameraState {
    fn default() -> Self {
        Self {
            cam_x: 900.0,
            cam_y: 550.0,
            zoom: 0.9,
            shake: 0.0,
            origin_x: 0.0,
            origin_y: 0.0,
            viewport_w: 1180.0,
            viewport_h: 680.0,
        }
    }
}

impl CameraState {
    pub fn screen_to_world(&self, screen_pos: Point<Pixels>) -> (f32, f32) {
        let sx: f32 = screen_pos.x.into();
        let sy: f32 = screen_pos.y.into();
        let local_x = sx - self.origin_x;
        let local_y = sy - self.origin_y;
        let wx = (local_x - self.viewport_w * 0.5) / self.zoom + self.cam_x;
        let wy = (local_y - self.viewport_h * 0.5) / self.zoom + self.cam_y;
        (wx, wy)
    }

    pub fn update_bounds(&mut self, bounds: Bounds<Pixels>) {
        self.origin_x = bounds.origin.x.into();
        self.origin_y = bounds.origin.y.into();
        let w: f32 = bounds.size.width.into();
        let h: f32 = bounds.size.height.into();
        if w > 1.0 && h > 1.0 {
            self.viewport_w = w;
            self.viewport_h = h;
        }
    }

    pub fn update_tracking(
        &mut self,
        dt: f32,
        snapshot: &WorldSnapshot,
        focus_tank_id: Option<&str>,
        mouse_world: Option<(f32, f32)>,
        enable_mouse_look: bool,
    ) {
        let fit_zoom = (self.viewport_w / 1460.0).min(self.viewport_h / 860.0);
        self.zoom = clamp(fit_zoom, 0.56, 1.15);

        let focus_tank = focus_tank_id
            .and_then(|id| snapshot.tanks.iter().find(|t| t.id == id))
            .or_else(|| snapshot.tanks.iter().find(|t| t.alive))
            .or_else(|| snapshot.tanks.first());

        if let Some(tank) = focus_tank {
            let (look_x, look_y) = if enable_mouse_look {
                if let Some((mx, my)) = mouse_world {
                    (
                        clamp((mx - tank.x) * 0.16, -150.0, 150.0),
                        clamp((my - tank.y) * 0.16, -100.0, 100.0),
                    )
                } else {
                    (0.0, 0.0)
                }
            } else {
                (0.0, 0.0)
            };

            let target_x = tank.x + look_x;
            let target_y = tank.y + look_y;

            let half_view_w = (self.viewport_w * 0.5) / self.zoom;
            let half_view_h = (self.viewport_h * 0.5) / self.zoom;
            let pad = 80.0;

            let clamped_x = if snapshot.world_width + pad * 2.0 > half_view_w * 2.0 {
                clamp(
                    target_x,
                    half_view_w - pad,
                    snapshot.world_width - half_view_w + pad,
                )
            } else {
                snapshot.world_width * 0.5
            };

            let clamped_y = if snapshot.world_height + pad * 2.0 > half_view_h * 2.0 {
                clamp(
                    target_y,
                    half_view_h - pad,
                    snapshot.world_height - half_view_h + pad,
                )
            } else {
                snapshot.world_height * 0.5
            };

            let smooth = 1.0 - (-8.5 * dt).exp();
            self.cam_x = lerp(self.cam_x, clamped_x, smooth);
            self.cam_y = lerp(self.cam_y, clamped_y, smooth);
        } else {
            self.cam_x = snapshot.world_width * 0.5;
            self.cam_y = snapshot.world_height * 0.5;
        }

        if self.shake > 0.0 {
            self.shake = (self.shake - dt * 38.0).max(0.0);
        }
    }
}

const MAX_TREADS: usize = 130;
const MAX_PARTICLES: usize = 96;
const MAX_SCORCHES: usize = 48;

#[derive(Clone, Copy)]
struct TreadMark {
    x: f32,
    y: f32,
    angle: f32,
}

#[derive(Clone, Copy)]
struct ScorchMark {
    x: f32,
    y: f32,
    r: f32,
    alpha: f32,
}

#[derive(Clone, Copy)]
enum ParticleKind {
    Spark,
    Smoke,
}

#[derive(Clone, Copy)]
struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    drag: f32,
    r: f32,
    color: Hsla,
    life: f32,
    max_life: f32,
    kind: ParticleKind,
}

#[derive(Clone, Copy)]
struct RingFlash {
    x: f32,
    y: f32,
    r: f32,
    max_r: f32,
    color: Hsla,
    life: f32,
    max_life: f32,
}

#[derive(Clone)]
struct FloatingText {
    x: f32,
    y: f32,
    vy: f32,
    text: SharedString,
    color: Hsla,
    size: f32,
    life: f32,
    max_life: f32,
}

pub struct VfxState {
    treads: VecDeque<TreadMark>,
    last_tread_pos: HashMap<String, (f32, f32)>,
    scorches: Vec<ScorchMark>,
    particles: Vec<Particle>,
    flashes: Vec<RingFlash>,
    floating_texts: Vec<FloatingText>,
    rng: u32,
}

impl Default for VfxState {
    fn default() -> Self {
        Self {
            treads: VecDeque::with_capacity(MAX_TREADS),
            last_tread_pos: HashMap::new(),
            scorches: Vec::with_capacity(MAX_SCORCHES),
            particles: Vec::with_capacity(MAX_PARTICLES),
            flashes: Vec::with_capacity(16),
            floating_texts: Vec::with_capacity(16),
            rng: 0x1A2B_3C4D,
        }
    }
}

impl VfxState {
    pub fn reset(&mut self) {
        self.treads.clear();
        self.last_tread_pos.clear();
        self.scorches.clear();
        self.particles.clear();
        self.flashes.clear();
        self.floating_texts.clear();
    }

    fn next_f32(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x as f32) / (u32::MAX as f32)
    }

    fn push_particle(&mut self, p: Particle) {
        if self.particles.len() >= MAX_PARTICLES {
            self.particles.swap_remove(0);
        }
        self.particles.push(p);
    }

    pub fn synthesize_treads_from_snapshot(&mut self, snapshot: &WorldSnapshot) {
        for tank in &snapshot.tanks {
            if !tank.alive {
                continue;
            }
            let entry = self
                .last_tread_pos
                .entry(tank.id.clone())
                .or_insert((tank.x, tank.y));
            let dx = tank.x - entry.0;
            let dy = tank.y - entry.1;
            if dx * dx + dy * dy >= 20.0 * 20.0 {
                *entry = (tank.x, tank.y);
                self.push_tread(tank.x, tank.y, tank.hull_angle);
            }
        }
    }

    fn push_tread(&mut self, x: f32, y: f32, angle: f32) {
        if self.treads.len() >= MAX_TREADS {
            self.treads.pop_front();
        }
        self.treads.push_back(TreadMark { x, y, angle });
    }

    pub fn ingest_events(
        &mut self,
        events: &[CombatEvent],
        local_player_id: Option<&str>,
        camera: &mut CameraState,
    ) {
        for ev in events {
            match ev {
                CombatEvent::Tread { x, y, angle, .. } => {
                    self.push_tread(*x, *y, *angle);
                }
                CombatEvent::Fired {
                    tank_id,
                    x,
                    y,
                    angle,
                } => {
                    self.spawn_muzzle_blast(*x, *y, *angle);
                    if local_player_id == Some(tank_id.as_str()) {
                        camera.shake = camera.shake.max(7.5);
                    }
                }
                CombatEvent::Ricochet {
                    x,
                    y,
                    nx,
                    ny,
                    refl_x,
                    refl_y,
                    impact_angle_deg,
                    effective_armor,
                    is_auto,
                    ..
                } => {
                    self.spawn_ricochet_sparks(*x, *y, *refl_x, *refl_y, *nx, *ny, true);
                    camera.shake = camera.shake.max(5.5);
                    let label = if *is_auto {
                        format!("SEKTİ! ({impact_angle_deg}°)")
                    } else {
                        format!("ZIRH SEKTİRDİ! ({effective_armor}mm)")
                    };
                    self.add_float_text(*x, *y - 18.0, label, hex_hsla(0x22d3ee, 1.0), 15.0);
                }
                CombatEvent::NonPen {
                    x,
                    y,
                    nx,
                    ny,
                    effective_armor,
                    ..
                } => {
                    self.spawn_ricochet_sparks(*x, *y, *nx, *ny, *nx, *ny, false);
                    camera.shake = camera.shake.max(4.5);
                    self.add_float_text(
                        *x,
                        *y - 18.0,
                        format!("DELİNMEDİ! ({effective_armor}mm)"),
                        hex_hsla(0xfbbf24, 1.0),
                        14.0,
                    );
                }
                CombatEvent::Penetration {
                    x,
                    y,
                    nx,
                    ny,
                    target_id,
                    face,
                    damage,
                    is_crit,
                    ..
                } => {
                    self.spawn_penetration_hit(*x, *y, *nx, *ny, *is_crit);
                    if self.scorches.len() >= MAX_SCORCHES {
                        self.scorches.remove(0);
                    }
                    self.scorches.push(ScorchMark {
                        x: *x,
                        y: *y,
                        r: 14.0,
                        alpha: 0.45,
                    });
                    let is_local = local_player_id == Some(target_id.as_str());
                    camera.shake = camera.shake.max(if is_local { 13.0 } else { 8.0 });
                    let text = if *is_crit {
                        format!("-{damage} ARKA KRİTİK!")
                    } else {
                        format!("-{damage} ({})", face.label_tr())
                    };
                    let color = if *is_crit {
                        hex_hsla(0xfacc15, 1.0)
                    } else {
                        hex_hsla(0xf87171, 1.0)
                    };
                    self.add_float_text(
                        *x,
                        *y - 22.0,
                        text,
                        color,
                        if *is_crit { 17.0 } else { 15.0 },
                    );
                }
                CombatEvent::WallRicochet {
                    x,
                    y,
                    nx,
                    ny,
                    refl_x,
                    refl_y,
                    ..
                } => {
                    self.spawn_ricochet_sparks(*x, *y, *refl_x, *refl_y, *nx, *ny, true);
                    self.add_float_text(
                        *x,
                        *y - 14.0,
                        "DUVARDAN SEKTİ!".to_string(),
                        hex_hsla(0x67e8f9, 1.0),
                        12.5,
                    );
                }
                CombatEvent::WallHit { x, y, nx, ny } => {
                    self.spawn_wall_dust(*x, *y, *nx, *ny);
                }
                CombatEvent::Destroyed { x, y, .. } => {
                    self.spawn_explosion(*x, *y);
                    if self.scorches.len() >= MAX_SCORCHES {
                        self.scorches.remove(0);
                    }
                    self.scorches.push(ScorchMark {
                        x: *x,
                        y: *y,
                        r: 44.0,
                        alpha: 0.62,
                    });
                    camera.shake = camera.shake.max(22.0);
                    self.add_float_text(
                        *x,
                        *y - 34.0,
                        "TANK İMHA EDİLDİ!".to_string(),
                        hex_hsla(0xfb923c, 1.0),
                        19.0,
                    );
                }
                CombatEvent::DropSpawned { x, y, item } => {
                    self.add_float_text(
                        *x,
                        *y - 26.0,
                        format!("DROP: {}", item.label_tr()),
                        hex_hsla(0xfbbf24, 1.0),
                        14.0,
                    );
                }
                CombatEvent::DropPickedUp { x, y, item, .. } => {
                    let col = match item {
                        DropItemKind::HighPenShell => hex_hsla(0xfbbf24, 1.0),
                        DropItemKind::RicochetShell => hex_hsla(0x22d3ee, 1.0),
                        DropItemKind::TripleShot => hex_hsla(0xf43f5e, 1.0),
                        DropItemKind::StealthMine => hex_hsla(0xf87171, 1.0),
                        DropItemKind::Repair => hex_hsla(0x4ade80, 1.0),
                        DropItemKind::Nitro => hex_hsla(0x38bdf8, 1.0),
                    };
                    self.add_float_text(*x, *y - 24.0, item.label_tr().to_string(), col, 15.0);
                    self.flashes.push(RingFlash {
                        x: *x,
                        y: *y,
                        r: 10.0,
                        max_r: 42.0,
                        color: col,
                        life: 0.28,
                        max_life: 0.28,
                    });
                }
                CombatEvent::MinePlanted { tank_id, x, y } => {
                    if local_player_id == Some(tank_id.as_str()) {
                        self.add_float_text(
                            *x,
                            *y - 18.0,
                            "MAYIN YERLEŞTİRİLDİ".to_string(),
                            hex_hsla(0xf87171, 0.95),
                            12.5,
                        );
                    }
                }
                CombatEvent::MineDetonated { x, y, damage, .. } => {
                    self.spawn_explosion(*x, *y);
                    camera.shake = camera.shake.max(18.0);
                    self.add_float_text(
                        *x,
                        *y - 28.0,
                        format!("MAYIN! -{}", damage),
                        hex_hsla(0xf97316, 1.0),
                        17.0,
                    );
                }
                CombatEvent::NitroActivated { x, y, .. } => {
                    self.flashes.push(RingFlash {
                        x: *x,
                        y: *y,
                        r: 10.0,
                        max_r: 38.0,
                        color: hex_hsla(0x38bdf8, 1.0),
                        life: 0.25,
                        max_life: 0.25,
                    });
                    self.add_float_text(
                        *x,
                        *y - 22.0,
                        "NİTRO!".to_string(),
                        hex_hsla(0x67e8f9, 1.0),
                        14.0,
                    );
                }
                CombatEvent::AtgmFired {
                    tank_id,
                    x,
                    y,
                    angle,
                    guidance,
                } => {
                    self.spawn_muzzle_blast(*x, *y, *angle);
                    if local_player_id == Some(tank_id.as_str()) {
                        camera.shake = camera.shake.max(4.5);
                    }
                    let lbl = match guidance {
                        GuidanceKind::WireGuided => "TOW FIRLATILDI!",
                        GuidanceKind::LaserGuided => "ATGM FIRLATILDI!",
                    };
                    self.add_float_text(
                        *x,
                        *y - 24.0,
                        lbl.to_string(),
                        hex_hsla(0xf59e0b, 1.0),
                        13.5,
                    );
                }
                CombatEvent::AtgmGuidanceLost { x, y, guidance, .. } => {
                    let (lbl, col) = match guidance {
                        GuidanceKind::WireGuided => ("TEL KOPTU!", hex_hsla(0xf87171, 1.0)),
                        GuidanceKind::LaserGuided => ("GÖRÜŞ KAYBOLDU!", hex_hsla(0xfbbf24, 1.0)),
                    };
                    self.add_float_text(*x, *y - 22.0, lbl.to_string(), col, 14.5);
                }
                CombatEvent::RoundOver { .. } => {}
            }
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.particles.retain_mut(|p| {
            p.life -= dt;
            if p.life <= 0.0 {
                return false;
            }
            let damp = (-p.drag * dt).exp();
            p.vx *= damp;
            p.vy *= damp;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            if matches!(p.kind, ParticleKind::Smoke) {
                p.r += dt * 10.0;
            }
            true
        });

        self.flashes.retain_mut(|f| {
            f.life -= dt;
            f.life > 0.0
        });

        self.floating_texts.retain_mut(|ft| {
            ft.life -= dt;
            ft.y += ft.vy * dt;
            ft.vy *= (-2.2 * dt).exp();
            ft.life > 0.0
        });
    }

    fn add_float_text(&mut self, x: f32, y: f32, text: String, color: Hsla, size: f32) {
        self.floating_texts.push(FloatingText {
            x,
            y,
            vy: -38.0,
            text: text.into(),
            color,
            size,
            life: 1.4,
            max_life: 1.4,
        });
    }

    fn spawn_muzzle_blast(&mut self, x: f32, y: f32, angle: f32) {
        self.flashes.push(RingFlash {
            x,
            y,
            r: 9.0,
            max_r: 34.0,
            color: hex_hsla(0xfde047, 1.0),
            life: 0.14,
            max_life: 0.14,
        });

        for i in 0..10 {
            let spread = (self.next_f32() - 0.5) * 0.65;
            let spd = 70.0 + self.next_f32() * 210.0;
            let a = angle + spread;
            let is_spark = i < 5;
            let life = if is_spark {
                0.22 + self.next_f32() * 0.12
            } else {
                0.42 + self.next_f32() * 0.25
            };
            let r = if is_spark {
                2.5
            } else {
                6.0 + self.next_f32() * 6.0
            };
            self.push_particle(Particle {
                x,
                y,
                vx: a.cos() * spd,
                vy: a.sin() * spd,
                drag: if is_spark { 3.5 } else { 4.2 },
                r,
                color: if is_spark {
                    hex_hsla(0xfde047, 1.0)
                } else {
                    hex_hsla(0xcbd5e1, 0.52)
                },
                life,
                max_life: 0.55,
                kind: if is_spark {
                    ParticleKind::Spark
                } else {
                    ParticleKind::Smoke
                },
            });
        }
        // Discarding APFSDS sabot petals peeling away outward from the muzzle!
        for &petal_off in &[-0.24_f32, 0.24_f32, 0.06_f32] {
            let a = angle + petal_off;
            let spd = 290.0 + self.next_f32() * 90.0;
            self.push_particle(Particle {
                x: x + angle.cos() * 8.0,
                y: y + angle.sin() * 8.0,
                vx: a.cos() * spd,
                vy: a.sin() * spd,
                drag: 3.8,
                r: 2.2,
                color: hex_hsla(0xe2e8f0, 0.92),
                life: 0.28,
                max_life: 0.30,
                kind: ParticleKind::Spark,
            });
        }
    }

    fn spawn_ricochet_sparks(
        &mut self,
        x: f32,
        y: f32,
        dir_x: f32,
        dir_y: f32,
        nx: f32,
        ny: f32,
        bright: bool,
    ) {
        let base_angle = dir_y.atan2(dir_x);
        self.flashes.push(RingFlash {
            x,
            y,
            r: 6.0,
            max_r: if bright { 44.0 } else { 28.0 },
            color: if bright {
                hex_hsla(0x22d3ee, 1.0)
            } else {
                hex_hsla(0xfbbf24, 1.0)
            },
            life: 0.22,
            max_life: 0.22,
        });

        let count = if bright { 16 } else { 10 };
        for i in 0..count {
            let a = base_angle + (self.next_f32() - 0.5) * if bright { 0.9 } else { 1.5 };
            let spd = (if bright { 220.0 } else { 120.0 }) + self.next_f32() * 320.0;
            let color = if i % 3 == 0 {
                hex_hsla(0xffffff, 1.0)
            } else if bright {
                hex_hsla(0x67e8f9, 1.0)
            } else {
                hex_hsla(0xfcd34d, 1.0)
            };
            let r = 2.0 + self.next_f32() * 1.8;
            let life = 0.24 + self.next_f32() * 0.25;
            self.push_particle(Particle {
                x: x + nx * 2.0,
                y: y + ny * 2.0,
                vx: a.cos() * spd,
                vy: a.sin() * spd,
                drag: 2.8,
                r,
                color,
                life,
                max_life: 0.5,
                kind: ParticleKind::Spark,
            });
        }
    }

    fn spawn_penetration_hit(&mut self, x: f32, y: f32, nx: f32, ny: f32, is_crit: bool) {
        self.flashes.push(RingFlash {
            x,
            y,
            r: 8.0,
            max_r: if is_crit { 52.0 } else { 38.0 },
            color: if is_crit {
                hex_hsla(0xfacc15, 1.0)
            } else {
                hex_hsla(0xfb923c, 1.0)
            },
            life: 0.22,
            max_life: 0.22,
        });

        let base_angle = ny.atan2(nx);
        for i in 0..16 {
            let a = base_angle + (self.next_f32() - 0.5) * 2.2;
            let spd = 80.0 + self.next_f32() * 260.0;
            let is_smoke = i >= 10;
            let r = if is_smoke {
                8.0 + self.next_f32() * 7.0
            } else {
                2.6 + self.next_f32() * 2.0
            };
            let life = if is_smoke {
                0.5 + self.next_f32() * 0.35
            } else {
                0.24 + self.next_f32() * 0.2
            };
            self.push_particle(Particle {
                x,
                y,
                vx: a.cos() * spd,
                vy: a.sin() * spd,
                drag: if is_smoke { 3.0 } else { 2.5 },
                r,
                color: if is_smoke {
                    hex_hsla(0x334155, 0.7)
                } else if i % 2 == 0 {
                    hex_hsla(0xfb923c, 1.0)
                } else {
                    hex_hsla(0xfef08a, 1.0)
                },
                life,
                max_life: 0.75,
                kind: if is_smoke {
                    ParticleKind::Smoke
                } else {
                    ParticleKind::Spark
                },
            });
        }
    }

    fn spawn_wall_dust(&mut self, x: f32, y: f32, nx: f32, ny: f32) {
        let base_angle = ny.atan2(nx);
        for i in 0..9 {
            let a = base_angle + (self.next_f32() - 0.5) * 1.6;
            let spd = 50.0 + self.next_f32() * 150.0;
            let is_spark = i < 4;
            let r = 4.0 + self.next_f32() * 5.0;
            let life = 0.3 + self.next_f32() * 0.25;
            self.push_particle(Particle {
                x,
                y,
                vx: a.cos() * spd,
                vy: a.sin() * spd,
                drag: 4.5,
                r,
                color: if is_spark {
                    hex_hsla(0xfde68a, 1.0)
                } else {
                    hex_hsla(0x94a3b8, 0.55)
                },
                life,
                max_life: 0.55,
                kind: if is_spark {
                    ParticleKind::Spark
                } else {
                    ParticleKind::Smoke
                },
            });
        }
    }

    fn spawn_explosion(&mut self, x: f32, y: f32) {
        self.flashes.push(RingFlash {
            x,
            y,
            r: 16.0,
            max_r: 112.0,
            color: hex_hsla(0xfb923c, 1.0),
            life: 0.38,
            max_life: 0.38,
        });

        for i in 0..32 {
            let a = self.next_f32() * TAU;
            let spd = 60.0 + self.next_f32() * 320.0;
            let is_smoke = i >= 18;
            let r = if is_smoke {
                12.0 + self.next_f32() * 14.0
            } else {
                3.0 + self.next_f32() * 3.5
            };
            let life = if is_smoke {
                0.75 + self.next_f32() * 0.65
            } else {
                0.35 + self.next_f32() * 0.35
            };
            self.push_particle(Particle {
                x,
                y,
                vx: a.cos() * spd,
                vy: a.sin() * spd,
                drag: if is_smoke { 2.2 } else { 2.6 },
                r,
                color: if is_smoke {
                    hex_hsla(0x1e293b, 0.78)
                } else if i % 3 == 0 {
                    hex_hsla(0xfef08a, 1.0)
                } else {
                    hex_hsla(0xf97316, 1.0)
                },
                life,
                max_life: 1.4,
                kind: if is_smoke {
                    ParticleKind::Smoke
                } else {
                    ParticleKind::Spark
                },
            });
        }
    }
}

pub struct ArenaRenderData {
    pub arena: Arc<ArenaConfig>,
    pub snapshot: Arc<WorldSnapshot>,
    pub local_player_id: Option<String>,
    pub mouse_world: Option<(f32, f32)>,
    pub aim_preview: Option<ShotPreview>,
    pub show_overlay: bool,
    pub vfx: Rc<RefCell<VfxState>>,
    pub shake_offset: (f32, f32),
}

/// Renders the full 2.5D tactical tank battlefield inside a GPUI `canvas`,
/// using batched `PathBuilder` tessellation, viewport culling, and zero-tessellation
/// GPU rounded-quad primitives for silky 60-144 FPS performance.
pub fn render_arena_canvas(
    camera_ref: Rc<RefCell<CameraState>>,
    data: ArenaRenderData,
) -> impl IntoElement {
    let camera_pre = Rc::clone(&camera_ref);
    let camera_paint = Rc::clone(&camera_ref);

    canvas(
        move |bounds, _window, _cx| {
            camera_pre.borrow_mut().update_bounds(bounds);
            bounds
        },
        move |bounds, _, window, cx| {
            let cam = camera_paint.borrow().clone();
            let half_w = (cam.viewport_w * 0.5) / cam.zoom + 120.0;
            let half_h = (cam.viewport_h * 0.5) / cam.zoom + 120.0;
            let painter = Canvas25D {
                bounds,
                cam_x: cam.cam_x,
                cam_y: cam.cam_y,
                zoom: cam.zoom,
                shake_x: data.shake_offset.0,
                shake_y: data.shake_offset.1,
                view_min_x: cam.cam_x - half_w,
                view_max_x: cam.cam_x + half_w,
                view_min_y: cam.cam_y - half_h,
                view_max_y: cam.cam_y + half_h,
            };

            let vfx = data.vfx.borrow();

            // Background void
            window.paint_quad(fill(bounds, hex_hsla(0x0b0f14, 1.0)));

            // 1. Arena ground plane, batched grid, spawn bays, perimeter
            painter.draw_arena_ground(window, &data.arena);

            // 2. Ground decals (single batched tread PathBuilder + GPU-quad scorches)
            painter.draw_decals(window, &vfx);

            // 2.5 Stealth Mines (visible only to owner & allies) & Supply Drop Crates
            let local_team = data
                .local_player_id
                .as_deref()
                .and_then(|id| data.snapshot.tanks.iter().find(|t| t.id == id))
                .map(|t| t.team);
            for mine in &data.snapshot.mines {
                if painter.is_visible_point(mine.x, mine.y, 40.0) {
                    let is_owner = data.local_player_id.as_deref() == Some(mine.owner_id.as_str());
                    let is_ally = local_team
                        .map(|t| t.is_ally_of(mine.owner_team))
                        .unwrap_or(false);
                    if is_owner || is_ally {
                        painter.draw_stealth_mine(window, mine, data.snapshot.time);
                    }
                }
            }
            for drop in &data.snapshot.drops {
                if painter.is_visible_point(drop.x, drop.y, 60.0) {
                    painter.draw_supply_drop(window, cx, drop, data.snapshot.time);
                }
            }

            // 3. Tactical aim sightline & predicted bounce arrow
            if data.show_overlay {
                if let Some(preview) = &data.aim_preview {
                    painter.draw_aim_overlay(window, preview);
                }
            }

            // 4. Cast shadows of visible obstacles (single batched fill PathBuilder!)
            painter.draw_obstacle_shadows_batched(window, &data.arena.obstacles);

            // 5. 2.5D Layered Tanks
            for tank in &data.snapshot.tanks {
                if painter.is_visible_point(tank.x, tank.y, 90.0) {
                    let is_local = data.local_player_id.as_deref() == Some(tank.id.as_str());
                    painter.draw_tank_25d(
                        window,
                        cx,
                        tank,
                        data.snapshot.mode,
                        is_local,
                        data.show_overlay,
                    );
                }
            }

            // 6. 2.5D Extruded Obstacles (depth-sorted by squared distance without sqrt; skip water)
            let mut order: Vec<(usize, f32)> = data
                .arena
                .obstacles
                .iter()
                .enumerate()
                .filter_map(|(i, o)| {
                    if o.kind == ObstacleKind::Water
                        || !painter.is_visible_rect(o.x, o.y, o.w, o.h, 80.0)
                    {
                        return None;
                    }
                    let dx = o.x + o.w * 0.5 - cam.cam_x;
                    let dy = o.y + o.h * 0.5 - cam.cam_y;
                    Some((i, dx * dx + dy * dy))
                })
                .collect();
            order.sort_unstable_by(|a, b| {
                b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal)
            });
            for (idx, _) in order {
                painter.draw_obstacle_25d(window, &data.arena.obstacles[idx], data.arena.theme);
            }

            // 6b. 2.5D Trees (lush canopies or desert palms drawn above ground/tanks)
            if !data.arena.trees.is_empty() {
                painter.draw_trees_25d(window, &data.arena.trees, data.arena.theme);
            }

            // 7. Glowing AP Shells & Tracers + Guided ATGM/TOW Missiles
            for shell in &data.snapshot.shells {
                if painter.is_visible_point(shell.x, shell.y, 80.0) {
                    painter.draw_shell(window, shell);
                }
            }
            for atgm in &data.snapshot.atgms {
                painter.draw_atgm(window, atgm, &data.snapshot.tanks, data.snapshot.time);
            }

            // 8. Expanding shock/ricochet rings (GPU quads) & batched spark/smoke particles
            painter.draw_flashes_and_particles(window, &vfx);

            // 9. World-space Floating Turkish Combat Callouts
            painter.draw_floating_texts(window, cx, &vfx);

            // 9b. Directional Arrows pointing to every active Supply Drop crate!
            if !data.snapshot.drops.is_empty() {
                painter.draw_drop_direction_arrows(
                    window,
                    cx,
                    &data.snapshot.drops,
                    data.snapshot.time,
                );
            }

            // 10. Dynamic Aim Reticle at mouse cursor
            if let Some((mx, my)) = data.mouse_world {
                painter.draw_cursor_reticle(window, mx, my, data.aim_preview.as_ref());
            }
        },
    )
    .size_full()
}

/// Renders a live procedural 2.5D tactical tank model preview inside a GPUI `canvas`
/// for Main Menu & Waiting Room vehicle cards (no sprites, no HP bar, no frontal arc).
pub fn render_tank_preview_canvas(
    model: TankModel,
    height_px: f32,
    unlocked: bool,
) -> impl IntoElement {
    div()
        .w_full()
        .h(px(height_px))
        .rounded(px(2.0))
        .overflow_hidden()
        .child(
            canvas(
                move |bounds, _window, _cx| bounds,
                move |bounds, _, window, _cx| {
                    let bw: f32 = bounds.size.width.into();
                    let bh: f32 = bounds.size.height.into();
                    if bw <= 1.0 || bh <= 1.0 {
                        return;
                    }
                    let ox: f32 = bounds.origin.x.into();
                    let oy: f32 = bounds.origin.y.into();

                    // 1. Subtle dark tactical blueprint backdrop + crisp hairline border
                    window.paint_quad(quad(
                        bounds,
                        Corners::all(px(2.0)),
                        hex_hsla(0x0a0e0d, 0.72),
                        Edges::all(px(1.0)),
                        hex_hsla(0xd6dcd6, 0.10),
                        BorderStyle::Solid,
                    ));

                    // 2. Faint blueprint grid + center crosshair
                    let cx_px = ox + bw * 0.5;
                    let cy_px = oy + bh * 0.5;
                    let mut grid_pb = PathBuilder::stroke(px(1.0));
                    let step = 20.0_f32;
                    let mut gx = step;
                    while gx < bw * 0.5 {
                        grid_pb.move_to(point(px(cx_px + gx), px(oy + 1.0)));
                        grid_pb.line_to(point(px(cx_px + gx), px(oy + bh - 1.0)));
                        grid_pb.move_to(point(px(cx_px - gx), px(oy + 1.0)));
                        grid_pb.line_to(point(px(cx_px - gx), px(oy + bh - 1.0)));
                        gx += step;
                    }
                    let mut gy = step;
                    while gy < bh * 0.5 {
                        grid_pb.move_to(point(px(ox + 1.0), px(cy_px + gy)));
                        grid_pb.line_to(point(px(ox + bw - 1.0), px(cy_px + gy)));
                        grid_pb.move_to(point(px(ox + 1.0), px(cy_px - gy)));
                        grid_pb.line_to(point(px(ox + bw - 1.0), px(cy_px - gy)));
                        gy += step;
                    }
                    if let Ok(path) = grid_pb.build() {
                        window.paint_path(path, hex_hsla(0x9aa39a, 0.065));
                    }

                    let mut cross_pb = PathBuilder::stroke(px(1.0));
                    cross_pb.move_to(point(px(ox + 2.0), px(cy_px)));
                    cross_pb.line_to(point(px(ox + bw - 2.0), px(cy_px)));
                    cross_pb.move_to(point(px(cx_px), px(oy + 2.0)));
                    cross_pb.line_to(point(px(cx_px), px(oy + bh - 2.0)));
                    if let Ok(path) = cross_pb.build() {
                        window.paint_path(path, hex_hsla(0xe5a93b, 0.11));
                    }

                    // 3. Lightweight Canvas25D centered at (0.0, 0.0) with auto-fit zoom
                    let zoom = ((bw / 128.0).min(bh / 78.0)).clamp(0.38, 1.15);
                    let painter = Canvas25D {
                        bounds,
                        cam_x: 0.0,
                        cam_y: 0.0,
                        zoom,
                        shake_x: 0.0,
                        shake_y: 0.0,
                        view_min_x: -200.0,
                        view_max_x: 200.0,
                        view_min_y: -200.0,
                        view_max_y: 200.0,
                    };

                    // 4. Synthetic TankSnapshot angled stylishly (ATGM pods glow amber!)
                    let spec = model.spec();
                    let tank = TankSnapshot {
                        id: String::new(),
                        name: String::new(),
                        team: Team::Blue,
                        tank_model: model,
                        is_bot: false,
                        x: -5.0,
                        y: 4.0,
                        vx: 0.0,
                        vy: 0.0,
                        speed: 0.0,
                        hull_angle: -0.32,
                        turret_angle: -0.14,
                        hp: spec.max_hp,
                        max_hp: spec.max_hp,
                        alive: true,
                        reload_timer: 0.0,
                        atgm_cooldown: 0.0,
                        recoil: 0.0,
                        hit_flash: 0.0,
                        ricochet_flash: 0.0,
                        ai_state_label: String::new(),
                        stats: TankStats::default(),
                        loaded_special_shell: SpecialShellKind::Normal,
                        active_item: None,
                        nitro_timer: 0.0,
                    };

                    painter.draw_tank_procedural_25d_body(
                        window,
                        &tank,
                        GameMode::OneVsOne,
                        false,
                        false,
                    );

                    // 5. Subtle silhouette dim overlay for locked vehicles
                    if !unlocked {
                        window.paint_quad(fill(bounds, hex_hsla(0x080c0b, 0.35)));
                    }
                },
            )
            .size_full(),
        )
}

struct Canvas25D {
    bounds: Bounds<Pixels>,
    cam_x: f32,
    cam_y: f32,
    zoom: f32,
    shake_x: f32,
    shake_y: f32,
    view_min_x: f32,
    view_max_x: f32,
    view_min_y: f32,
    view_max_y: f32,
}

impl Canvas25D {
    #[inline]
    fn is_visible_point(&self, x: f32, y: f32, pad: f32) -> bool {
        x + pad >= self.view_min_x
            && x - pad <= self.view_max_x
            && y + pad >= self.view_min_y
            && y - pad <= self.view_max_y
    }

    #[inline]
    fn is_visible_rect(&self, x: f32, y: f32, w: f32, h: f32, pad: f32) -> bool {
        x + w + pad >= self.view_min_x
            && x - pad <= self.view_max_x
            && y + h + pad >= self.view_min_y
            && y - pad <= self.view_max_y
    }

    #[inline]
    fn w2s(&self, wx: f32, wy: f32) -> Point<Pixels> {
        let ox: f32 = self.bounds.origin.x.into();
        let oy: f32 = self.bounds.origin.y.into();
        let bw: f32 = self.bounds.size.width.into();
        let bh: f32 = self.bounds.size.height.into();
        let sx = ox + bw * 0.5 + self.shake_x + (wx - self.cam_x) * self.zoom;
        let sy = oy + bh * 0.5 + self.shake_y + (wy - self.cam_y) * self.zoom;
        point(px(sx), px(sy))
    }

    #[inline]
    fn w2s_rot(
        &self,
        cx: f32,
        cy: f32,
        angle: f32,
        lx: f32,
        ly: f32,
        lift_y: f32,
    ) -> Point<Pixels> {
        let c = angle.cos();
        let s = angle.sin();
        let wx = cx + lx * c - ly * s;
        let wy = cy + lift_y + lx * s + ly * c;
        self.w2s(wx, wy)
    }

    #[inline]
    fn rect_bounds(&self, wx: f32, wy: f32, ww: f32, wh: f32) -> Bounds<Pixels> {
        let tl = self.w2s(wx, wy);
        Bounds::new(tl, size(px(ww * self.zoom), px(wh * self.zoom)))
    }

    #[inline]
    fn fill_circle_quad(&self, window: &mut Window, wx: f32, wy: f32, r: f32, color: Hsla) {
        let sr = r * self.zoom;
        if sr <= 0.3 {
            return;
        }
        let c = self.w2s(wx, wy);
        let cx: f32 = c.x.into();
        let cy: f32 = c.y.into();
        fill_screen_circle_quad(window, cx, cy, sr, color);
    }

    #[inline]
    fn stroke_circle_quad(
        &self,
        window: &mut Window,
        wx: f32,
        wy: f32,
        r: f32,
        width: f32,
        color: Hsla,
    ) {
        let sr = r * self.zoom;
        if sr <= 0.5 {
            return;
        }
        let c = self.w2s(wx, wy);
        let cx: f32 = c.x.into();
        let cy: f32 = c.y.into();
        stroke_screen_circle_quad(window, cx, cy, sr, (width * self.zoom).max(1.0), color);
    }

    fn fill_poly(&self, window: &mut Window, pts: &[Point<Pixels>], color: Hsla) {
        if pts.len() < 3 {
            return;
        }
        let mut b = PathBuilder::fill();
        b.move_to(pts[0]);
        for &p in &pts[1..] {
            b.line_to(p);
        }
        b.close();
        if let Ok(path) = b.build() {
            window.paint_path(path, color);
        }
    }

    fn stroke_poly(&self, window: &mut Window, pts: &[Point<Pixels>], width: f32, color: Hsla) {
        if pts.len() < 2 {
            return;
        }
        let mut b = PathBuilder::stroke(px((width * self.zoom).max(1.0)));
        b.move_to(pts[0]);
        for &p in &pts[1..] {
            b.line_to(p);
        }
        b.close();
        if let Ok(path) = b.build() {
            window.paint_path(path, color);
        }
    }

    fn stroke_line(
        &self,
        window: &mut Window,
        a: Point<Pixels>,
        b: Point<Pixels>,
        width: f32,
        color: Hsla,
    ) {
        let mut pb = PathBuilder::stroke(px((width * self.zoom).max(1.0)));
        pb.move_to(a);
        pb.line_to(b);
        if let Ok(path) = pb.build() {
            window.paint_path(path, color);
        }
    }

    fn stroke_dashed_line(
        &self,
        window: &mut Window,
        a: Point<Pixels>,
        b: Point<Pixels>,
        width: f32,
        dash: f32,
        gap: f32,
        color: Hsla,
    ) {
        let mut pb = PathBuilder::stroke(px((width * self.zoom).max(1.0)))
            .dash_array(&[px((dash * self.zoom).max(2.0)), px((gap * self.zoom).max(2.0))]);
        pb.move_to(a);
        pb.line_to(b);
        if let Ok(path) = pb.build() {
            window.paint_path(path, color);
        }
    }

    #[inline]
    fn push_rot_rect_to_builder(
        &self,
        b: &mut PathBuilder,
        cx: f32,
        cy: f32,
        c: f32,
        s: f32,
        x0: f32,
        y0: f32,
        w: f32,
        h: f32,
        lift_y: f32,
    ) {
        let p0 = self.w2s(cx + x0 * c - y0 * s, cy + lift_y + x0 * s + y0 * c);
        let p1 = self.w2s(cx + (x0 + w) * c - y0 * s, cy + lift_y + (x0 + w) * s + y0 * c);
        let p2 = self.w2s(
            cx + (x0 + w) * c - (y0 + h) * s,
            cy + lift_y + (x0 + w) * s + (y0 + h) * c,
        );
        let p3 = self.w2s(cx + x0 * c - (y0 + h) * s, cy + lift_y + x0 * s + (y0 + h) * c);
        b.move_to(p0);
        b.line_to(p1);
        b.line_to(p2);
        b.line_to(p3);
        b.close();
    }

    fn fill_rot_rect(
        &self,
        window: &mut Window,
        cx: f32,
        cy: f32,
        angle: f32,
        x0: f32,
        y0: f32,
        w: f32,
        h: f32,
        lift_y: f32,
        color: Hsla,
    ) {
        let c = angle.cos();
        let s = angle.sin();
        let mut b = PathBuilder::fill();
        self.push_rot_rect_to_builder(&mut b, cx, cy, c, s, x0, y0, w, h, lift_y);
        if let Ok(path) = b.build() {
            window.paint_path(path, color);
        }
    }

    fn stroke_rot_rect(
        &self,
        window: &mut Window,
        cx: f32,
        cy: f32,
        angle: f32,
        x0: f32,
        y0: f32,
        w: f32,
        h: f32,
        lift_y: f32,
        stroke_w: f32,
        color: Hsla,
    ) {
        let c = angle.cos();
        let s = angle.sin();
        let x1 = x0 + w;
        let y1 = y0 + h;
        let pts = [
            self.w2s(cx + x0 * c - y0 * s, cy + lift_y + x0 * s + y0 * c),
            self.w2s(cx + x1 * c - y0 * s, cy + lift_y + x1 * s + y0 * c),
            self.w2s(cx + x1 * c - y1 * s, cy + lift_y + x1 * s + y1 * c),
            self.w2s(cx + x0 * c - y1 * s, cy + lift_y + x0 * s + y1 * c),
        ];
        self.stroke_poly(window, &pts, stroke_w, color);
    }

    fn draw_arena_ground(&self, window: &mut Window, arena: &ArenaConfig) {
        let w = arena.world_width;
        let h = arena.world_height;

        match arena.theme {
            ArenaTheme::Industrial => {
                // Industrial concrete slab + subtle lighter central fighting zone (GPU quads)
                window.paint_quad(fill(self.rect_bounds(0.0, 0.0, w, h), hex_hsla(0x1f252d, 1.0)));
                window.paint_quad(fill(
                    self.rect_bounds(w * 0.14, h * 0.14, w * 0.72, h * 0.72),
                    hex_hsla(0x262d36, 0.75),
                ));
            }
            ArenaTheme::City => {
                // European urban cobblestone / sidewalk base
                window.paint_quad(fill(self.rect_bounds(0.0, 0.0, w, h), hex_hsla(0x32363d, 1.0)));
                // Central stone plaza square around the fountain
                window.paint_quad(quad(
                    self.rect_bounds(945.0, 520.0, 410.0, 400.0),
                    Corners::all(px((12.0 * self.zoom).max(3.0))),
                    hex_hsla(0x40444d, 0.95),
                    Edges::all(px((2.0 * self.zoom).max(1.0))),
                    hex_hsla(0x646a75, 0.55),
                    BorderStyle::Solid,
                ));
                // Asphalt road network
                for r in &arena.roads {
                    let min_x = r.x1.min(r.x2) - r.width * 0.5;
                    let min_y = r.y1.min(r.y2) - r.width * 0.5;
                    let rw = (r.x2 - r.x1).abs() + r.width;
                    let rh = (r.y2 - r.y1).abs() + r.width;
                    if !self.is_visible_rect(min_x, min_y, rw, rh, 20.0) {
                        continue;
                    }
                    // Curb border + dark asphalt surface
                    window.paint_quad(fill(
                        self.rect_bounds(min_x - 4.0, min_y - 4.0, rw + 8.0, rh + 8.0),
                        hex_hsla(0x4b515c, 0.85),
                    ));
                    window.paint_quad(fill(
                        self.rect_bounds(min_x, min_y, rw, rh),
                        hex_hsla(0x1f242c, 1.0),
                    ));
                }
                // Crisp dashed lane centerlines along all roads
                for r in &arena.roads {
                    self.stroke_dashed_line(
                        window,
                        self.w2s(r.x1, r.y1),
                        self.w2s(r.x2, r.y2),
                        2.0,
                        18.0,
                        16.0,
                        hex_hsla(0xe2e8f0, 0.28),
                    );
                }
            }
            ArenaTheme::Desert => {
                // Warm golden-ochre tactical desert sand base + sunlit dune ridges
                window.paint_quad(fill(self.rect_bounds(0.0, 0.0, w, h), hex_hsla(0x5c4a32, 1.0)));
                window.paint_quad(fill(
                    self.rect_bounds(w * 0.08, h * 0.08, w * 0.84, h * 0.84),
                    hex_hsla(0x6d583c, 0.78),
                ));
                // Swept sand dune drifts across the desert floor
                for &(dx0, dy0, dw, dh) in &[
                    (110.0, 140.0, 460.0, 120.0),
                    (740.0, 110.0, 520.0, 110.0),
                    (1480.0, 160.0, 500.0, 120.0),
                    (240.0, 560.0, 360.0, 150.0),
                    (1560.0, 580.0, 380.0, 140.0),
                    (160.0, 1080.0, 480.0, 120.0),
                    (820.0, 1120.0, 540.0, 110.0),
                    (1520.0, 1070.0, 480.0, 120.0),
                ] {
                    if self.is_visible_rect(dx0, dy0, dw, dh, 20.0) {
                        window.paint_quad(quad(
                            self.rect_bounds(dx0, dy0, dw, dh),
                            Corners::all(px((28.0 * self.zoom).max(4.0))),
                            hex_hsla(0x7d6646, 0.42),
                            Edges::all(px(0.0)),
                            transparent_black(),
                            BorderStyle::Solid,
                        ));
                    }
                }
            }
            ArenaTheme::Grassland => {
                // Lush tactical meadow grass floor ("etraf çimen")
                window.paint_quad(fill(self.rect_bounds(0.0, 0.0, w, h), hex_hsla(0x253922, 1.0)));
                window.paint_quad(fill(
                    self.rect_bounds(w * 0.08, h * 0.08, w * 0.84, h * 0.84),
                    hex_hsla(0x2e4629, 0.78),
                ));
                // Subtle natural meadow grass patches
                for &(px0, py0, pw, ph) in &[
                    (120.0, 120.0, 340.0, 260.0),
                    (520.0, 520.0, 310.0, 280.0),
                    (140.0, 920.0, 360.0, 270.0),
                    (1460.0, 140.0, 380.0, 260.0),
                    (1380.0, 540.0, 320.0, 280.0),
                    (1520.0, 960.0, 360.0, 260.0),
                ] {
                    if self.is_visible_rect(px0, py0, pw, ph, 20.0) {
                        window.paint_quad(fill(
                            self.rect_bounds(px0, py0, pw, ph),
                            hex_hsla(0x365430, 0.35),
                        ));
                    }
                }
            }
        }

        // Single batched PathBuilder for ALL visible 100x100 tactical grid lines!
        let x_start = (((self.view_min_x / 100.0).floor() * 100.0).max(100.0)) as i32;
        let x_end = (self.view_max_x.min(w - 1.0)) as i32;
        let y_start = (((self.view_min_y / 100.0).floor() * 100.0).max(100.0)) as i32;
        let y_end = (self.view_max_y.min(h - 1.0)) as i32;

        let mut grid_pb = PathBuilder::stroke(px((1.0 * self.zoom).max(1.0)));
        let mut has_grid = false;
        let clamped_y0 = self.view_min_y.max(0.0);
        let clamped_y1 = self.view_max_y.min(h);
        let clamped_x0 = self.view_min_x.max(0.0);
        let clamped_x1 = self.view_max_x.min(w);

        let mut x = x_start;
        while x <= x_end {
            grid_pb.move_to(self.w2s(x as f32, clamped_y0));
            grid_pb.line_to(self.w2s(x as f32, clamped_y1));
            has_grid = true;
            x += 100;
        }
        let mut y = y_start;
        while y <= y_end {
            grid_pb.move_to(self.w2s(clamped_x0, y as f32));
            grid_pb.line_to(self.w2s(clamped_x1, y as f32));
            has_grid = true;
            y += 100;
        }
        if has_grid {
            if let Ok(path) = grid_pb.build() {
                let grid_col = match arena.theme {
                    ArenaTheme::Industrial => hex_hsla(0x94a3b8, 0.075),
                    ArenaTheme::Grassland => hex_hsla(0xd9f99d, 0.045),
                    ArenaTheme::City => hex_hsla(0x94a3b8, 0.03),
                    ArenaTheme::Desert => hex_hsla(0xfef3c7, 0.055),
                };
                window.paint_path(path, grid_col);
            }
        }

        // Draw Water segments (river) & Bridges on ground layer
        let mut has_water = false;
        for o in &arena.obstacles {
            if o.kind != ObstacleKind::Water {
                continue;
            }
            has_water = true;
            if !self.is_visible_rect(o.x - 16.0, o.y, o.w + 32.0, o.h, 20.0) {
                continue;
            }
            // Earthy riverbank shore
            window.paint_quad(fill(
                self.rect_bounds(o.x - 12.0, o.y, o.w + 24.0, o.h),
                hex_hsla(0x5b523e, 0.9),
            ));
            // Outer shallow river blue + deep center channel
            window.paint_quad(fill(
                self.rect_bounds(o.x, o.y, o.w, o.h),
                hex_hsla(0x14526b, 1.0),
            ));
            window.paint_quad(fill(
                self.rect_bounds(o.x + 28.0, o.y, (o.w - 56.0).max(10.0), o.h),
                hex_hsla(0x0f3f54, 0.92),
            ));
            // Subtle water flow ripples
            let mut rip = PathBuilder::stroke(px((1.6 * self.zoom).max(0.9)));
            let mut ry = o.y + 28.0;
            let mut idx = 0usize;
            while ry < o.y + o.h - 18.0 {
                let rx = o.x + 55.0 + ((idx * 97) % (o.w.max(120.0) as usize - 110)) as f32;
                rip.move_to(self.w2s(rx, ry));
                rip.line_to(self.w2s(rx + 42.0, ry + 8.0));
                ry += 38.0;
                idx += 1;
            }
            if let Ok(path) = rip.build() {
                window.paint_path(path, hex_hsla(0x67e8f9, 0.22));
            }
        }

        // Draw 2.5D Bridges spanning over the river
        for b in &arena.bridges {
            if !self.is_visible_rect(b.x, b.y, b.w, b.h, 40.0) {
                continue;
            }
            // Bridge shadow onto river
            window.paint_quad(fill(
                self.rect_bounds(b.x + 6.0, b.y + 10.0, b.w, b.h),
                hex_hsla(0x071a24, 0.45),
            ));
            // Warm dirt approach aprons at both ends of bridge
            window.paint_quad(fill(
                self.rect_bounds(b.x - 34.0, b.y + 16.0, 38.0, b.h - 32.0),
                hex_hsla(0x5e533e, 0.65),
            ));
            window.paint_quad(fill(
                self.rect_bounds(b.x + b.w - 4.0, b.y + 16.0, 38.0, b.h - 32.0),
                hex_hsla(0x5e533e, 0.65),
            ));
            // Main weathered timber/stone bridge deck
            window.paint_quad(fill(
                self.rect_bounds(b.x, b.y, b.w, b.h),
                hex_hsla(0x7c5e3f, 1.0),
            ));
            window.paint_quad(fill(
                self.rect_bounds(b.x + 6.0, b.y + 14.0, b.w - 12.0, b.h - 28.0),
                hex_hsla(0x8f6e4b, 0.92),
            ));
            // Transverse wooden bridge plank seams
            let mut plank_pb = PathBuilder::stroke(px((1.3 * self.zoom).max(0.8)));
            let mut px_cur = b.x + 18.0;
            while px_cur < b.x + b.w - 12.0 {
                plank_pb.move_to(self.w2s(px_cur, b.y + 12.0));
                plank_pb.line_to(self.w2s(px_cur, b.y + b.h - 12.0));
                px_cur += 22.0;
            }
            if let Ok(path) = plank_pb.build() {
                window.paint_path(path, hex_hsla(0x3f2d1c, 0.48));
            }
            // Raised 2.5D top & bottom bridge guardrails
            window.paint_quad(quad(
                self.rect_bounds(b.x, b.y, b.w, 12.0),
                Corners::all(px(2.0)),
                hex_hsla(0x5c432b, 1.0),
                Edges::all(px((1.5 * self.zoom).max(1.0))),
                hex_hsla(0xb08b64, 0.8),
                BorderStyle::Solid,
            ));
            window.paint_quad(quad(
                self.rect_bounds(b.x, b.y + b.h - 12.0, b.w, 12.0),
                Corners::all(px(2.0)),
                hex_hsla(0x5c432b, 1.0),
                Edges::all(px((1.5 * self.zoom).max(1.0))),
                hex_hsla(0xb08b64, 0.8),
                BorderStyle::Solid,
            ));
        }

        // Center tactical line or FFA ring (skip when river or city plaza already anchors map)
        if !has_water && arena.theme != ArenaTheme::City {
            if arena.mode.is_team_mode() {
                self.stroke_dashed_line(
                    window,
                    self.w2s(w * 0.5, 24.0),
                    self.w2s(w * 0.5, h - 24.0),
                    2.0,
                    12.0,
                    10.0,
                    hex_hsla(0xfacc15, 0.12),
                );
            } else {
                self.stroke_circle_quad(window, w * 0.5, h * 0.5, 280.0, 2.0, hex_hsla(0xfacc15, 0.12));
            }
        }

        // Spawn bay markings via GPU quad borders (zero tessellation!)
        for sp in &arena.spawns {
            if !self.is_visible_point(sp.x, sp.y, 100.0) {
                continue;
            }
            let color = match sp.team {
                Team::Blue => hex_hsla(0x38bdf8, 0.24),
                Team::Red => hex_hsla(0xf87171, 0.24),
                Team::Free(slot) => team_accent_color(Team::Free(slot)).opacity(0.26),
            };
            window.paint_quad(quad(
                self.rect_bounds(sp.x - 75.0, sp.y - 75.0, 150.0, 150.0),
                Corners::all(px(2.0)),
                transparent_black(),
                Edges::all(px((2.0 * self.zoom).max(1.0))),
                color,
                BorderStyle::Solid,
            ));
        }

        // Armored arena perimeter border + amber trim (GPU quad borders, zero tessellation!)
        window.paint_quad(quad(
            self.rect_bounds(-4.0, -4.0, w + 8.0, h + 8.0),
            Corners::all(px(0.0)),
            transparent_black(),
            Edges::all(px((8.0 * self.zoom).max(2.0))),
            hex_hsla(0x475569, 1.0),
            BorderStyle::Solid,
        ));
        window.paint_quad(quad(
            self.rect_bounds(4.0, 4.0, w - 8.0, h - 8.0),
            Corners::all(px(0.0)),
            transparent_black(),
            Edges::all(px((2.0 * self.zoom).max(1.0))),
            hex_hsla(0xf59e0b, 0.45),
            BorderStyle::Solid,
        ));
    }

    fn draw_decals(&self, window: &mut Window, vfx: &VfxState) {
        // Single batched PathBuilder for ALL visible tread tracks!
        let hy = TANK_SPEC.half_width;
        let mut tread_pb = PathBuilder::fill();
        let mut has_treads = false;
        for t in &vfx.treads {
            if !self.is_visible_point(t.x, t.y, 40.0) {
                continue;
            }
            let c = t.angle.cos();
            let s = t.angle.sin();
            self.push_rot_rect_to_builder(&mut tread_pb, t.x, t.y, c, s, -5.0, -hy + 2.0, 10.0, 7.0, 0.0);
            self.push_rot_rect_to_builder(&mut tread_pb, t.x, t.y, c, s, -5.0, hy - 9.0, 10.0, 7.0, 0.0);
            has_treads = true;
        }
        if has_treads {
            if let Ok(path) = tread_pb.build() {
                window.paint_path(path, hex_hsla(0x0a0e13, 0.34));
            }
        }

        // Scorch craters via zero-tessellation GPU circular quads!
        for s in &vfx.scorches {
            if !self.is_visible_point(s.x, s.y, s.r + 10.0) {
                continue;
            }
            self.fill_circle_quad(window, s.x, s.y, s.r, hex_hsla(0x090b0e, s.alpha * 0.45));
            self.fill_circle_quad(window, s.x, s.y, s.r * 0.55, hex_hsla(0x090b0e, s.alpha * 0.85));
        }
    }

    fn draw_obstacle_shadows_batched(&self, window: &mut Window, obstacles: &[Obstacle]) {
        let mut pb = PathBuilder::fill();
        let mut has_any = false;
        for o in obstacles {
            if matches!(o.kind, ObstacleKind::Water | ObstacleKind::Fountain)
                || !self.is_visible_rect(o.x, o.y, o.w, o.h, 80.0)
            {
                continue;
            }
            let sx = o.height * 0.62;
            let sy = o.height * 0.52;
            pb.move_to(self.w2s(o.x + o.w, o.y));
            pb.line_to(self.w2s(o.x + o.w + sx, o.y + sy));
            pb.line_to(self.w2s(o.x + o.w + sx, o.y + o.h + sy));
            pb.line_to(self.w2s(o.x + sx, o.y + o.h + sy));
            pb.line_to(self.w2s(o.x, o.y + o.h));
            pb.close();
            has_any = true;
        }
        if has_any {
            if let Ok(path) = pb.build() {
                window.paint_path(path, hex_hsla(0x000000, 0.38));
            }
        }
    }

    fn draw_obstacle_25d(&self, window: &mut Window, o: &Obstacle, theme: ArenaTheme) {
        if o.kind == ObstacleKind::Water {
            return;
        }
        let cx = o.x + o.w * 0.5;
        let cy = o.y + o.h * 0.5;
        let parallax = (o.height / 30.0) * 0.045;
        let off_x = clamp((cx - self.cam_x) * parallax, -16.0, 16.0);
        let off_y = -o.height * 0.48 + clamp((cy - self.cam_y) * parallax, -14.0, 14.0);

        // Ornate circular city plaza fountain (ObstacleKind::Fountain)
        if o.kind == ObstacleKind::Fountain {
            let r = o.w.min(o.h) * 0.5;
            // Ground shadow
            self.fill_circle_quad(window, cx + 6.0, cy + 7.0, r + 4.0, hex_hsla(0x000000, 0.36));
            // Outer carved stone basin rim
            self.fill_circle_quad(window, cx, cy, r, hex_hsla(0x7d7a74, 1.0));
            self.stroke_circle_quad(window, cx, cy, r, 2.5, hex_hsla(0x3f3d3a, 0.9));
            self.stroke_circle_quad(window, cx, cy, r - 6.0, 1.5, hex_hsla(0xa8a49c, 0.75));
            // Sparkling turquoise fountain pool
            self.fill_circle_quad(window, cx, cy, r - 14.0, hex_hsla(0x166885, 1.0));
            self.fill_circle_quad(window, cx, cy, r - 28.0, hex_hsla(0x1e83a6, 0.92));
            // Concentric water ripple rings
            self.stroke_circle_quad(window, cx, cy, r * 0.62, 1.5, hex_hsla(0x7dd3fc, 0.45));
            self.stroke_circle_quad(window, cx, cy, r * 0.42, 1.4, hex_hsla(0xbae6fd, 0.55));
            // Raised central stone fountain pedestal + bright water spray
            self.fill_circle_quad(window, cx + 3.0, cy + 4.0, 26.0, hex_hsla(0x082f49, 0.4));
            self.fill_circle_quad(window, cx, cy - 4.0, 25.0, hex_hsla(0x8c8880, 1.0));
            self.stroke_circle_quad(window, cx, cy - 4.0, 25.0, 2.0, hex_hsla(0x4b4945, 0.9));
            self.fill_circle_quad(window, cx, cy - 8.0, 13.0, hex_hsla(0x38bdf8, 0.85));
            self.fill_circle_quad(window, cx, cy - 10.0, 6.0, hex_hsla(0xe0f2fe, 0.95));
            return;
        }

        // Tall 2.5D European urban buildings (ObstacleKind::Building)
        if o.kind == ObstacleKind::Building {
            let tx = o.x + off_x;
            let ty = o.y + off_y;
            let base = [
                self.w2s(o.x, o.y),
                self.w2s(o.x + o.w, o.y),
                self.w2s(o.x + o.w, o.y + o.h),
                self.w2s(o.x, o.y + o.h),
            ];
            let top = [
                self.w2s(tx, ty),
                self.w2s(tx + o.w, ty),
                self.w2s(tx + o.w, ty + o.h),
                self.w2s(tx, ty + o.h),
            ];
            // Extruded architectural brick/plaster walls
            if off_y < 0.0 {
                self.fill_poly(window, &[base[3], base[2], top[2], top[3]], hex_hsla(0x363b45, 1.0));
            } else {
                self.fill_poly(window, &[base[0], base[1], top[1], top[0]], hex_hsla(0x474d59, 1.0));
            }
            if off_x < 0.0 {
                self.fill_poly(window, &[base[1], base[2], top[2], top[1]], hex_hsla(0x474d59, 1.0));
            } else if off_x > 0.0 {
                self.fill_poly(window, &[base[0], base[3], top[3], top[0]], hex_hsla(0x363b45, 1.0));
            }
            // Alternate warm terracotta & slate European rooftops deterministically by position
            let is_terracotta = ((o.x as i32 / 100 + o.y as i32 / 100) % 2) == 0;
            let (roof_col, trim_col, inner_col) = if is_terracotta {
                (hex_hsla(0x6e473b, 1.0), hex_hsla(0x9c6d5e, 0.9), hex_hsla(0x52342b, 0.55))
            } else {
                (hex_hsla(0x4c5666, 1.0), hex_hsla(0x7c8899, 0.9), hex_hsla(0x343c47, 0.55))
            };
            window.paint_quad(quad(
                self.rect_bounds(tx, ty, o.w, o.h),
                Corners::all(px(2.0)),
                roof_col,
                Edges::all(px((2.5 * self.zoom).max(1.2))),
                trim_col,
                BorderStyle::Solid,
            ));
            // Recessed rooftop parapet courtyard + roof ridge line + AC/chimney detail
            window.paint_quad(fill(
                self.rect_bounds(tx + 14.0, ty + 14.0, (o.w - 28.0).max(8.0), (o.h - 28.0).max(8.0)),
                inner_col,
            ));
            let mut ridge = PathBuilder::stroke(px((1.8 * self.zoom).max(1.0)));
            if o.w >= o.h {
                ridge.move_to(self.w2s(tx + 20.0, ty + o.h * 0.5));
                ridge.line_to(self.w2s(tx + o.w - 20.0, ty + o.h * 0.5));
            } else {
                ridge.move_to(self.w2s(tx + o.w * 0.5, ty + 20.0));
                ridge.line_to(self.w2s(tx + o.w * 0.5, ty + o.h - 20.0));
            }
            if let Ok(path) = ridge.build() {
                window.paint_path(path, trim_col.opacity(0.65));
            }
            // Small rooftop vent/skylight box
            window.paint_quad(fill(
                self.rect_bounds(tx + 24.0, ty + 24.0, 26.0, 22.0),
                hex_hsla(0x1e2530, 0.8),
            ));
            return;
        }

        // Chunky 2.5D beveled rectangular stone boulder matching the exact AABB hitbox (zero invisible corners!)
        if o.kind == ObstacleKind::Rock {
            let tx = o.x + off_x;
            let ty = o.y + off_y;
            let base = [
                self.w2s(o.x, o.y),
                self.w2s(o.x + o.w, o.y),
                self.w2s(o.x + o.w, o.y + o.h),
                self.w2s(o.x, o.y + o.h),
            ];
            let top = [
                self.w2s(tx, ty),
                self.w2s(tx + o.w, ty),
                self.w2s(tx + o.w, ty + o.h),
                self.w2s(tx, ty + o.h),
            ];
            // Extruded dark granite or warm desert sandstone cliff walls
            let (side_dark, side_light, top_col, trim_col, ridge_col, crack_col) =
                if theme == ArenaTheme::Desert {
                    (
                        hex_hsla(0x6e4d2e, 1.0),
                        hex_hsla(0x876039, 1.0),
                        hex_hsla(0xa3784a, 1.0),
                        hex_hsla(0xc49a68, 0.9),
                        hex_hsla(0xb58857, 0.85),
                        hex_hsla(0x52371e, 0.55),
                    )
                } else {
                    (
                        hex_hsla(0x3b3936, 1.0),
                        hex_hsla(0x4d4a46, 1.0),
                        hex_hsla(0x6b6862, 1.0),
                        hex_hsla(0x8c887f, 0.9),
                        hex_hsla(0x7e7a72, 0.85),
                        hex_hsla(0x3b3936, 0.55),
                    )
                };
            if off_y < 0.0 {
                self.fill_poly(window, &[base[3], base[2], top[2], top[3]], side_dark);
            } else {
                self.fill_poly(window, &[base[0], base[1], top[1], top[0]], side_light);
            }
            if off_x < 0.0 {
                self.fill_poly(window, &[base[1], base[2], top[2], top[1]], side_light);
            } else if off_x > 0.0 {
                self.fill_poly(window, &[base[0], base[3], top[3], top[0]], side_dark);
            }
            // Exact-footprint boulder top with subtle rounded corners & bevel
            window.paint_quad(quad(
                self.rect_bounds(tx, ty, o.w, o.h),
                Corners::all(px((6.0 * self.zoom).max(2.0))),
                top_col,
                Edges::all(px((2.0 * self.zoom).max(1.0))),
                trim_col,
                BorderStyle::Solid,
            ));
            // Inner rocky ridge facet & natural stone cracks
            let pad_x = o.w * 0.14;
            let pad_y = o.h * 0.14;
            let ridge = [
                self.w2s(tx + pad_x, ty + pad_y * 1.4),
                self.w2s(tx + o.w - pad_x * 1.2, ty + pad_y),
                self.w2s(tx + o.w - pad_x, ty + o.h - pad_y * 1.5),
                self.w2s(tx + pad_x * 1.3, ty + o.h - pad_y),
            ];
            self.fill_poly(window, &ridge, ridge_col);
            let mut crack_pb = PathBuilder::stroke(px((1.4 * self.zoom).max(0.9)));
            crack_pb.move_to(self.w2s(tx + o.w * 0.22, ty + o.h * 0.30));
            crack_pb.line_to(self.w2s(tx + o.w * 0.52, ty + o.h * 0.48));
            crack_pb.line_to(self.w2s(tx + o.w * 0.78, ty + o.h * 0.40));
            crack_pb.move_to(self.w2s(tx + o.w * 0.52, ty + o.h * 0.48));
            crack_pb.line_to(self.w2s(tx + o.w * 0.42, ty + o.h * 0.76));
            if let Ok(path) = crack_pb.build() {
                window.paint_path(path, crack_col);
            }
            return;
        }

        let tx = o.x + off_x;
        let ty = o.y + off_y;

        let (top_col, side_dark, side_light, trim_col) = match o.kind {
            ObstacleKind::Bunker => (
                hex_hsla(0x475569, 1.0),
                hex_hsla(0x26303e, 1.0),
                hex_hsla(0x334155, 1.0),
                hex_hsla(0x64748b, 1.0),
            ),
            ObstacleKind::Steel => (
                hex_hsla(0x3b4a5e, 1.0),
                hex_hsla(0x1e293b, 1.0),
                hex_hsla(0x2c3a4f, 1.0),
                hex_hsla(0x94a3b8, 1.0),
            ),
            ObstacleKind::Concrete
            | ObstacleKind::Rock
            | ObstacleKind::Water
            | ObstacleKind::Building
            | ObstacleKind::Fountain => {
                if theme == ArenaTheme::Desert {
                    (
                        hex_hsla(0x968265, 1.0),
                        hex_hsla(0x5c4e3b, 1.0),
                        hex_hsla(0x75644c, 1.0),
                        hex_hsla(0xb8a382, 1.0),
                    )
                } else {
                    (
                        hex_hsla(0x525b66, 1.0),
                        hex_hsla(0x2b313a, 1.0),
                        hex_hsla(0x3d4550, 1.0),
                        hex_hsla(0x74808f, 1.0),
                    )
                }
            }
        };

        let base = [
            self.w2s(o.x, o.y),
            self.w2s(o.x + o.w, o.y),
            self.w2s(o.x + o.w, o.y + o.h),
            self.w2s(o.x, o.y + o.h),
        ];
        let top = [
            self.w2s(tx, ty),
            self.w2s(tx + o.w, ty),
            self.w2s(tx + o.w, ty + o.h),
            self.w2s(tx, ty + o.h),
        ];

        // Vertical extruded wall
        if off_y < 0.0 {
            self.fill_poly(window, &[base[3], base[2], top[2], top[3]], side_dark);
        } else {
            self.fill_poly(window, &[base[0], base[1], top[1], top[0]], side_light);
        }

        // Horizontal extruded wall
        if off_x < 0.0 {
            self.fill_poly(window, &[base[1], base[2], top[2], top[1]], side_light);
        } else if off_x > 0.0 {
            self.fill_poly(window, &[base[0], base[3], top[3], top[0]], side_dark);
        }

        // Rooftop surface + bevel border via single GPU quad!
        window.paint_quad(quad(
            self.rect_bounds(tx, ty, o.w, o.h),
            Corners::all(px(1.0)),
            top_col,
            Edges::all(px((2.0 * self.zoom).max(1.0))),
            trim_col,
            BorderStyle::Solid,
        ));

        // Recessed rooftop slab
        if o.w > 24.0 && o.h > 24.0 {
            window.paint_quad(fill(
                self.rect_bounds(tx + 10.0, ty + 10.0, o.w - 20.0, o.h - 20.0),
                hex_hsla(0x0f172a, 0.25),
            ));
        }

        if o.kind == ObstacleKind::Bunker {
            window.paint_quad(quad(
                self.rect_bounds(tx + 16.0, ty + 16.0, o.w - 32.0, o.h - 32.0),
                Corners::all(px(2.0)),
                transparent_black(),
                Edges::all(px((3.0 * self.zoom).max(1.5))),
                hex_hsla(0xf59e0b, 0.34),
                BorderStyle::Solid,
            ));
            let vcx = tx + o.w * 0.5;
            let vcy = ty + o.h * 0.5;
            let vr = 22.0 * self.zoom;
            let vc = self.w2s(vcx, vcy);
            let scx: f32 = vc.x.into();
            let scy: f32 = vc.y.into();
            window.paint_quad(quad(
                Bounds::new(point(px(scx - vr), px(scy - vr)), size(px(vr * 2.0), px(vr * 2.0))),
                Corners::all(px(vr)),
                hex_hsla(0x1e293b, 1.0),
                Edges::all(px((2.0 * self.zoom).max(1.0))),
                hex_hsla(0x64748b, 1.0),
                BorderStyle::Solid,
            ));
        }
    }

    fn draw_trees_25d(&self, window: &mut Window, trees: &[TreeProp], theme: ArenaTheme) {
        let lift_y = -12.0;
        if theme == ArenaTheme::Desert {
            // Precompute 7 starburst palm frond directions once & batch all fronds into 2 PathBuilders
            let frond_dirs: [(f32, f32); 7] = std::array::from_fn(|i| {
                let a = (i as f32 / 7.0) * TAU + 0.3;
                (a.cos(), a.sin())
            });
            let mut frond_pb = PathBuilder::stroke(px((4.6 * self.zoom).max(2.0)));
            let mut hi_pb = PathBuilder::stroke(px((2.0 * self.zoom).max(1.0)));
            let mut has_palms = false;

            for t in trees {
                if !self.is_visible_point(t.x, t.y, t.radius + 30.0) {
                    continue;
                }
                has_palms = true;
                self.fill_circle_quad(window, t.x + 10.0, t.y + 11.0, t.radius * 0.96, hex_hsla(0x091208, 0.36));
                self.fill_circle_quad(window, t.x, t.y, t.radius * 0.24, hex_hsla(0x5c4028, 0.88));
                let center = self.w2s(t.x, t.y + lift_y);
                let r_outer = t.radius * 1.05;
                let r_inner = t.radius * 0.82;
                for &(dc, ds) in &frond_dirs {
                    frond_pb.move_to(center);
                    frond_pb.line_to(self.w2s(t.x + dc * r_outer, t.y + lift_y + ds * r_outer));
                    hi_pb.move_to(center);
                    hi_pb.line_to(self.w2s(t.x + dc * r_inner, t.y + lift_y + ds * r_inner));
                }
            }
            if has_palms {
                if let Ok(path) = frond_pb.build() {
                    window.paint_path(path, hex_hsla(0x36692c, 0.90));
                }
                if let Ok(path) = hi_pb.build() {
                    window.paint_path(path, hex_hsla(0x5b9445, 0.85));
                }
                for t in trees {
                    if self.is_visible_point(t.x, t.y, t.radius + 30.0) {
                        self.fill_circle_quad(window, t.x, t.y + lift_y, t.radius * 0.24, hex_hsla(0x5e4226, 0.95));
                    }
                }
            }
            return;
        }

        for t in trees {
            if !self.is_visible_point(t.x, t.y, t.radius + 30.0) {
                continue;
            }
            // Soft ground shadow
            self.fill_circle_quad(window, t.x + 10.0, t.y + 11.0, t.radius * 0.96, hex_hsla(0x091208, 0.36));
            // Trunk base hint
            self.fill_circle_quad(window, t.x, t.y, t.radius * 0.24, hex_hsla(0x5c4028, 0.88));
            // Layered leafy forest canopy
            self.fill_circle_quad(window, t.x, t.y + lift_y, t.radius, hex_hsla(0x1e4d23, 0.88));
            self.fill_circle_quad(window, t.x - t.radius * 0.22, t.y + lift_y - t.radius * 0.16, t.radius * 0.72, hex_hsla(0x2b6b30, 0.88));
            self.fill_circle_quad(window, t.x + t.radius * 0.24, t.y + lift_y + t.radius * 0.12, t.radius * 0.62, hex_hsla(0x265e2b, 0.86));
            self.fill_circle_quad(window, t.x - t.radius * 0.16, t.y + lift_y - t.radius * 0.26, t.radius * 0.42, hex_hsla(0x408c42, 0.78));
            self.stroke_circle_quad(window, t.x, t.y + lift_y, t.radius, 1.5, hex_hsla(0x133317, 0.75));
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn fill_rot_poly(
        &self,
        window: &mut Window,
        cx: f32,
        cy: f32,
        angle: f32,
        local_pts: &[(f32, f32)],
        y_lift: f32,
        color: Hsla,
    ) {
        if local_pts.len() < 3 {
            return;
        }
        let c = angle.cos();
        let s = angle.sin();
        let mut b = PathBuilder::fill();
        let (x0, y0) = local_pts[0];
        b.move_to(self.w2s(cx + x0 * c - y0 * s, cy + y_lift + x0 * s + y0 * c));
        for &(lx, ly) in &local_pts[1..] {
            b.line_to(self.w2s(cx + lx * c - ly * s, cy + y_lift + lx * s + ly * c));
        }
        b.close();
        if let Ok(path) = b.build() {
            window.paint_path(path, color);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn stroke_rot_poly(
        &self,
        window: &mut Window,
        cx: f32,
        cy: f32,
        angle: f32,
        local_pts: &[(f32, f32)],
        y_lift: f32,
        width: f32,
        color: Hsla,
    ) {
        if local_pts.len() < 2 {
            return;
        }
        let c = angle.cos();
        let s = angle.sin();
        let mut b = PathBuilder::stroke(px((width * self.zoom).max(1.0)));
        let (x0, y0) = local_pts[0];
        b.move_to(self.w2s(cx + x0 * c - y0 * s, cy + y_lift + x0 * s + y0 * c));
        for &(lx, ly) in &local_pts[1..] {
            b.line_to(self.w2s(cx + lx * c - ly * s, cy + y_lift + lx * s + ly * c));
        }
        b.close();
        if let Ok(path) = b.build() {
            window.paint_path(path, color);
        }
    }

    pub(super) fn wheeled_8x8_axle_xs(model: TankModelId) -> [f32; 4] {
        match model {
            TankModelId::RuBtr90 => [-28.0, -13.0, 9.5, 24.5],
            _ => [-27.0, -9.5, 8.0, 25.5],
        }
    }

    /// Draws ground-level 8x8 off-road rubber tires, axles, tread lugs, sidewalls, hubs,
    /// and a narrow V-hull underbody for wheeled armored vehicles (NO steel tracks!).
    #[allow(clippy::too_many_arguments)]
    fn draw_wheeled_8x8_chassis_25d(
        &self,
        window: &mut Window,
        tank: &TankSnapshot,
        palette: &TankPalette,
        vhx: f32,
        vhy: f32,
        hc: f32,
        hs: f32,
    ) {
        let ink = hex_hsla(0x0d1217, 0.96);
        let axles = Self::wheeled_8x8_axle_xs(tank.tank_model);
        let tire_len = 12.2_f32;
        let tire_w = 6.6_f32;
        let left_y = -vhy - 2.8;
        let right_y = vhy - tire_w + 2.8;

        // 1. Cross-axles & suspension struts
        {
            let mut axle_pb = PathBuilder::fill();
            for &ax in &axles {
                self.push_rot_rect_to_builder(
                    &mut axle_pb, tank.x, tank.y, hc, hs,
                    ax - 1.8, -vhy + 0.5, 3.6, vhy * 2.0 - 1.0, 0.0,
                );
            }
            if let Ok(path) = axle_pb.build() {
                window.paint_path(path, hex_hsla(0x1b212b, 0.96));
            }
        }

        // 2. Narrow lower V-hull underbody belly (leaves open gaps between all 4 wheels per side)
        self.fill_rot_rect(
            window, tank.x, tank.y, tank.hull_angle,
            -vhx + 4.0, -vhy + 4.4, vhx * 2.0 - 8.0, vhy * 2.0 - 8.8,
            0.0, palette.hull_dark,
        );

        // 3. Rubber tire contact shadows
        {
            let mut sh_pb = PathBuilder::fill();
            for &ax in &axles {
                let x0 = ax - tire_len * 0.5;
                self.push_rot_rect_to_builder(&mut sh_pb, tank.x + 2.5, tank.y + 3.0, hc, hs, x0, left_y, tire_len, tire_w, 0.0);
                self.push_rot_rect_to_builder(&mut sh_pb, tank.x + 2.5, tank.y + 3.0, hc, hs, x0, right_y, tire_len, tire_w, 0.0);
            }
            if let Ok(path) = sh_pb.build() {
                window.paint_path(path, hex_hsla(0x000000, 0.44));
            }
        }

        // 4. 8 distinct chunky off-road rubber tires with crisp inked outlines
        for &ax in &axles {
            let x0 = ax - tire_len * 0.5;
            let x1 = ax + tire_len * 0.5;
            for &ty0 in &[left_y, right_y] {
                let ty1 = ty0 + tire_w;
                let tire_poly: [(f32, f32); 8] = [
                    (x0 + 1.8, ty0),
                    (x1 - 1.8, ty0),
                    (x1, ty0 + 1.4),
                    (x1, ty1 - 1.4),
                    (x1 - 1.8, ty1),
                    (x0 + 1.8, ty1),
                    (x0, ty1 - 1.4),
                    (x0, ty0 + 1.4),
                ];
                self.fill_rot_poly(window, tank.x, tank.y, tank.hull_angle, &tire_poly, -0.8, hex_hsla(0x141921, 1.0));
                self.stroke_rot_poly(window, tank.x, tank.y, tank.hull_angle, &tire_poly, -0.8, 1.4, ink);
            }
        }

        // 5. Outer rubber sidewall highlight + off-road tread lugs + metallic wheel hub caps
        {
            let mut sidewall_pb = PathBuilder::fill();
            let mut tread_pb = PathBuilder::fill();
            let mut hub_pb = PathBuilder::fill();
            for &ax in &axles {
                let x0 = ax - tire_len * 0.5;
                self.push_rot_rect_to_builder(&mut sidewall_pb, tank.x, tank.y, hc, hs, x0 + 1.6, left_y + 0.5, tire_len - 3.2, 1.6, -1.0);
                self.push_rot_rect_to_builder(&mut sidewall_pb, tank.x, tank.y, hc, hs, x0 + 1.6, right_y + tire_w - 2.1, tire_len - 3.2, 1.6, -1.0);
                for &dx in &[-3.6, 0.0, 3.6] {
                    self.push_rot_rect_to_builder(&mut tread_pb, tank.x, tank.y, hc, hs, ax + dx - 1.0, left_y + 2.0, 2.0, tire_w - 2.6, -1.0);
                    self.push_rot_rect_to_builder(&mut tread_pb, tank.x, tank.y, hc, hs, ax + dx - 1.0, right_y + 0.6, 2.0, tire_w - 2.6, -1.0);
                }
                self.push_rot_rect_to_builder(&mut hub_pb, tank.x, tank.y, hc, hs, ax - 1.7, left_y + 0.2, 3.4, 1.5, -1.1);
                self.push_rot_rect_to_builder(&mut hub_pb, tank.x, tank.y, hc, hs, ax - 1.7, right_y + tire_w - 1.7, 3.4, 1.5, -1.1);
            }
            if let Ok(path) = sidewall_pb.build() {
                window.paint_path(path, hex_hsla(0x28313e, 0.90));
            }
            if let Ok(path) = tread_pb.build() {
                window.paint_path(path, hex_hsla(0x364152, 0.86));
            }
            if let Ok(path) = hub_pb.build() {
                window.paint_path(path, hex_hsla(0x64748b, 0.92));
            }
        }
    }

    fn draw_tank_25d(
        &self,
        window: &mut Window,
        cx: &mut App,
        tank: &TankSnapshot,
        mode: GameMode,
        is_local: bool,
        show_overlay: bool,
    ) {
        let spec = tank.tank_model.spec();
        let hx = spec.half_length;
        let hy = spec.half_width;
        let palette = if mode == GameMode::TwoVsTwo {
            tank_palette(tank.team, tank.alive)
        } else {
            realistic_tank_palette(tank.tank_model, tank.team, tank.alive)
        };
        let tc = tank.turret_angle.cos();
        let ts = tank.turret_angle.sin();

        // Authentic real-world top-down hull proportions (collision OBB stays identical & fair)
        let style = tank.tank_model.visual_style();
        let (vhx, vhy) = if tank.tank_model == TankModelId::DeWiesel1a2Tow {
            // Ultra-compact tracked TOW weapon carrier!
            (hx - 9.0, hy - 6.5)
        } else {
            match style {
                TankVisualStyle::M48Patton | TankVisualStyle::M60Patton => (hx + 0.5, hy + 0.5),
                TankVisualStyle::M60TmSabra => (hx + 1.5, hy + 1.0),
                TankVisualStyle::Abrams => (hx + 3.0, hy + 2.2),
                TankVisualStyle::SovietEarly | TankVisualStyle::T72Series => (hx - 2.5, hy - 1.0),
                TankVisualStyle::T80U => (hx - 1.8, hy - 0.5),
                TankVisualStyle::T90MProryv => (hx - 1.5, hy + 0.5),
                TankVisualStyle::Leopard1 => (hx + 2.0, hy - 1.0),
                TankVisualStyle::Leopard2A4 | TankVisualStyle::Leopard2Arrow => (hx + 3.2, hy + 1.6),
                TankVisualStyle::Altay => (hx + 3.4, hy + 1.8),
                TankVisualStyle::CenturionVickers => (hx + 1.2, hy + 0.2),
                TankVisualStyle::Chieftain => (hx + 2.5, hy + 1.2),
                TankVisualStyle::Challenger => (hx + 3.2, hy + 2.0),
                TankVisualStyle::LightIfvTracked => (hx - 3.5, hy - 2.5),
                TankVisualStyle::LightIfvWheeled => (hx - 1.5, hy - 3.0),
            }
        };

        // Fast-path: High-FPS Blender-rendered 24-frame directional 3D cel-shaded sprites!
        if let Some(sprites) = tank_sprites::get_tank_sprites(tank.tank_model) {
            let hull_lift = -5.0;
            let recoil_dist = tank.recoil * 10.0;
            let sprite_world = 112.0_f32;
            let half_sp = sprite_world * 0.5;

            // 1. Soft grounded contact shadow
            self.fill_rot_rect(
                window,
                tank.x + 5.5,
                tank.y + 7.5,
                tank.hull_angle,
                -vhx - 1.5,
                -vhy - 1.5,
                vhx * 2.0 + 3.0,
                vhy * 2.0 + 3.0,
                0.0,
                hex_hsla(0x000000, 0.36),
            );

            // 2. Team identification ring (crisp & unmistakable in 2v2; subtle local marker otherwise)
            if tank.alive {
                if mode == GameMode::TwoVsTwo {
                    let ring_col = team_accent_color(tank.team);
                    self.fill_circle_quad(window, tank.x, tank.y + 3.0, vhx + 7.5, ring_col.opacity(0.14));
                    self.stroke_circle_quad(window, tank.x, tank.y + 3.0, vhx + 7.5, 2.8, ring_col.opacity(0.88));
                } else if is_local {
                    self.stroke_circle_quad(
                        window,
                        tank.x,
                        tank.y + 3.0,
                        vhx + 7.0,
                        1.8,
                        palette.accent.opacity(0.45),
                    );
                }
            }

            // 3. Subtle frontal armor arc when tactical overlay enabled
            if show_overlay && tank.alive {
                let arc_col = palette.accent.opacity(if is_local { 0.38 } else { 0.22 });
                let r = vhx + 13.0;
                let mut pb = PathBuilder::stroke(px((2.0 * self.zoom).max(1.2)));
                let steps = 8;
                for i in 0..=steps {
                    let t = -0.58 + (i as f32 / steps as f32) * 1.16;
                    let a = tank.hull_angle + t;
                    let p = self.w2s(tank.x + a.cos() * r, tank.y + a.sin() * r);
                    if i == 0 {
                        pb.move_to(p);
                    } else {
                        pb.line_to(p);
                    }
                }
                if let Ok(path) = pb.build() {
                    window.paint_path(path, arc_col);
                }
            }

            // 4. Blender-rendered 3D Hull Sprite
            let hull_frame = tank_sprites::angle_to_frame(tank.hull_angle, sprites.frame_count);
            let hull_bounds = self.rect_bounds(
                tank.x - half_sp,
                tank.y - half_sp,
                sprite_world,
                sprite_world,
            );
            let _ = window.paint_image(
                hull_bounds,
                hull_bounds,
                Corners::default(),
                Arc::clone(&sprites.hull),
                hull_frame,
                !tank.alive,
            );

            // 5. Nitro exhaust flame jet behind hull when active
            if tank.alive && tank.nitro_timer > 0.01 {
                self.fill_rot_rect(
                    window, tank.x, tank.y, tank.hull_angle,
                    -vhx - 16.0, -8.5, 16.0, 5.5, hull_lift + 1.0, hex_hsla(0x38bdf8, 0.85),
                );
                self.fill_rot_rect(
                    window, tank.x, tank.y, tank.hull_angle,
                    -vhx - 16.0, 3.0, 16.0, 5.5, hull_lift + 1.0, hex_hsla(0x38bdf8, 0.85),
                );
                self.fill_rot_rect(
                    window, tank.x, tank.y, tank.hull_angle,
                    -vhx - 10.0, -7.2, 10.0, 3.0, hull_lift + 1.0, hex_hsla(0xe0f2fe, 0.95),
                );
                self.fill_rot_rect(
                    window, tank.x, tank.y, tank.hull_angle,
                    -vhx - 10.0, 4.2, 10.0, 3.0, hull_lift + 1.0, hex_hsla(0xe0f2fe, 0.95),
                );
            }

            // 6. Blender-rendered 3D Turret Sprite (aligned on turret ring + barrel recoil kick!)
            let turret_frame = tank_sprites::angle_to_frame(tank.turret_angle, sprites.frame_count);
            let tx = tank.x - tc * recoil_dist * 0.65;
            let ty = tank.y - ts * recoil_dist * 0.65;
            let turret_bounds = self.rect_bounds(
                tx - half_sp,
                ty - half_sp,
                sprite_world,
                sprite_world,
            );
            let _ = window.paint_image(
                turret_bounds,
                turret_bounds,
                Corners::default(),
                Arc::clone(&sprites.turret),
                turret_frame,
                !tank.alive,
            );

            // 7. Hit / ricochet feedback ring
            if tank.ricochet_flash > 0.01 {
                let alpha = (tank.ricochet_flash * 0.85).min(0.95);
                self.stroke_circle_quad(window, tank.x, tank.y, vhx + 9.0, 3.2, hex_hsla(0x22d3ee, alpha));
                self.fill_circle_quad(window, tank.x, tank.y, vhx + 4.0, hex_hsla(0x22d3ee, alpha * 0.22));
            }
            if tank.hit_flash > 0.01 {
                let alpha = (tank.hit_flash * 0.90).min(0.95);
                self.stroke_circle_quad(window, tank.x, tank.y, vhx + 9.0, 3.4, hex_hsla(0xf87171, alpha));
                self.fill_circle_quad(window, tank.x, tank.y, vhx + 4.0, hex_hsla(0xf87171, alpha * 0.26));
            }

            // 8. Overhead Nameplate + World HP Bar
            if tank.alive {
                let bar_w = 64.0;
                let bar_h = 5.5;
                let bx = tank.x - bar_w * 0.5;
                let by = tank.y - 52.0;
                let ratio = clamp(tank.hp as f32 / tank.max_hp.max(1) as f32, 0.0, 1.0);

                window.paint_quad(fill(
                    self.rect_bounds(bx - 1.5, by - 1.5, bar_w + 3.0, bar_h + 3.0),
                    hex_hsla(0x0f172a, 0.82),
                ));
                if ratio > 0.0 {
                    window.paint_quad(fill(
                        self.rect_bounds(bx, by, bar_w * ratio, bar_h),
                        palette.accent,
                    ));
                }

                let name_pos = self.w2s(tank.x, by - 11.0);
                let label: SharedString = if is_local {
                    format!("{} · {} (SEN)", tank.name, tank.tank_model.short_label_tr()).into()
                } else {
                    format!("{} · {}", tank.name, tank.tank_model.short_label_tr()).into()
                };
                paint_centered_pill_text(
                    window,
                    cx,
                    label,
                    name_pos,
                    (11.0 * self.zoom).clamp(8.5, 13.5),
                    if is_local {
                        hex_hsla(0xf8fafc, 0.96)
                    } else {
                        palette.accent
                    },
                    false,
                );
            }
            return;
        }

        self.draw_tank_procedural_25d_body(window, tank, mode, show_overlay, is_local);

        // 6. Overhead Nameplate + World HP Bar
        if tank.alive {
            let bar_w = 64.0;
            let bar_h = 5.5;
            let bx = tank.x - bar_w * 0.5;
            let by = tank.y - 50.0;
            let ratio = clamp(tank.hp as f32 / tank.max_hp.max(1) as f32, 0.0, 1.0);

            window.paint_quad(fill(
                self.rect_bounds(bx - 1.5, by - 1.5, bar_w + 3.0, bar_h + 3.0),
                hex_hsla(0x0f172a, 0.82),
            ));
            if ratio > 0.0 {
                window.paint_quad(fill(
                    self.rect_bounds(bx, by, bar_w * ratio, bar_h),
                    palette.accent,
                ));
            }

            let name_pos = self.w2s(tank.x, by - 11.0);
            let label: SharedString = if is_local {
                format!("{} · {} (SEN)", tank.name, tank.tank_model.short_label_tr()).into()
            } else {
                format!("{} · {}", tank.name, tank.tank_model.short_label_tr()).into()
            };
            paint_centered_pill_text(
                window,
                cx,
                label,
                name_pos,
                (11.0 * self.zoom).clamp(8.5, 13.5),
                if is_local {
                    hex_hsla(0xf8fafc, 0.96)
                } else {
                    palette.accent
                },
                false,
            );
        }
    }

    fn draw_tank_procedural_25d_body(
        &self,
        window: &mut Window,
        tank: &TankSnapshot,
        mode: GameMode,
        show_overlay: bool,
        is_local: bool,
    ) {
        let spec = tank.tank_model.spec();
        let hx = spec.half_length;
        let hy = spec.half_width;
        let barrel_len = if tank.tank_model == TankModelId::DeWiesel1a2Tow {
            34.0
        } else {
            spec.barrel_length
        };
        let realistic_paint = mode != GameMode::TwoVsTwo && tank.alive;
        let palette = if mode == GameMode::TwoVsTwo {
            tank_palette(tank.team, tank.alive)
        } else {
            realistic_tank_palette(tank.tank_model, tank.team, tank.alive)
        };
        let hc = tank.hull_angle.cos();
        let hs = tank.hull_angle.sin();
        let tc = tank.turret_angle.cos();
        let ts = tank.turret_angle.sin();

        let style = tank.tank_model.visual_style();
        let (vhx, vhy) = if tank.tank_model == TankModelId::DeWiesel1a2Tow {
            (hx - 9.0, hy - 6.5)
        } else {
            match style {
                TankVisualStyle::M48Patton | TankVisualStyle::M60Patton => (hx + 0.5, hy + 0.5),
                TankVisualStyle::M60TmSabra => (hx + 1.5, hy + 1.0),
                TankVisualStyle::Abrams => (hx + 3.0, hy + 2.2),
                TankVisualStyle::SovietEarly | TankVisualStyle::T72Series => (hx - 2.5, hy - 1.0),
                TankVisualStyle::T80U => (hx - 1.8, hy - 0.5),
                TankVisualStyle::T90MProryv => (hx - 1.5, hy + 0.5),
                TankVisualStyle::Leopard1 => (hx + 2.0, hy - 1.0),
                TankVisualStyle::Leopard2A4 | TankVisualStyle::Leopard2Arrow => (hx + 3.2, hy + 1.6),
                TankVisualStyle::Altay => (hx + 3.4, hy + 1.8),
                TankVisualStyle::CenturionVickers => (hx + 1.2, hy + 0.2),
                TankVisualStyle::Chieftain => (hx + 2.5, hy + 1.2),
                TankVisualStyle::Challenger => (hx + 3.2, hy + 2.0),
                TankVisualStyle::LightIfvTracked => (hx - 3.5, hy - 2.5),
                TankVisualStyle::LightIfvWheeled => (hx - 1.5, hy - 3.0),
            }
        };

        // 1. Soft grounded contact shadow
        self.fill_rot_rect(
            window,
            tank.x + 7.5,
            tank.y + 8.0,
            tank.hull_angle,
            -vhx - 2.5,
            -vhy - 2.0,
            vhx * 2.0 + 5.0,
            vhy * 2.0 + 4.0,
            0.0,
            hex_hsla(0x000000, 0.44),
        );

        // 2. Subtle frontal armor arc when tactical overlay enabled
        if show_overlay && tank.alive {
            let arc_col = palette.accent.opacity(if is_local { 0.34 } else { 0.20 });
            let r = vhx + 13.0;
            let mut pb = PathBuilder::stroke(px((1.8 * self.zoom).max(1.1)));
            let steps = 8;
            for i in 0..=steps {
                let t = -0.58 + (i as f32 / steps as f32) * 1.16;
                let a = tank.hull_angle + t;
                let p = self.w2s(tank.x + a.cos() * r, tank.y + a.sin() * r);
                if i == 0 {
                    pb.move_to(p);
                } else {
                    pb.line_to(p);
                }
            }
            if let Ok(path) = pb.build() {
                window.paint_path(path, arc_col);
            }
        }

        // 3. Running Gear: Steel Tracks (MBTs / Tracked IFVs) vs True 8x8 Off-Road Tires (Wheeled IFVs)
        if style == TankVisualStyle::LightIfvWheeled {
            self.draw_wheeled_8x8_chassis_25d(window, tank, &palette, vhx, vhy, hc, hs);
        } else {
            let track_w = if tank.tank_model == TankModelId::DeWiesel1a2Tow {
                6.2
            } else {
                9.2
            };
            {
                let mut tracks_pb = PathBuilder::fill();
                self.push_rot_rect_to_builder(&mut tracks_pb, tank.x, tank.y, hc, hs, -vhx - 1.5, -vhy, vhx * 2.0 + 3.0, track_w, 0.0);
                self.push_rot_rect_to_builder(&mut tracks_pb, tank.x, tank.y, hc, hs, -vhx - 1.5, vhy - track_w, vhx * 2.0 + 3.0, track_w, 0.0);
                if let Ok(path) = tracks_pb.build() {
                    window.paint_path(path, hex_hsla(0x13161b, 1.0));
                }
            }
            let ink = hex_hsla(0x0d1217, 0.96);
            self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 1.5, -vhy, vhx * 2.0 + 3.0, track_w, 0.0, 1.4, ink);
            self.stroke_rot_rect(window, tank.x, tank.y, tank.hull_angle, -vhx - 1.5, vhy - track_w, vhx * 2.0 + 3.0, track_w, 0.0, 1.4, ink);
            {
                let mut cleats_pb = PathBuilder::fill();
                let mut tx = -vhx + 2.0;
                while tx < vhx - 3.5 {
                    self.push_rot_rect_to_builder(&mut cleats_pb, tank.x, tank.y, hc, hs, tx, -vhy + 1.0, 3.6, track_w - 2.0, 0.0);
                    self.push_rot_rect_to_builder(&mut cleats_pb, tank.x, tank.y, hc, hs, tx, vhy - track_w + 1.0, 3.6, track_w - 2.0, 0.0);
                    tx += 7.5;
                }
                if let Ok(path) = cleats_pb.build() {
                    window.paint_path(path, hex_hsla(0x2a303a, 1.0));
                }
            }
            {
                let mut hub_pb = PathBuilder::fill();
                for &ex in &[-vhx - 1.5, vhx - 2.5] {
                    self.push_rot_rect_to_builder(&mut hub_pb, tank.x, tank.y, hc, hs, ex, -vhy + 1.2, 4.0, track_w - 2.4, 0.0);
                    self.push_rot_rect_to_builder(&mut hub_pb, tank.x, tank.y, hc, hs, ex, vhy - track_w + 1.2, 4.0, track_w - 2.4, 0.0);
                }
                if let Ok(path) = hub_pb.build() {
                    window.paint_path(path, hex_hsla(0x4b5563, 0.96));
                }
            }

            // Lower armored hull tub
            self.fill_rot_rect(
                window, tank.x, tank.y, tank.hull_angle,
                -vhx + 2.0, -vhy + 5.0, vhx * 2.0 - 4.0, vhy * 2.0 - 10.0,
                0.0, palette.hull_dark,
            );
        }

        // 4. Authentic Real-World Upper Hull Deck + Camo + Inked 2.5D Details (all 40 vehicles!)
        let hull_lift = -5.0;
        match tank.tank_model.nation() {
            Nation::Turkey | Nation::Russia => {
                self.draw_hull_tr_ru(window, tank, &palette, realistic_paint, vhx, vhy, hc, hs, hull_lift);
            }
            Nation::Usa | Nation::Germany => {
                self.draw_hull_us_de(window, tank, &palette, realistic_paint, vhx, vhy, hc, hs, hull_lift);
            }
            Nation::Uk => {
                self.draw_hull_uk(window, tank, &palette, realistic_paint, vhx, vhy, hc, hs, hull_lift);
            }
        }
        // Nitro exhaust flame jet behind hull when active!
        if tank.alive && tank.nitro_timer > 0.01 {
            self.fill_rot_rect(
                window,
                tank.x,
                tank.y,
                tank.hull_angle,
                -vhx - 16.0,
                -8.5,
                16.0,
                5.5,
                hull_lift + 1.0,
                hex_hsla(0x38bdf8, 0.85),
            );
            self.fill_rot_rect(
                window,
                tank.x,
                tank.y,
                tank.hull_angle,
                -vhx - 16.0,
                3.0,
                16.0,
                5.5,
                hull_lift + 1.0,
                hex_hsla(0x38bdf8, 0.85),
            );
            self.fill_rot_rect(
                window,
                tank.x,
                tank.y,
                tank.hull_angle,
                -vhx - 10.0,
                -7.2,
                10.0,
                3.0,
                hull_lift + 1.0,
                hex_hsla(0xe0f2fe, 0.95),
            );
            self.fill_rot_rect(
                window,
                tank.x,
                tank.y,
                tank.hull_angle,
                -vhx - 10.0,
                4.2,
                10.0,
                3.0,
                hull_lift + 1.0,
                hex_hsla(0xe0f2fe, 0.95),
            );
        }

        // Front tow shackles + subtle tactical orientation chevron + twin headlights
        if tank.alive {
            let mut hl_pb = PathBuilder::fill();
            self.push_rot_rect_to_builder(&mut hl_pb, tank.x, tank.y, hc, hs, vhx - 3.8, -vhy + 9.2, 2.8, 3.6, hull_lift);
            self.push_rot_rect_to_builder(&mut hl_pb, tank.x, tank.y, hc, hs, vhx - 3.8, vhy - 12.8, 2.8, 3.6, hull_lift);
            if let Ok(path) = hl_pb.build() {
                window.paint_path(path, hex_hsla(0xfef08a, 0.95));
            }
        }
        // Subtle front chevron (full brightness in 2v2, understated tactical stencil in 1v1/FFA)
        {
            let chev_col = if realistic_paint {
                palette.accent.opacity(0.65)
            } else {
                palette.accent
            };
            let mut chev = PathBuilder::stroke(px((1.8 * self.zoom).max(1.0)));
            chev.move_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, vhx - 9.5, -5.5, hull_lift));
            chev.line_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, vhx - 4.0, 0.0, hull_lift));
            chev.line_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, vhx - 9.5, 5.5, hull_lift));
            if let Ok(path) = chev.build() {
                window.paint_path(path, chev_col);
            }
        }

        // Flash overlay on hit / ricochet
        if tank.ricochet_flash > 0.01 {
            self.fill_rot_rect(
                window, tank.x, tank.y, tank.hull_angle,
                -vhx, -vhy, vhx * 2.0, vhy * 2.0, hull_lift,
                hex_hsla(0x22d3ee, (tank.ricochet_flash * 0.45).min(0.6)),
            );
        }
        if tank.hit_flash > 0.01 {
            self.fill_rot_rect(
                window, tank.x, tank.y, tank.hull_angle,
                -vhx, -vhy, vhx * 2.0, vhy * 2.0, hull_lift,
                hex_hsla(0xf87171, (tank.hit_flash * 0.55).min(0.65)),
            );
        }

        // 5. Elevated 2.5D Turret & Recoiling Gun Barrel (Blueprint-accurate Cold War MBT turrets!)
        let recoil_dist = tank.recoil * 10.0;
        let turret_lift = -11.5;

        // Cast turret ring collar shadow on hull + turret drop shadow + barrel shadow
        self.fill_circle_quad(window, tank.x, tank.y + hull_lift, spec.turret_radius + 1.2, hex_hsla(0x0a0e14, 0.45));
        self.fill_circle_quad(window, tank.x + 3.0, tank.y - 2.0, spec.turret_radius + 1.5, hex_hsla(0x000000, 0.36));
        self.fill_rot_rect(
            window, tank.x + 3.0, tank.y - 2.0, tank.turret_angle,
            8.0 - recoil_dist, -3.0, barrel_len - 6.0, 7.0,
            0.0, hex_hsla(0x000000, 0.35),
        );

        // Gun barrel + armored mantlet + thermal jacket clamp bands + bore evacuator + muzzle reference
        let barrel_half_w = match style {
            TankVisualStyle::SovietEarly | TankVisualStyle::T72Series | TankVisualStyle::T80U | TankVisualStyle::T90MProryv => 4.4,
            TankVisualStyle::Chieftain | TankVisualStyle::Challenger => 4.7,
            TankVisualStyle::Leopard1 | TankVisualStyle::CenturionVickers => 3.7,
            TankVisualStyle::M48Patton | TankVisualStyle::M60Patton => 4.0,
            TankVisualStyle::M60TmSabra | TankVisualStyle::Abrams | TankVisualStyle::Leopard2A4 | TankVisualStyle::Leopard2Arrow | TankVisualStyle::Altay => 4.3,
            TankVisualStyle::LightIfvTracked | TankVisualStyle::LightIfvWheeled => 2.4,
        };
        let ink = hex_hsla(0x0d1217, 0.96);
        // Armored gun mantlet shield
        self.fill_rot_rect(
            window, tank.x, tank.y, tank.turret_angle,
            13.0 - recoil_dist * 0.25, -(barrel_half_w + 3.4), 9.0, (barrel_half_w + 3.4) * 2.0,
            turret_lift, palette.hull_dark,
        );
        self.stroke_rot_rect(
            window, tank.x, tank.y, tank.turret_angle,
            13.0 - recoil_dist * 0.25, -(barrel_half_w + 3.4), 9.0, (barrel_half_w + 3.4) * 2.0,
            turret_lift, 1.5, ink,
        );
        self.fill_rot_rect(
            window, tank.x, tank.y, tank.turret_angle,
            10.0 - recoil_dist, -barrel_half_w, barrel_len - 10.0, barrel_half_w * 2.0,
            turret_lift, hex_hsla(0x1f252e, 1.0),
        );
        self.fill_rot_rect(
            window, tank.x, tank.y, tank.turret_angle,
            12.0 - recoil_dist, -barrel_half_w * 0.54, barrel_len - 14.0, barrel_half_w * 1.08,
            turret_lift, palette.hull_top.opacity(0.68),
        );
        self.stroke_rot_rect(
            window, tank.x, tank.y, tank.turret_angle,
            10.0 - recoil_dist, -barrel_half_w, barrel_len - 10.0, barrel_half_w * 2.0,
            turret_lift, 1.4, ink,
        );
        {
            let mut band_pb = PathBuilder::stroke(px((1.3 * self.zoom).max(0.8)));
            for &bx in &[19.0, 38.0, 44.0] {
                if bx < barrel_len - 7.0 {
                    band_pb.move_to(self.w2s_rot(tank.x, tank.y, tank.turret_angle, bx - recoil_dist, -barrel_half_w, turret_lift));
                    band_pb.line_to(self.w2s_rot(tank.x, tank.y, tank.turret_angle, bx - recoil_dist, barrel_half_w, turret_lift));
                }
            }
            if let Ok(path) = band_pb.build() {
                window.paint_path(path, ink);
            }
        }
        // Bore evacuator (fume extractor) — skipped on wheeled 8x8 IFV autocannons and Wiesel
        if style != TankVisualStyle::LightIfvWheeled && tank.tank_model != TankModelId::DeWiesel1a2Tow {
            let (evac_x, evac_len, evac_w) = match style {
                TankVisualStyle::SovietEarly | TankVisualStyle::T72Series | TankVisualStyle::T80U | TankVisualStyle::T90MProryv => (29.0, 11.5, 10.8),
                TankVisualStyle::Chieftain | TankVisualStyle::Challenger => (26.0, 12.8, 12.0),
                TankVisualStyle::Leopard1 | TankVisualStyle::CenturionVickers => (24.5, 10.5, 9.6),
                TankVisualStyle::Leopard2Arrow | TankVisualStyle::Altay => (28.5, 11.8, 11.2),
                TankVisualStyle::LightIfvTracked => (20.0, 6.5, 6.0),
                _ => (25.5, 11.2, 10.8),
            };
            self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, evac_x - recoil_dist, -evac_w * 0.5, evac_len, evac_w, turret_lift, palette.hull_dark);
            self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, evac_x - recoil_dist, -evac_w * 0.5, evac_len, evac_w, turret_lift, 1.5, ink);
        }
        // Muzzle reference sensor / perforated autocannon brake + tip
        self.fill_rot_rect(window, tank.x, tank.y, tank.turret_angle, barrel_len - 6.0 - recoil_dist, -barrel_half_w - 0.7, 7.0, barrel_half_w * 2.0 + 1.4, turret_lift, hex_hsla(0x11161d, 1.0));
        self.stroke_rot_rect(window, tank.x, tank.y, tank.turret_angle, barrel_len - 6.0 - recoil_dist, -barrel_half_w - 0.7, 7.0, barrel_half_w * 2.0 + 1.4, turret_lift, 1.3, ink);

        // Authentic Turrets per nation (all 40 vehicles!)
        match tank.tank_model.nation() {
            Nation::Turkey | Nation::Russia => {
                self.draw_turret_tr_ru(window, tank, &palette, realistic_paint, tc, ts, turret_lift);
            }
            Nation::Usa | Nation::Germany => {
                self.draw_turret_us_de(window, tank, &palette, realistic_paint, tc, ts, turret_lift);
            }
            Nation::Uk => {
                self.draw_turret_uk(window, tank, &palette, realistic_paint, tc, ts, turret_lift);
            }
        }
    }

    fn draw_shell(&self, window: &mut Window, shell: &ShellSnapshot) {
        // APFSDS (Sabot) Fin-Stabilized Penetrator Dart!
        let is_bounced = shell.bounces > 0;
        let angle = shell.vy.atan2(shell.vx);
        let c = angle.cos();
        let s = angle.sin();

        let (glow_col, core_col, dart_col, fin_col) = match shell.special {
            SpecialShellKind::HighPen => (
                hex_hsla(0xf59e0b, 0.45),
                hex_hsla(0xfef08a, 1.0),
                hex_hsla(0xfde047, 1.0),
                hex_hsla(0xd97706, 1.0),
            ),
            SpecialShellKind::Ricochet5 => (
                hex_hsla(0x06b6d4, 0.46),
                hex_hsla(0x67e8f9, 1.0),
                hex_hsla(0xcffafe, 1.0),
                hex_hsla(0x0ea5e9, 1.0),
            ),
            SpecialShellKind::TripleShot => (
                hex_hsla(0xf43f5e, 0.46),
                hex_hsla(0xfda4af, 1.0),
                hex_hsla(0xffe4e6, 1.0),
                hex_hsla(0xe11d48, 1.0),
            ),
            SpecialShellKind::Normal if is_bounced => (
                hex_hsla(0x22d3ee, 0.34),
                hex_hsla(0x67e8f9, 0.92),
                hex_hsla(0xe0f2fe, 1.0),
                hex_hsla(0x38bdf8, 0.95),
            ),
            SpecialShellKind::Normal => (
                hex_hsla(0xfb923c, 0.36),
                hex_hsla(0xfde047, 0.95),
                hex_hsla(0xe2e8f0, 1.0),
                hex_hsla(0x94a3b8, 0.95),
            ),
        };

        // 1. High-velocity glowing tracer streak trailing behind the dart tail
        let dart_len = 22.0_f32;
        let tail_start_x = shell.x - c * (dart_len * 0.85);
        let tail_start_y = shell.y - s * (dart_len * 0.85);
        let streak_len = if is_bounced { 34.0 } else { 48.0 };
        let streak_end_x = tail_start_x - c * streak_len;
        let streak_end_y = tail_start_y - s * streak_len;

        self.stroke_line(
            window,
            self.w2s(streak_end_x, streak_end_y),
            self.w2s(tail_start_x, tail_start_y),
            if is_bounced { 4.2 } else { 5.0 },
            glow_col,
        );
        self.stroke_line(
            window,
            self.w2s(tail_start_x - c * (streak_len * 0.45), tail_start_y - s * (streak_len * 0.45)),
            self.w2s(tail_start_x, tail_start_y),
            2.2,
            core_col,
        );

        // 2. Swept rear stabilizing delta fins of the APFSDS dart
        let fin_pts = [
            self.w2s_rot(shell.x, shell.y, angle, -dart_len * 0.52, 0.0, 0.0),
            self.w2s_rot(shell.x, shell.y, angle, -dart_len, -5.2, 0.0),
            self.w2s_rot(shell.x, shell.y, angle, -dart_len * 0.88, 0.0, 0.0),
            self.w2s_rot(shell.x, shell.y, angle, -dart_len, 5.2, 0.0),
        ];
        self.fill_poly(window, &fin_pts, fin_col);
        self.stroke_poly(window, &fin_pts, 0.9, hex_hsla(0x0f172a, 0.75));

        // 3. Needle-sharp tungsten penetrator dart body (pointed nose cone + slender rod)
        let dart_pts = [
            self.w2s_rot(shell.x, shell.y, angle, 5.5, 0.0, 0.0), // sharp nose tip
            self.w2s_rot(shell.x, shell.y, angle, -2.0, -1.7, 0.0),
            self.w2s_rot(shell.x, shell.y, angle, -dart_len * 0.92, -1.4, 0.0),
            self.w2s_rot(shell.x, shell.y, angle, -dart_len * 0.92, 1.4, 0.0),
            self.w2s_rot(shell.x, shell.y, angle, -2.0, 1.7, 0.0),
        ];
        self.fill_poly(window, &dart_pts, dart_col);
        self.stroke_poly(window, &dart_pts, 0.9, hex_hsla(0x0f172a, 0.7));

        // 4. Hot glowing tracer igniter dot at rear base of dart
        self.fill_circle_quad(window, tail_start_x, tail_start_y, 2.6, core_col);
        self.fill_circle_quad(window, tail_start_x, tail_start_y, 1.4, hex_hsla(0xffffff, 1.0));
    }

    fn draw_atgm(
        &self,
        window: &mut Window,
        atgm: &AtgmSnapshot,
        tanks: &[TankSnapshot],
        time: f32,
    ) {
        let angle = atgm.angle;
        let c = angle.cos();
        let s = angle.sin();

        // 1. Guidance link visualization while guided == true
        if atgm.guided {
            if let Some(owner) = tanks.iter().find(|t| t.id == atgm.owner_id && t.alive) {
                match atgm.guidance {
                    GuidanceKind::WireGuided => {
                        // Thin translucent control wire from launcher tank to missile tail
                        let tail_x = atgm.x - c * 14.0;
                        let tail_y = atgm.y - s * 14.0;
                        self.stroke_line(
                            window,
                            self.w2s(owner.x, owner.y - 10.0),
                            self.w2s(tail_x, tail_y),
                            1.15,
                            hex_hsla(0xe2e8f0, 0.36),
                        );
                    }
                    GuidanceKind::LaserGuided => {
                        // Very thin laser designator beam from tank toward player's aim point
                        self.stroke_line(
                            window,
                            self.w2s(owner.x, owner.y - 10.0),
                            self.w2s(atgm.aim_x, atgm.aim_y),
                            1.05,
                            hex_hsla(0xef4444, 0.34),
                        );
                        self.fill_circle_quad(
                            window,
                            atgm.aim_x,
                            atgm.aim_y,
                            3.2,
                            hex_hsla(0xef4444, 0.65),
                        );
                    }
                }
            }
        }

        if !self.is_visible_point(atgm.x, atgm.y, 120.0) {
            return;
        }

        // 2. Thin trailing smoke puffs behind rocket motor
        let flicker = 0.8 + 0.25 * (time * 38.0 + atgm.id as f32).sin();
        for i in 1..=5 {
            let dist = 16.0 + i as f32 * 10.5;
            let sx = atgm.x - c * dist;
            let sy = atgm.y - s * dist;
            let r = 2.6 + i as f32 * 1.4;
            let alpha = (0.34 - i as f32 * 0.055).max(0.05);
            self.fill_circle_quad(window, sx, sy, r, hex_hsla(0xcbd5e1, alpha));
        }

        // 3. Bright orange/white rocket exhaust flame
        let tail_x = atgm.x - c * 11.0;
        let tail_y = atgm.y - s * 11.0;
        let flame_len = 16.0 * flicker;
        self.stroke_line(
            window,
            self.w2s(tail_x - c * flame_len, tail_y - s * flame_len),
            self.w2s(tail_x, tail_y),
            6.0,
            hex_hsla(0xf97316, 0.62),
        );
        self.stroke_line(
            window,
            self.w2s(tail_x - c * (flame_len * 0.65), tail_y - s * (flame_len * 0.65)),
            self.w2s(tail_x, tail_y),
            3.2,
            hex_hsla(0xfef08a, 0.96),
        );
        self.fill_circle_quad(window, tail_x, tail_y, 3.2 * flicker, hex_hsla(0xffffff, 0.95));

        // 4. Swept missile cruciform fins + sleek warhead body
        let fins = [
            self.w2s_rot(atgm.x, atgm.y, angle, -4.0, 0.0, 0.0),
            self.w2s_rot(atgm.x, atgm.y, angle, -12.5, -5.8, 0.0),
            self.w2s_rot(atgm.x, atgm.y, angle, -10.0, 0.0, 0.0),
            self.w2s_rot(atgm.x, atgm.y, angle, -12.5, 5.8, 0.0),
        ];
        self.fill_poly(window, &fins, hex_hsla(0x94a3b8, 0.95));

        let body = [
            self.w2s_rot(atgm.x, atgm.y, angle, 9.0, 0.0, 0.0),
            self.w2s_rot(atgm.x, atgm.y, angle, 3.5, -2.5, 0.0),
            self.w2s_rot(atgm.x, atgm.y, angle, -11.0, -2.3, 0.0),
            self.w2s_rot(atgm.x, atgm.y, angle, -11.0, 2.3, 0.0),
            self.w2s_rot(atgm.x, atgm.y, angle, 3.5, 2.5, 0.0),
        ];
        let warhead_col = if atgm.guided {
            hex_hsla(0xf59e0b, 1.0)
        } else {
            hex_hsla(0x94a3b8, 1.0)
        };
        self.fill_poly(window, &body, warhead_col);
        self.stroke_poly(window, &body, 1.0, hex_hsla(0x0f172a, 0.85));
    }

    fn draw_supply_drop(
        &self,
        window: &mut Window,
        cx: &mut App,
        drop: &SupplyDropSnapshot,
        time: f32,
    ) {
        let accent = match drop.item {
            DropItemKind::HighPenShell => hex_hsla(0xfbbf24, 1.0),
            DropItemKind::RicochetShell => hex_hsla(0x22d3ee, 1.0),
            DropItemKind::TripleShot => hex_hsla(0xf43f5e, 1.0),
            DropItemKind::StealthMine => hex_hsla(0xf87171, 1.0),
            DropItemKind::Repair => hex_hsla(0x4ade80, 1.0),
            DropItemKind::Nitro => hex_hsla(0x38bdf8, 1.0),
        };
        let pulse = 0.5 + 0.5 * (time * 4.2 + drop.id as f32).sin();

        // Pulsing ground beacon ring
        self.stroke_circle_quad(
            window,
            drop.x,
            drop.y,
            24.0 + pulse * 6.0,
            2.0,
            accent.opacity(0.45 + pulse * 0.35),
        );
        // Contact shadow
        self.fill_circle_quad(window, drop.x + 3.0, drop.y + 4.0, 18.0, hex_hsla(0x000000, 0.42));
        // 2.5D military supply crate
        let s = 15.0;
        window.paint_quad(fill(
            self.rect_bounds(drop.x - s, drop.y - s, s * 2.0, s * 2.0),
            hex_hsla(0x1e293b, 0.96),
        ));
        window.paint_quad(fill(
            self.rect_bounds(drop.x - s, drop.y - s - 4.0, s * 2.0, s * 2.0),
            hex_hsla(0x334155, 0.98),
        ));
        window.paint_quad(quad(
            self.rect_bounds(drop.x - s, drop.y - s - 4.0, s * 2.0, s * 2.0),
            Corners::all(px(3.0)),
            transparent_black(),
            Edges::all(px((1.8 * self.zoom).max(1.0))),
            accent,
            BorderStyle::Solid,
        ));
        // Item short code on crate top
        paint_centered_pill_text(
            window,
            cx,
            drop.item.short_code().into(),
            self.w2s(drop.x, drop.y - 4.0),
            (10.0 * self.zoom).clamp(8.0, 12.0),
            accent,
            false,
        );
    }

    fn draw_stealth_mine(&self, window: &mut Window, mine: &MineSnapshot, time: f32) {
        let blink = 0.45 + 0.55 * (time * 6.0).sin().abs();
        let ring_col = if mine.armed {
            hex_hsla(0xf87171, 0.55 * blink)
        } else {
            hex_hsla(0xfbbf24, 0.50)
        };
        self.stroke_circle_quad(window, mine.x, mine.y, 16.0, 1.5, ring_col);
        self.fill_circle_quad(window, mine.x, mine.y, 7.5, hex_hsla(0x1f2937, 0.92));
        self.stroke_circle_quad(window, mine.x, mine.y, 7.5, 1.3, hex_hsla(0x94a3b8, 0.75));
        self.fill_circle_quad(
            window,
            mine.x,
            mine.y,
            2.8,
            if mine.armed {
                hex_hsla(0xef4444, blink)
            } else {
                hex_hsla(0xfbbf24, 0.9)
            },
        );
    }

    fn draw_drop_direction_arrows(
        &self,
        window: &mut Window,
        cx: &mut App,
        drops: &[SupplyDropSnapshot],
        time: f32,
    ) {
        let ox: f32 = self.bounds.origin.x.into();
        let oy: f32 = self.bounds.origin.y.into();
        let vw: f32 = self.bounds.size.width.into();
        let vh: f32 = self.bounds.size.height.into();
        let cx_screen = ox + vw * 0.5;
        let cy_screen = oy + vh * 0.5;
        let pad_x = (vw * 0.5 - 58.0).max(40.0);
        let pad_y = (vh * 0.5 - 64.0).max(40.0);
        let pulse = 0.65 + 0.35 * (time * 5.0).sin().abs();

        for drop in drops {
            let accent = match drop.item {
                DropItemKind::HighPenShell => hex_hsla(0xfbbf24, 1.0),
                DropItemKind::RicochetShell => hex_hsla(0x22d3ee, 1.0),
                DropItemKind::TripleShot => hex_hsla(0xf43f5e, 1.0),
                DropItemKind::StealthMine => hex_hsla(0xf87171, 1.0),
                DropItemKind::Repair => hex_hsla(0x4ade80, 1.0),
                DropItemKind::Nitro => hex_hsla(0x38bdf8, 1.0),
            };
            let sp = self.w2s(drop.x, drop.y);
            let sx: f32 = sp.x.into();
            let sy: f32 = sp.y.into();
            let dx = sx - cx_screen;
            let dy = sy - cy_screen;

            // If the crate is already comfortably visible on-screen, draw a gentle bounce pointer above it
            if dx.abs() < pad_x - 20.0 && dy.abs() < pad_y - 20.0 {
                let bob = (time * 6.0).sin() * 4.0;
                let ay = sy - 30.0 + bob;
                let tri = [
                    point(px(sx), px(ay + 9.0)),
                    point(px(sx - 7.0), px(ay)),
                    point(px(sx + 7.0), px(ay)),
                ];
                self.fill_poly(window, &tri, accent.opacity(pulse));
                continue;
            }

            // Off-screen: clamp arrow cleanly onto the viewport border pointing toward the crate!
            let angle = dy.atan2(dx);
            let ca = angle.cos();
            let sa = angle.sin();
            let tx = if ca.abs() > 1e-4 { pad_x / ca.abs() } else { f32::MAX };
            let ty = if sa.abs() > 1e-4 { pad_y / sa.abs() } else { f32::MAX };
            let t = tx.min(ty);
            let ax = cx_screen + ca * t;
            let ay = cy_screen + sa * t;

            // Draw crisp directional arrowhead triangle pointing outward toward the crate
            let tip = point(px(ax + ca * 14.0), px(ay + sa * 14.0));
            let left = point(
                px(ax - ca * 7.0 - sa * 9.5),
                px(ay - sa * 7.0 + ca * 9.5),
            );
            let right = point(
                px(ax - ca * 7.0 + sa * 9.5),
                px(ay - sa * 7.0 - ca * 9.5),
            );
            self.fill_poly(window, &[tip, left, right], accent.opacity(pulse));
            self.stroke_poly(window, &[tip, left, right], 1.5, hex_hsla(0x0f172a, 0.9));

            // Compact label + distance inside the arrow
            let dist_m = ((drop.x - self.cam_x).hypot(drop.y - self.cam_y) * 0.25).round() as i32;
            let label_pt = point(px(ax - ca * 26.0), px(ay - sa * 20.0));
            paint_centered_pill_text(
                window,
                cx,
                format!("{} {}m", drop.item.short_code(), dist_m).into(),
                label_pt,
                10.5,
                accent,
                true,
            );
        }
    }

    fn draw_aim_overlay(&self, window: &mut Window, preview: &ShotPreview) {
        match preview {
            ShotPreview::Tank {
                start,
                hit,
                bounce_dir,
                eval,
                ..
            } => {
                let (line_col, marker_col) = match eval.outcome {
                    ImpactOutcome::Penetration => {
                        (hex_hsla(0x4ade80, 0.56), hex_hsla(0x4ade80, 0.96))
                    }
                    ImpactOutcome::AutoRicochet | ImpactOutcome::Ricochet => {
                        (hex_hsla(0x22d3ee, 0.65), hex_hsla(0x22d3ee, 0.98))
                    }
                    ImpactOutcome::NonPen => (hex_hsla(0xf87171, 0.6), hex_hsla(0xf87171, 0.96)),
                };

                self.stroke_dashed_line(
                    window,
                    self.w2s(start.x, start.y),
                    self.w2s(hit.x, hit.y),
                    2.2,
                    8.0,
                    7.0,
                    line_col,
                );
                self.stroke_circle_quad(window, hit.x, hit.y, 7.5, 2.2, marker_col);

                if eval.bounces_off {
                    self.draw_bounce_arrow(window, hit.x, hit.y, bounce_dir.x, bounce_dir.y);
                }
            }
            ShotPreview::Obstacle {
                start,
                hit,
                wall_bounces,
                bounce_dir,
                ..
            } => {
                let line_col = if *wall_bounces {
                    hex_hsla(0x22d3ee, 0.48)
                } else {
                    hex_hsla(0x94a3b8, 0.36)
                };
                self.stroke_dashed_line(
                    window,
                    self.w2s(start.x, start.y),
                    self.w2s(hit.x, hit.y),
                    2.0,
                    8.0,
                    7.0,
                    line_col,
                );
                if *wall_bounces {
                    self.stroke_circle_quad(window, hit.x, hit.y, 6.5, 2.0, hex_hsla(0x22d3ee, 0.9));
                    self.draw_bounce_arrow(window, hit.x, hit.y, bounce_dir.x, bounce_dir.y);
                }
            }
            ShotPreview::None { start, end } => {
                self.stroke_dashed_line(
                    window,
                    self.w2s(start.x, start.y),
                    self.w2s(end.x, end.y),
                    1.8,
                    8.0,
                    8.0,
                    hex_hsla(0x94a3b8, 0.28),
                );
            }
        }
    }

    fn draw_bounce_arrow(&self, window: &mut Window, hx: f32, hy: f32, dx: f32, dy: f32) {
        let bx = hx + dx * 115.0;
        let by = hy + dy * 115.0;
        self.stroke_dashed_line(
            window,
            self.w2s(hx, hy),
            self.w2s(bx, by),
            2.3,
            6.0,
            5.0,
            hex_hsla(0x22d3ee, 0.88),
        );

        let ba = dy.atan2(dx);
        let arrow = [
            self.w2s(bx, by),
            self.w2s(bx - (ba - 0.45).cos() * 11.0, by - (ba - 0.45).sin() * 11.0),
            self.w2s(bx - (ba + 0.45).cos() * 11.0, by - (ba + 0.45).sin() * 11.0),
        ];
        self.fill_poly(window, &arrow, hex_hsla(0x22d3ee, 0.95));
    }

    fn draw_flashes_and_particles(&self, window: &mut Window, vfx: &VfxState) {
        // Expanding rings via GPU circular border quads (ZERO tessellation!)
        for f in &vfx.flashes {
            if !self.is_visible_point(f.x, f.y, f.max_r + 10.0) {
                continue;
            }
            let t = 1.0 - f.life / f.max_life;
            let r = lerp(f.r, f.max_r, t);
            let alpha = (1.0 - t).max(0.0);
            self.stroke_circle_quad(
                window,
                f.x,
                f.y,
                r,
                3.0 * (1.0 - t) + 1.0,
                f.color.opacity(alpha),
            );
        }

        // Batch sparks into 2 color-bucket PathBuilders (warm vs cyan/white) + GPU quads for smoke!
        let mut warm_sparks = PathBuilder::stroke(px((2.4 * self.zoom).max(1.2)));
        let mut has_warm = false;
        let mut cool_sparks = PathBuilder::stroke(px((2.2 * self.zoom).max(1.2)));
        let mut has_cool = false;

        for p in &vfx.particles {
            if !self.is_visible_point(p.x, p.y, p.r + 30.0) {
                continue;
            }
            let alpha = clamp(p.life / p.max_life, 0.0, 1.0);
            match p.kind {
                ParticleKind::Smoke => {
                    let col = p.color.opacity(p.color.a * alpha);
                    self.fill_circle_quad(window, p.x, p.y, p.r, col);
                }
                ParticleKind::Spark => {
                    let a = self.w2s(p.x, p.y);
                    let b = self.w2s(p.x - p.vx * 0.032, p.y - p.vy * 0.032);
                    // Hue < 0.35 => warm yellow/orange; otherwise cyan/white
                    if p.color.s > 0.15 && p.color.h < 0.35 {
                        warm_sparks.move_to(a);
                        warm_sparks.line_to(b);
                        has_warm = true;
                    } else {
                        cool_sparks.move_to(a);
                        cool_sparks.line_to(b);
                        has_cool = true;
                    }
                }
            }
        }

        if has_warm {
            if let Ok(path) = warm_sparks.build() {
                window.paint_path(path, hex_hsla(0xfde047, 0.92));
            }
        }
        if has_cool {
            if let Ok(path) = cool_sparks.build() {
                window.paint_path(path, hex_hsla(0x67e8f9, 0.94));
            }
        }
    }

    fn draw_floating_texts(&self, window: &mut Window, cx: &mut App, vfx: &VfxState) {
        for ft in &vfx.floating_texts {
            if !self.is_visible_point(ft.x, ft.y, 120.0) {
                continue;
            }
            let alpha = clamp(ft.life / (ft.max_life * 0.45), 0.0, 1.0);
            let pos = self.w2s(ft.x, ft.y);
            let font_size = (ft.size * self.zoom).clamp(11.0, 22.0);
            paint_centered_pill_text(
                window,
                cx,
                ft.text.clone(),
                pos,
                font_size,
                ft.color.opacity(alpha),
                true,
            );
        }
    }

    fn draw_cursor_reticle(
        &self,
        window: &mut Window,
        mx: f32,
        my: f32,
        preview: Option<&ShotPreview>,
    ) {
        let color = match preview {
            Some(ShotPreview::Tank { eval, .. }) => match eval.outcome {
                ImpactOutcome::Penetration => hex_hsla(0x4ade80, 0.95),
                ImpactOutcome::AutoRicochet | ImpactOutcome::Ricochet => hex_hsla(0x22d3ee, 0.95),
                ImpactOutcome::NonPen => hex_hsla(0xf87171, 0.95),
            },
            _ => hex_hsla(0xe2e8f0, 0.85),
        };

        self.stroke_circle_quad(window, mx, my, 11.0, 1.9, color);

        // Single batched stroke for all 4 crosshair ticks
        let mut pb = PathBuilder::stroke(px((1.9 * self.zoom).max(1.2)));
        pb.move_to(self.w2s(mx - 16.0, my));
        pb.line_to(self.w2s(mx - 7.0, my));
        pb.move_to(self.w2s(mx + 7.0, my));
        pb.line_to(self.w2s(mx + 16.0, my));
        pb.move_to(self.w2s(mx, my - 16.0));
        pb.line_to(self.w2s(mx, my - 7.0));
        pb.move_to(self.w2s(mx, my + 7.0));
        pb.line_to(self.w2s(mx, my + 16.0));
        if let Ok(path) = pb.build() {
            window.paint_path(path, color);
        }
    }
}

pub struct TankPalette {
    pub hull_dark: Hsla,
    pub hull_main: Hsla,
    pub hull_top: Hsla,
    pub turret: Hsla,
    pub accent: Hsla,
}

pub fn team_accent_color(team: Team) -> Hsla {
    match team {
        Team::Blue => hex_hsla(0x38bdf8, 1.0),
        Team::Red => hex_hsla(0xf87171, 1.0),
        Team::Free(slot) => match slot % 6 {
            0 => hex_hsla(0x38bdf8, 1.0),
            1 => hex_hsla(0xf87171, 1.0),
            2 => hex_hsla(0x4ade80, 1.0),
            3 => hex_hsla(0xfbbf24, 1.0),
            4 => hex_hsla(0xc084fc, 1.0),
            _ => hex_hsla(0x2dd4bf, 1.0),
        },
    }
}

/// Authentic real-world military paint schemes per tank matching the 40-vehicle reference sheet,
/// while keeping crisp team/player accent colors for HP bars, chevrons, and tactical readability.
pub fn realistic_tank_palette(model: TankModel, team: Team, alive: bool) -> TankPalette {
    if !alive {
        return tank_palette(team, false);
    }
    let accent = team_accent_color(team);
    let p = |dark: u32, main: u32, top: u32, turret: u32| TankPalette {
        hull_dark: hex_hsla(dark, 1.0),
        hull_main: hex_hsla(main, 1.0),
        hull_top: hex_hsla(top, 1.0),
        turret: hex_hsla(turret, 1.0),
        accent,
    };

    match model {
        // ================= TURKEY (TR) =================
        TankModel::TrM48A5T2 | TankModel::TrM60A3Tts | TankModel::TrM60Tm => {
            p(0x3f462c, 0x5d6442, 0x7b8459, 0x676f4a)
        }
        TankModel::TrLeopard1A3 | TankModel::TrLeopard2A4 => {
            p(0x2f3a27, 0x4b593f, 0x677958, 0x546347)
        }
        TankModel::TrAcv15Aic | TankModel::TrParsIv8x8 => {
            p(0x555337, 0x7a7752, 0x9b976b, 0x85825a)
        }
        TankModel::TrAltay => p(0x4a4930, 0x6c6b49, 0x8d8b63, 0x777551),

        // ================= RUSSIA (RU) =================
        TankModel::RuT55Am | TankModel::RuT72Ab | TankModel::RuT62M => {
            p(0x313e25, 0x4c5d3a, 0x677d50, 0x556842)
        }
        TankModel::RuBmp2m | TankModel::RuT72B3M | TankModel::RuBtr90 | TankModel::RuT90MProryv => {
            p(0x293724, 0x43573b, 0x5d7553, 0x4c6243)
        }
        TankModel::RuT80U => p(0x343f28, 0x526140, 0x6f8159, 0x5c6c48),

        // ================= USA (US) ====================
        TankModel::UsM48A5Patton | TankModel::UsM60A3Tts | TankModel::UsM60A1Aos => {
            p(0x3b4228, 0x59623e, 0x778255, 0x636c46)
        }
        // Iconic CARC Desert Sand Tan (Bradley + Abrams family!)
        TankModel::UsM3a3Bradley
        | TankModel::UsM1A1Sa
        | TankModel::UsM1A1Abrams
        | TankModel::UsM1A2Sepv3 => p(0x8a7550, 0xc4ab7d, 0xe0cb9f, 0xd1b88a),
        // US Forest Olive on Stryker M1134
        TankModel::UsStrykerM1134 => p(0x2e3b26, 0x495b3d, 0x647a55, 0x526645),

        // ================= GERMANY (DE) ================
        // Dark Tactical Slate-Charcoal NATO Grey-Green on Leopard 2A5
        TankModel::DeLeopard2A5 => p(0x2c3338, 0x485158, 0x647078, 0x525c64),
        TankModel::DeLeopard1A1
        | TankModel::DeLeopard1A5
        | TankModel::DeLeopard1A3
        | TankModel::DeMarder1a3
        | TankModel::DeLeopard2A4
        | TankModel::DeWiesel1a2Tow
        | TankModel::DeLeopard2A7Plus => p(0x353e2f, 0x525e49, 0x6f7e63, 0x5c6952),

        // ================= UK ==========================
        TankModel::UkCenturionMk10 => p(0x49492e, 0x6b6a46, 0x89885e, 0x76754f),
        TankModel::UkChieftainMk10 | TankModel::UkVickersMbtMk3 => {
            p(0x39422d, 0x586447, 0x74835f, 0x616e4f)
        }
        // Desert Sand Tan on FV510 Warrior & Challenger 1 (Op Granby)
        TankModel::UkFv510Warrior | TankModel::UkChallenger1 => {
            p(0x88734e, 0xc0a77a, 0xdcc69b, 0xcdb487)
        }
        // Olive-Tan on Challenger 2
        TankModel::UkChallenger2 => p(0x564f33, 0x7e754e, 0x9d9367, 0x8a8057),
        // Modern Matte Olive-Sage on Ajax
        TankModel::UkAjax => p(0x434e3c, 0x64725a, 0x829176, 0x6f7e64),
        // Dark Tactical Slate-Grey on Challenger 3
        TankModel::UkChallenger3 => p(0x2d333b, 0x4a525c, 0x67717e, 0x545d68),
    }
}

pub fn tank_palette(team: Team, alive: bool) -> TankPalette {
    if !alive {
        return TankPalette {
            hull_dark: hex_hsla(0x1c1f24, 1.0),
            hull_main: hex_hsla(0x272b31, 1.0),
            hull_top: hex_hsla(0x32373f, 1.0),
            turret: hex_hsla(0x252930, 1.0),
            accent: hex_hsla(0x52525b, 1.0),
        };
    }

    match team {
        Team::Blue => TankPalette {
            hull_dark: hex_hsla(0x16354a, 1.0),
            hull_main: hex_hsla(0x1f5373, 1.0),
            hull_top: hex_hsla(0x2c749e, 1.0),
            turret: hex_hsla(0x25648a, 1.0),
            accent: hex_hsla(0x38bdf8, 1.0),
        },
        Team::Red => TankPalette {
            hull_dark: hex_hsla(0x4a1c1c, 1.0),
            hull_main: hex_hsla(0x782626, 1.0),
            hull_top: hex_hsla(0x9e3333, 1.0),
            turret: hex_hsla(0x872a2a, 1.0),
            accent: hex_hsla(0xf87171, 1.0),
        },
        Team::Free(slot) => match slot % 6 {
            0 => tank_palette(Team::Blue, true),
            1 => tank_palette(Team::Red, true),
            2 => TankPalette {
                hull_dark: hex_hsla(0x144028, 1.0),
                hull_main: hex_hsla(0x1d663e, 1.0),
                hull_top: hex_hsla(0x298c56, 1.0),
                turret: hex_hsla(0x227848, 1.0),
                accent: hex_hsla(0x4ade80, 1.0),
            },
            3 => TankPalette {
                hull_dark: hex_hsla(0x4a3312, 1.0),
                hull_main: hex_hsla(0x7c5319, 1.0),
                hull_top: hex_hsla(0xa67022, 1.0),
                turret: hex_hsla(0x8f601d, 1.0),
                accent: hex_hsla(0xfbbf24, 1.0),
            },
            4 => TankPalette {
                hull_dark: hex_hsla(0x371d4d, 1.0),
                hull_main: hex_hsla(0x5b2d82, 1.0),
                hull_top: hex_hsla(0x7a3eb0, 1.0),
                turret: hex_hsla(0x693496, 1.0),
                accent: hex_hsla(0xc084fc, 1.0),
            },
            _ => TankPalette {
                hull_dark: hex_hsla(0x123e3b, 1.0),
                hull_main: hex_hsla(0x1a6660, 1.0),
                hull_top: hex_hsla(0x248b83, 1.0),
                turret: hex_hsla(0x1f7871, 1.0),
                accent: hex_hsla(0x2dd4bf, 1.0),
            },
        },
    }
}

pub fn hex_hsla(hex: u32, alpha: f32) -> Hsla {
    let r = ((hex >> 16) & 0xff) as f32 / 255.0;
    let g = ((hex >> 8) & 0xff) as f32 / 255.0;
    let b = (hex & 0xff) as f32 / 255.0;

    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) * 0.5;

    if (max - min).abs() < 1e-6 {
        return hsla(0.0, 0.0, l, alpha);
    }

    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let mut h = if (max - r).abs() < 1e-6 {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if (max - g).abs() < 1e-6 {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    h /= 6.0;
    hsla(h, s, l, alpha)
}

#[inline]
pub fn fill_screen_circle_quad(window: &mut Window, cx: f32, cy: f32, r: f32, color: Hsla) {
    if r <= 0.25 {
        return;
    }
    window.paint_quad(quad(
        Bounds::new(point(px(cx - r), px(cy - r)), size(px(r * 2.0), px(r * 2.0))),
        Corners::all(px(r)),
        color,
        Edges::all(px(0.0)),
        transparent_black(),
        BorderStyle::Solid,
    ));
}

#[inline]
pub fn stroke_screen_circle_quad(
    window: &mut Window,
    cx: f32,
    cy: f32,
    r: f32,
    width: f32,
    color: Hsla,
) {
    if r <= 0.4 {
        return;
    }
    window.paint_quad(quad(
        Bounds::new(point(px(cx - r), px(cy - r)), size(px(r * 2.0), px(r * 2.0))),
        Corners::all(px(r)),
        transparent_black(),
        Edges::all(px(width.max(1.0))),
        color,
        BorderStyle::Solid,
    ));
}

fn paint_centered_pill_text(
    window: &mut Window,
    cx: &mut App,
    text: SharedString,
    center: Point<Pixels>,
    font_size: f32,
    color: Hsla,
    draw_bg_pill: bool,
) {
    if text.is_empty() {
        return;
    }
    let mut ui_font = font("Segoe UI");
    ui_font.weight = FontWeight::EXTRA_BOLD;

    let run = TextRun {
        len: text.len(),
        font: ui_font,
        color,
        ..Default::default()
    };

    let fs = px(font_size);
    let line_height = px(font_size * 1.25);
    let line = window.text_system().shape_line(text, fs, &[run], None);

    let text_w: f32 = line.width.into();
    let cx_px: f32 = center.x.into();
    let cy_px: f32 = center.y.into();
    let origin = point(px(cx_px - text_w * 0.5), px(cy_px - font_size * 0.62));

    if draw_bg_pill {
        let pad_x = 5.0;
        let pad_y = 2.0;
        window.paint_quad(quad(
            Bounds::new(
                point(px(cx_px - text_w * 0.5 - pad_x), px(cy_px - font_size * 0.68 - pad_y)),
                size(px(text_w + pad_x * 2.0), px(font_size * 1.32 + pad_y * 2.0)),
            ),
            Corners::all(px(4.0)),
            hex_hsla(0x090d14, color.a * 0.72),
            Edges::all(px(0.0)),
            transparent_black(),
            BorderStyle::Solid,
        ));
    }

    let _ = line.paint(origin, line_height, TextAlign::Left, None, window, cx);
}
