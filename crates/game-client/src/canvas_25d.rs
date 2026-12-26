use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::f32::consts::TAU;
use std::rc::Rc;
use std::sync::Arc;

use game_core::ballistics::{ImpactOutcome, ShotPreview};
use game_core::config::{ArenaConfig, Obstacle, ObstacleKind, TANK_SPEC};
use game_core::math::{clamp, lerp};
use game_core::protocol::{
    CombatEvent, ShellSnapshot, TankSnapshot, Team, WorldSnapshot,
};
use gpui::{
    canvas, fill, font, hsla, point, px, quad, size, transparent_black, App, BorderStyle, Bounds,
    Corners, Edges, FontWeight, Hsla, IntoElement, PathBuilder, Pixels, Point, SharedString,
    Styled, TextAlign, TextRun, Window,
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
                    painter.draw_tank_25d(window, cx, tank, is_local, data.show_overlay);
                }
            }

            // 6. 2.5D Extruded Obstacles (depth-sorted by index, zero String clones!)
            let mut order: Vec<usize> = (0..data.arena.obstacles.len())
                .filter(|&i| {
                    let o = &data.arena.obstacles[i];
                    painter.is_visible_rect(o.x, o.y, o.w, o.h, 80.0)
                })
                .collect();
            order.sort_by(|&a, &b| {
                let oa = &data.arena.obstacles[a];
                let ob = &data.arena.obstacles[b];
                let da = (oa.x + oa.w * 0.5 - cam.cam_x).hypot(oa.y + oa.h * 0.5 - cam.cam_y);
                let db = (ob.x + ob.w * 0.5 - cam.cam_x).hypot(ob.y + ob.h * 0.5 - cam.cam_y);
                db.partial_cmp(&da).unwrap_or(std::cmp::Ordering::Equal)
            });
            for idx in order {
                painter.draw_obstacle_25d(window, &data.arena.obstacles[idx]);
            }

            // 7. Glowing AP Shells & Tracers
            for shell in &data.snapshot.shells {
                if painter.is_visible_point(shell.x, shell.y, 80.0) {
                    painter.draw_shell(window, shell);
                }
            }

            // 8. Expanding shock/ricochet rings (GPU quads) & batched spark/smoke particles
            painter.draw_flashes_and_particles(window, &vfx);

            // 9. World-space Floating Turkish Combat Callouts
            painter.draw_floating_texts(window, cx, &vfx);

            // 10. Dynamic Aim Reticle at mouse cursor
            if let Some((mx, my)) = data.mouse_world {
                painter.draw_cursor_reticle(window, mx, my, data.aim_preview.as_ref());
            }
        },
    )
    .size_full()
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
        let pts = [
            self.w2s_rot(cx, cy, angle, x0, y0, lift_y),
            self.w2s_rot(cx, cy, angle, x0 + w, y0, lift_y),
            self.w2s_rot(cx, cy, angle, x0 + w, y0 + h, lift_y),
            self.w2s_rot(cx, cy, angle, x0, y0 + h, lift_y),
        ];
        self.stroke_poly(window, &pts, stroke_w, color);
    }

    fn draw_arena_ground(&self, window: &mut Window, arena: &ArenaConfig) {
        let w = arena.world_width;
        let h = arena.world_height;

        // Industrial concrete slab + subtle lighter central fighting zone (GPU quads)
        window.paint_quad(fill(self.rect_bounds(0.0, 0.0, w, h), hex_hsla(0x1f252d, 1.0)));
        window.paint_quad(fill(
            self.rect_bounds(w * 0.14, h * 0.14, w * 0.72, h * 0.72),
            hex_hsla(0x262d36, 0.75),
        ));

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
                window.paint_path(path, hex_hsla(0x94a3b8, 0.075));
            }
        }

        // Center tactical line or FFA ring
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
            if !self.is_visible_rect(o.x, o.y, o.w, o.h, 80.0) {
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

    fn draw_obstacle_25d(&self, window: &mut Window, o: &Obstacle) {
        let cx = o.x + o.w * 0.5;
        let cy = o.y + o.h * 0.5;
        let parallax = (o.height / 30.0) * 0.045;
        let off_x = clamp((cx - self.cam_x) * parallax, -16.0, 16.0);
        let off_y = -o.height * 0.48 + clamp((cy - self.cam_y) * parallax, -14.0, 14.0);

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
            ObstacleKind::Concrete => (
                hex_hsla(0x525b66, 1.0),
                hex_hsla(0x2b313a, 1.0),
                hex_hsla(0x3d4550, 1.0),
                hex_hsla(0x74808f, 1.0),
            ),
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

    fn draw_tank_25d(
        &self,
        window: &mut Window,
        cx: &mut App,
        tank: &TankSnapshot,
        is_local: bool,
        show_overlay: bool,
    ) {
        let hx = TANK_SPEC.half_length;
        let hy = TANK_SPEC.half_width;
        let palette = tank_palette(tank.team, tank.alive);
        let hc = tank.hull_angle.cos();
        let hs = tank.hull_angle.sin();

        // 1. Ground Shadow
        self.fill_rot_rect(
            window,
            tank.x + 8.0,
            tank.y + 8.0,
            tank.hull_angle,
            -hx - 2.0,
            -hy - 2.0,
            hx * 2.0 + 4.0,
            hy * 2.0 + 4.0,
            0.0,
            hex_hsla(0x000000, 0.42),
        );

        // 2. Subtle frontal armor arc when overlay enabled
        if show_overlay && tank.alive {
            let arc_col = palette.accent.opacity(if is_local { 0.35 } else { 0.22 });
            let r = hx + 13.0;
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

        // 3. Lower Tracks (batched into 1 PathBuilder)
        {
            let mut tracks_pb = PathBuilder::fill();
            self.push_rot_rect_to_builder(&mut tracks_pb, tank.x, tank.y, hc, hs, -hx - 1.0, -hy, hx * 2.0 + 2.0, 10.0, 0.0);
            self.push_rot_rect_to_builder(&mut tracks_pb, tank.x, tank.y, hc, hs, -hx - 1.0, hy - 10.0, hx * 2.0 + 2.0, 10.0, 0.0);
            if let Ok(path) = tracks_pb.build() {
                window.paint_path(path, hex_hsla(0x14181f, 1.0));
            }
        }

        // Track cleats (all cleats batched into 1 PathBuilder!)
        {
            let mut cleats_pb = PathBuilder::fill();
            let mut tx = -hx + 3.0;
            while tx < hx - 4.0 {
                self.push_rot_rect_to_builder(&mut cleats_pb, tank.x, tank.y, hc, hs, tx, -hy + 1.0, 4.0, 8.0, 0.0);
                self.push_rot_rect_to_builder(&mut cleats_pb, tank.x, tank.y, hc, hs, tx, hy - 9.0, 4.0, 8.0, 0.0);
                tx += 9.0;
            }
            if let Ok(path) = cleats_pb.build() {
                window.paint_path(path, hex_hsla(0x2d3748, 1.0));
            }
        }

        // Lower hull base
        self.fill_rot_rect(
            window,
            tank.x,
            tank.y,
            tank.hull_angle,
            -hx + 2.0,
            -hy + 5.0,
            hx * 2.0 - 4.0,
            hy * 2.0 - 10.0,
            0.0,
            palette.hull_dark,
        );

        // 4. Upper 2.5D Extruded Hull Deck (lifted -5 world Y)
        let hull_lift = -5.0;
        self.fill_rot_rect(
            window,
            tank.x,
            tank.y,
            tank.hull_angle,
            -hx + 3.0,
            -hy + 6.0,
            hx * 2.0 - 6.0,
            hy * 2.0 - 12.0,
            hull_lift,
            palette.hull_main,
        );
        self.stroke_rot_rect(
            window,
            tank.x,
            tank.y,
            tank.hull_angle,
            -hx + 3.0,
            -hy + 6.0,
            hx * 2.0 - 6.0,
            hy * 2.0 - 12.0,
            hull_lift,
            2.0,
            hex_hsla(0x0f172a, 0.78),
        );

        // Sloped Front Glacis Plate
        let glacis = [
            self.w2s_rot(tank.x, tank.y, tank.hull_angle, hx - 15.0, -hy + 8.0, hull_lift),
            self.w2s_rot(tank.x, tank.y, tank.hull_angle, hx - 2.0, -hy + 10.0, hull_lift),
            self.w2s_rot(tank.x, tank.y, tank.hull_angle, hx - 2.0, hy - 10.0, hull_lift),
            self.w2s_rot(tank.x, tank.y, tank.hull_angle, hx - 15.0, hy - 8.0, hull_lift),
        ];
        self.fill_poly(window, &glacis, palette.hull_top);

        // Front armor chevron accent (1 single stroke path)
        {
            let mut chev = PathBuilder::stroke(px((2.2 * self.zoom).max(1.2)));
            chev.move_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, hx - 12.0, -8.0, hull_lift));
            chev.line_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, hx - 5.0, 0.0, hull_lift));
            chev.line_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, hx - 12.0, 8.0, hull_lift));
            if let Ok(path) = chev.build() {
                window.paint_path(path, palette.accent);
            }
        }

        // Headlights (batched into 1 PathBuilder)
        if tank.alive {
            let mut hl_pb = PathBuilder::fill();
            self.push_rot_rect_to_builder(&mut hl_pb, tank.x, tank.y, hc, hs, hx - 4.0, -hy + 10.0, 3.0, 4.0, hull_lift);
            self.push_rot_rect_to_builder(&mut hl_pb, tank.x, tank.y, hc, hs, hx - 4.0, hy - 14.0, 3.0, 4.0, hull_lift);
            if let Ok(path) = hl_pb.build() {
                window.paint_path(path, hex_hsla(0xfef08a, 1.0));
            }
        }

        // Rear engine deck grill (1 fill + 1 batched stroke)
        self.fill_rot_rect(
            window,
            tank.x,
            tank.y,
            tank.hull_angle,
            -hx + 6.0,
            -hy + 10.0,
            16.0,
            hy * 2.0 - 20.0,
            hull_lift,
            hex_hsla(0x0f172a, 0.65),
        );
        {
            let mut grill_pb = PathBuilder::stroke(px((1.4 * self.zoom).max(1.0)));
            let mut gy = -hy + 13.0;
            while gy <= hy - 13.0 {
                grill_pb.move_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, -hx + 8.0, gy, hull_lift));
                grill_pb.line_to(self.w2s_rot(tank.x, tank.y, tank.hull_angle, -hx + 20.0, gy, hull_lift));
                gy += 5.0;
            }
            if let Ok(path) = grill_pb.build() {
                window.paint_path(path, hex_hsla(0x94a3b8, 0.28));
            }
        }

        // Flash overlay on hit / ricochet
        if tank.ricochet_flash > 0.01 {
            self.fill_rot_rect(
                window,
                tank.x,
                tank.y,
                tank.hull_angle,
                -hx,
                -hy,
                hx * 2.0,
                hy * 2.0,
                hull_lift,
                hex_hsla(0x22d3ee, (tank.ricochet_flash * 0.45).min(0.6)),
            );
        }
        if tank.hit_flash > 0.01 {
            self.fill_rot_rect(
                window,
                tank.x,
                tank.y,
                tank.hull_angle,
                -hx,
                -hy,
                hx * 2.0,
                hy * 2.0,
                hull_lift,
                hex_hsla(0xf87171, (tank.hit_flash * 0.55).min(0.65)),
            );
        }

        // 5. Elevated 2.5D Turret & Recoiling Gun Barrel
        let recoil_dist = tank.recoil * 10.0;
        let turret_lift = -11.0;

        // Turret shadow (GPU quad circle + barrel shadow)
        self.fill_circle_quad(
            window,
            tank.x + 3.0,
            tank.y - 2.0,
            TANK_SPEC.turret_radius + 1.0,
            hex_hsla(0x000000, 0.35),
        );
        self.fill_rot_rect(
            window,
            tank.x + 3.0,
            tank.y - 2.0,
            tank.turret_angle,
            8.0 - recoil_dist,
            -3.0,
            TANK_SPEC.barrel_length - 6.0,
            7.0,
            0.0,
            hex_hsla(0x000000, 0.35),
        );

        // Gun barrel + highlight + muzzle brake
        self.fill_rot_rect(
            window,
            tank.x,
            tank.y,
            tank.turret_angle,
            10.0 - recoil_dist,
            -4.5,
            TANK_SPEC.barrel_length - 10.0,
            9.0,
            turret_lift,
            hex_hsla(0x1e293b, 1.0),
        );
        self.fill_rot_rect(
            window,
            tank.x,
            tank.y,
            tank.turret_angle,
            12.0 - recoil_dist,
            -2.5,
            TANK_SPEC.barrel_length - 14.0,
            5.0,
            turret_lift,
            hex_hsla(0x475569, 1.0),
        );
        self.fill_rot_rect(
            window,
            tank.x,
            tank.y,
            tank.turret_angle,
            TANK_SPEC.barrel_length - 7.0 - recoil_dist,
            -5.5,
            9.0,
            11.0,
            turret_lift,
            hex_hsla(0x0f172a, 1.0),
        );

        // Angular 7-point armored turret shell
        let turret_local: [(f32, f32); 7] = [
            (19.0, -9.0),
            (19.0, 9.0),
            (4.0, 16.0),
            (-17.0, 13.0),
            (-20.0, 0.0),
            (-17.0, -13.0),
            (4.0, -16.0),
        ];
        let turret_pts: [Point<Pixels>; 7] = [
            self.w2s_rot(tank.x, tank.y, tank.turret_angle, turret_local[0].0, turret_local[0].1, turret_lift),
            self.w2s_rot(tank.x, tank.y, tank.turret_angle, turret_local[1].0, turret_local[1].1, turret_lift),
            self.w2s_rot(tank.x, tank.y, tank.turret_angle, turret_local[2].0, turret_local[2].1, turret_lift),
            self.w2s_rot(tank.x, tank.y, tank.turret_angle, turret_local[3].0, turret_local[3].1, turret_lift),
            self.w2s_rot(tank.x, tank.y, tank.turret_angle, turret_local[4].0, turret_local[4].1, turret_lift),
            self.w2s_rot(tank.x, tank.y, tank.turret_angle, turret_local[5].0, turret_local[5].1, turret_lift),
            self.w2s_rot(tank.x, tank.y, tank.turret_angle, turret_local[6].0, turret_local[6].1, turret_lift),
        ];
        self.fill_poly(window, &turret_pts, palette.turret);
        self.stroke_poly(window, &turret_pts, 2.0, hex_hsla(0x0f172a, 0.85));

        // Top turret hatch & cupola via zero-tessellation GPU circular quads!
        let hatch_c = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -3.0, 0.0, turret_lift);
        fill_screen_circle_quad(
            window,
            hatch_c.x.into(),
            hatch_c.y.into(),
            9.0 * self.zoom,
            palette.hull_top,
        );
        let cup_c = self.w2s_rot(tank.x, tank.y, tank.turret_angle, -5.0, -4.0, turret_lift);
        stroke_screen_circle_quad(
            window,
            cup_c.x.into(),
            cup_c.y.into(),
            4.2 * self.zoom,
            (1.6 * self.zoom).max(1.0),
            palette.accent,
        );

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
                format!("{} (SEN)", tank.name).into()
            } else {
                tank.name.clone().into()
            };
            paint_centered_pill_text(
                window,
                cx,
                label,
                name_pos,
                (11.5 * self.zoom).clamp(9.0, 14.0),
                if is_local {
                    hex_hsla(0xf8fafc, 0.96)
                } else {
                    palette.accent
                },
                false,
            );
        }
    }

    fn draw_shell(&self, window: &mut Window, shell: &ShellSnapshot) {
        let is_bounced = shell.bounces > 0;
        let angle = shell.vy.atan2(shell.vx);
        let tail_len = if is_bounced { 40.0 } else { 52.0 };
        let mid_x = shell.x - angle.cos() * (tail_len * 0.45);
        let mid_y = shell.y - angle.sin() * (tail_len * 0.45);
        let tail_x = shell.x - angle.cos() * tail_len;
        let tail_y = shell.y - angle.sin() * tail_len;

        let (outer_col, inner_col) = if is_bounced {
            (hex_hsla(0x22d3ee, 0.42), hex_hsla(0x67e8f9, 0.96))
        } else {
            (hex_hsla(0xfb923c, 0.45), hex_hsla(0xfef08a, 0.98))
        };

        self.stroke_line(
            window,
            self.w2s(tail_x, tail_y),
            self.w2s(shell.x, shell.y),
            if is_bounced { 5.5 } else { 6.5 },
            outer_col,
        );
        self.stroke_line(
            window,
            self.w2s(mid_x, mid_y),
            self.w2s(shell.x, shell.y),
            if is_bounced { 3.2 } else { 4.0 },
            inner_col,
        );

        // Hot white AP tip via zero-tessellation GPU circular quad
        self.fill_circle_quad(
            window,
            shell.x,
            shell.y,
            if is_bounced { 3.4 } else { 4.0 },
            hex_hsla(0xffffff, 1.0),
        );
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
