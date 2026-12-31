use std::f32::consts::PI;

use game_core::ballistics::{
    compute_shell_penetration, evaluate_armor_impact_for, ImpactOutcome, ShotPreview,
};
use game_core::config::{SHELL_SPEC, TANK_SPEC};
use game_core::math::{angle_diff, clamp, rad_to_deg};
use game_core::protocol::{
    ActiveItemKind, ArmorFace, GameMode, GuidanceKind, MatchPhase, RoundSummary, SpecialShellKind,
    TankSnapshot, Team, Winner, WorldSnapshot,
};
use gpui::prelude::*;
use gpui::{
    canvas, div, point, px, rgb, Context, Hsla, IntoElement, MouseButton, PathBuilder, Pixels,
    Point, Window,
};

use crate::canvas_25d::{hex_hsla, stroke_screen_circle_quad, team_accent_color};
use crate::IronAngleApp;

pub fn render_hud_overlay(
    app: &IronAngleApp,
    snapshot: &WorldSnapshot,
    aim_preview: Option<&ShotPreview>,
    is_fullscreen: bool,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let local_id = app.local_player_id.as_deref();
    let local_tank = local_id
        .and_then(|id| snapshot.tanks.iter().find(|t| t.id == id))
        .or_else(|| snapshot.tanks.first());

    let spectated_tank = if snapshot.phase == MatchPhase::Playing
        && local_tank.map(|t| !t.alive).unwrap_or(false)
    {
        app.spectate_target_id
            .as_deref()
            .and_then(|id| snapshot.tanks.iter().find(|t| t.id == id && t.alive))
            .or_else(|| snapshot.tanks.iter().find(|t| t.alive))
    } else {
        None
    };

    let compass_tank = spectated_tank.or(local_tank);
    let nearest_enemy = compass_tank.and_then(|me| find_nearest_enemy(me, &snapshot.tanks));

    div()
        .absolute()
        .inset_0()
        .flex()
        .flex_col()
        .justify_between()
        .p(px(14.0))
        .child(render_top_hud(app, snapshot, local_tank, is_fullscreen, cx))
        .child(render_bottom_hud(
            app,
            compass_tank,
            local_tank,
            spectated_tank,
            nearest_enemy,
            aim_preview,
            cx,
        ))
        .when(snapshot.phase == MatchPhase::RoundOver, |this| {
            if let Some(summary) = &app.round_summary {
                this.child(render_round_over_modal(app, summary, local_tank, cx))
            } else {
                this
            }
        })
}

fn render_top_hud(
    app: &IronAngleApp,
    snapshot: &WorldSnapshot,
    local_tank: Option<&TankSnapshot>,
    is_fullscreen: bool,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    div()
        .w_full()
        .flex()
        .flex_row()
        .items_start()
        .justify_between()
        .gap(px(12.0))
        .child(match snapshot.mode {
            GameMode::OneVsOne => render_1v1_left_card(local_tank).into_any_element(),
            GameMode::TwoVsTwo => render_2v2_team_card(
                "MAVİ TAKIM",
                Team::Blue,
                &snapshot.tanks,
                local_tank,
                true,
            )
            .into_any_element(),
            GameMode::FreeForAll => render_1v1_left_card(local_tank).into_any_element(),
        })
        .child(render_center_scoreboard(app, snapshot, is_fullscreen, cx))
        .child(match snapshot.mode {
            GameMode::OneVsOne => {
                let opponent = local_tank
                    .and_then(|me| snapshot.tanks.iter().find(|t| t.id != me.id));
                render_1v1_right_card(opponent).into_any_element()
            }
            GameMode::TwoVsTwo => render_2v2_team_card(
                "KIRMIZI TAKIM",
                Team::Red,
                &snapshot.tanks,
                local_tank,
                true,
            )
            .into_any_element(),
            GameMode::FreeForAll => {
                render_ffa_leaderboard(snapshot, app.local_player_id.as_deref()).into_any_element()
            }
        })
}

fn render_1v1_left_card(local_tank: Option<&TankSnapshot>) -> impl IntoElement {
    let Some(tank) = local_tank else {
        return div().w(px(330.0));
    };
    let accent = team_accent_color(tank.team);
    let spec = tank.tank_model.spec();
    let hp_ratio = clamp(tank.hp as f32 / tank.max_hp.max(1) as f32, 0.0, 1.0);
    let reload_ratio = clamp(1.0 - tank.reload_timer / spec.reload_secs, 0.0, 1.0);
    let reload_ready = tank.reload_timer <= 0.02;

    panel_box()
        .w(px(315.0))
        .border_color(accent.opacity(0.36))
        .flex()
        .flex_col()
        .gap(px(7.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(badge_pill("SEN", accent))
                        .child(
                            div()
                                .text_size(px(13.0))
                                .font_weight(gpui::FontWeight::EXTRA_BOLD)
                                .text_color(rgb(0xf8fafc))
                                .child(tank.name.clone()),
                        )
                        .child(badge_pill(
                            tank.tank_model.short_label_tr(),
                            hex_hsla(0x94a3b8, 1.0),
                        )),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(gpui::FontWeight::EXTRA_BOLD)
                        .text_color(rgb(0xe2e8f0))
                        .child(format!("{} / {}", tank.hp.max(0), tank.max_hp)),
                ),
        )
        .child(progress_bar(hp_ratio, accent, 11.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(10.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(0x94a3b8))
                        .child("DOLUM"),
                )
                .child(div().flex_1().child(progress_bar(
                    reload_ratio,
                    if reload_ready {
                        hex_hsla(0x22c55e, 1.0)
                    } else {
                        hex_hsla(0xf59e0b, 1.0)
                    },
                    6.0,
                )))
                .child(
                    div()
                        .w(px(46.0))
                        .text_right()
                        .text_size(px(11.0))
                        .font_weight(gpui::FontWeight::EXTRA_BOLD)
                        .text_color(if reload_ready {
                            rgb(0x4ade80)
                        } else {
                            rgb(0xfbbf24)
                        })
                        .child(if reload_ready {
                            "HAZIR".to_string()
                        } else {
                            format!("{:.1}s", tank.reload_timer)
                        }),
                ),
        )
}

fn render_1v1_right_card(opponent: Option<&TankSnapshot>) -> impl IntoElement {
    let Some(tank) = opponent else {
        return div().w(px(330.0));
    };
    let accent = team_accent_color(tank.team);
    let hp_ratio = clamp(tank.hp as f32 / tank.max_hp.max(1) as f32, 0.0, 1.0);
    let state_text = if !tank.alive {
        "İMHA EDİLDİ".to_string()
    } else if tank.is_bot {
        tank.ai_state_label.clone()
    } else {
        "RAKİP OYUNCU".to_string()
    };

    panel_box()
        .w(px(315.0))
        .border_color(accent.opacity(0.36))
        .flex()
        .flex_col()
        .gap(px(7.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(gpui::FontWeight::EXTRA_BOLD)
                        .text_color(rgb(0xe2e8f0))
                        .child(format!("{} / {}", tank.hp.max(0), tank.max_hp)),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(badge_pill(
                            tank.tank_model.short_label_tr(),
                            hex_hsla(0x94a3b8, 1.0),
                        ))
                        .child(
                            div()
                                .text_size(px(13.0))
                                .font_weight(gpui::FontWeight::EXTRA_BOLD)
                                .text_color(rgb(0xf8fafc))
                                .child(tank.name.clone()),
                        )
                        .child(badge_pill(
                            if tank.is_bot { "BOT" } else { "RAKİP" },
                            accent,
                        )),
                ),
        )
        .child(progress_bar(hp_ratio, accent, 10.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(badge_pill(&state_text, hex_hsla(0xfbbf24, 1.0)))
                .child(
                    div()
                        .text_size(px(11.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(0x22d3ee))
                        .child(format!("Sektirdiği: {}", tank.stats.ricochets_deflected)),
                ),
        )
}

fn render_2v2_team_card(
    title: &str,
    team: Team,
    tanks: &[TankSnapshot],
    local_tank: Option<&TankSnapshot>,
    show_reload_if_member: bool,
) -> impl IntoElement {
    let accent = team_accent_color(team);
    let team_tanks: Vec<&TankSnapshot> = tanks.iter().filter(|t| t.team == team).collect();
    let local_in_team = local_tank.filter(|me| me.team == team);

    let mut card = panel_box()
        .w(px(300.0))
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(badge_pill(title, accent))
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(rgb(0x94a3b8))
                        .child(format!(
                            "Hayatta: {} / {}",
                            team_tanks.iter().filter(|t| t.alive).count(),
                            team_tanks.len()
                        )),
                ),
        );

    for tank in team_tanks {
        let is_me = local_tank.map(|l| l.id == tank.id).unwrap_or(false);
        let ratio = clamp(tank.hp as f32 / tank.max_hp.max(1) as f32, 0.0, 1.0);
        card = card.child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .justify_between()
                        .text_size(px(11.5))
                        .child(
                            div()
                                .font_weight(if is_me {
                                    gpui::FontWeight::EXTRA_BOLD
                                } else {
                                    gpui::FontWeight::SEMIBOLD
                                })
                                .text_color(if tank.alive {
                                    rgb(0xf8fafc)
                                } else {
                                    rgb(0x64748b)
                                })
                                .child(if is_me {
                                    format!("{} (SEN)", tank.name)
                                } else if tank.is_bot {
                                    format!("{} [BOT]", tank.name)
                                } else {
                                    tank.name.clone()
                                }),
                        )
                        .child(
                            div()
                                .text_color(rgb(0x94a3b8))
                                .child(if tank.alive {
                                    format!("{} HP", tank.hp.max(0))
                                } else {
                                    "İMHA".to_string()
                                }),
                        ),
                )
                .child(progress_bar(ratio, accent, 7.0)),
        );
    }

    if show_reload_if_member {
        if let Some(me) = local_in_team {
            let reload_ratio = clamp(1.0 - me.reload_timer / me.tank_model.spec().reload_secs, 0.0, 1.0);
            let ready = me.reload_timer <= 0.02;
            card = card.child(
                div()
                    .mt(px(2.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_size(px(10.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(0x94a3b8))
                            .child("DOLUM"),
                    )
                    .child(div().flex_1().child(progress_bar(
                        reload_ratio,
                        if ready {
                            hex_hsla(0x22c55e, 1.0)
                        } else {
                            hex_hsla(0xf59e0b, 1.0)
                        },
                        5.0,
                    )))
                    .child(
                        div()
                            .w(px(42.0))
                            .text_right()
                            .text_size(px(10.5))
                            .font_weight(gpui::FontWeight::EXTRA_BOLD)
                            .text_color(if ready {
                                rgb(0x4ade80)
                            } else {
                                rgb(0xfbbf24)
                            })
                            .child(if ready {
                                "HAZIR".to_string()
                            } else {
                                format!("{:.1}s", me.reload_timer)
                            }),
                    ),
            );
        }
    }

    card
}

fn render_ffa_leaderboard(
    snapshot: &WorldSnapshot,
    local_id: Option<&str>,
) -> impl IntoElement {
    let mut rows = snapshot.scoreboard.entries.clone();
    rows.sort_by(|a, b| {
        b.kills
            .cmp(&a.kills)
            .then_with(|| b.alive.cmp(&a.alive))
            .then_with(|| b.hp.cmp(&a.hp))
    });

    let mut card = panel_box()
        .w(px(300.0))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .text_size(px(10.0))
                .font_weight(gpui::FontWeight::EXTRA_BOLD)
                .text_color(rgb(0x94a3b8))
                .child("HERKES TEK SIRALAMA")
                .child("ÖLD / CAN"),
        );

    for (idx, entry) in rows.iter().take(6).enumerate() {
        let is_me = local_id == Some(entry.player_id.as_str());
        let accent = team_accent_color(entry.team);
        card = card.child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(4.0))
                .bg(if is_me {
                    hex_hsla(0x38bdf8, 0.16)
                } else {
                    hex_hsla(0x0f172a, 0.35)
                })
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .w(px(8.0))
                                .h(px(8.0))
                                .rounded(px(99.0))
                                .bg(accent),
                        )
                        .child(
                            div()
                                .text_size(px(11.5))
                                .font_weight(if is_me {
                                    gpui::FontWeight::EXTRA_BOLD
                                } else {
                                    gpui::FontWeight::MEDIUM
                                })
                                .text_color(if entry.alive {
                                    rgb(0xf1f5f9)
                                } else {
                                    rgb(0x64748b)
                                })
                                .child(format!("{}. {}", idx + 1, entry.name)),
                        ),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(if entry.alive {
                            rgb(0x22d3ee)
                        } else {
                            rgb(0x64748b)
                        })
                        .child(if entry.alive {
                            format!("{}  |  {}", entry.kills, entry.hp.max(0))
                        } else {
                            format!("{}  |  İMHA", entry.kills)
                        }),
                ),
        );
    }

    card
}

fn render_center_scoreboard(
    app: &IronAngleApp,
    snapshot: &WorldSnapshot,
    is_fullscreen: bool,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let alive_count = snapshot.tanks.iter().filter(|t| t.alive).count();
    let total_count = snapshot.tanks.len();

    panel_box()
        .px(px(16.0))
        .py(px(8.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(10.0))
                        .font_weight(gpui::FontWeight::EXTRA_BOLD)
                        .text_color(rgb(0x94a3b8))
                        .child({
                            let map_lbl = app
                                .arena
                                .as_ref()
                                .map(|a| a.map.label_tr().to_uppercase())
                                .unwrap_or_else(|| "ARENA".to_string());
                            format!(
                                "{}  ·  {}  ·  TUR {}",
                                map_lbl,
                                snapshot.mode.label_tr().to_uppercase(),
                                snapshot.round
                            )
                        }),
                )
                .child(
                    div()
                        .px(px(5.0))
                        .py(px(1.0))
                        .rounded(px(4.0))
                        .bg(hex_hsla(0x0f172a, 0.85))
                        .text_size(px(10.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(if app.fps_display >= 55 {
                            rgb(0x4ade80)
                        } else if app.fps_display >= 35 {
                            rgb(0xfbbf24)
                        } else {
                            rgb(0xf87171)
                        })
                        .child(format!("{} FPS", app.fps_display)),
                ),
        )
        .child(if snapshot.mode.is_team_mode() {
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .text_size(px(22.0))
                .font_weight(gpui::FontWeight::BLACK)
                .child(
                    div()
                        .text_color(rgb(0x38bdf8))
                        .child(snapshot.scoreboard.blue_score.to_string()),
                )
                .child(div().text_size(px(16.0)).text_color(rgb(0x64748b)).child(":"))
                .child(
                    div()
                        .text_color(rgb(0xf87171))
                        .child(snapshot.scoreboard.red_score.to_string()),
                )
                .into_any_element()
        } else {
            div()
                .text_size(px(16.0))
                .font_weight(gpui::FontWeight::EXTRA_BOLD)
                .text_color(rgb(0x22d3ee))
                .child(format!("HAYATTA: {} / {}", alive_count, total_count))
                .into_any_element()
        })
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .when(snapshot.drops_enabled, |this| {
                    let drop_active = !snapshot.drops.is_empty();
                    let secs = snapshot.next_drop_timer.ceil() as u32;
                    let label = if drop_active {
                        format!("📦 DROP SAHADA! ({}s)", secs)
                    } else {
                        format!("📦 DROP: {}s", secs)
                    };
                    this.child(
                        div()
                            .px(px(8.0))
                            .py(px(2.5))
                            .rounded(px(6.0))
                            .bg(if drop_active {
                                hex_hsla(0xf59e0b, 0.24)
                            } else {
                                hex_hsla(0xfbbf24, 0.12)
                            })
                            .border_1()
                            .border_color(if drop_active {
                                hex_hsla(0xfbbf24, 0.85)
                            } else {
                                hex_hsla(0xfbbf24, 0.42)
                            })
                            .text_size(px(10.5))
                            .font_weight(gpui::FontWeight::BLACK)
                            .text_color(rgb(0xfde68a))
                            .child(label),
                    )
                })
                .when_some(
                    app.local_player_id
                        .as_deref()
                        .and_then(|id| snapshot.tanks.iter().find(|t| t.id == id && t.alive)),
                    |this, me| {
                        this.when(me.loaded_special_shell != SpecialShellKind::Normal, |d| {
                            let (txt, col) = match me.loaded_special_shell {
                                SpecialShellKind::HighPen => ("⚡ 1x ÖZEL MERMİ (Yüksek Deliş)", hex_hsla(0xfbbf24, 1.0)),
                                SpecialShellKind::Ricochet5 => ("✦ 1x SEKEN MERMİ (5x Duvar)", hex_hsla(0x22d3ee, 1.0)),
                                SpecialShellKind::TripleShot => ("⚡ 1x 3'LÜ MERMİ (Üçlü Atış)", hex_hsla(0xf43f5e, 1.0)),
                                SpecialShellKind::Normal => ("", hex_hsla(0xffffff, 1.0)),
                            };
                            d.child(
                                div()
                                    .px(px(7.5))
                                    .py(px(2.5))
                                    .rounded(px(6.0))
                                    .bg(col.opacity(0.18))
                                    .border_1()
                                    .border_color(col.opacity(0.75))
                                    .text_size(px(10.0))
                                    .font_weight(gpui::FontWeight::BLACK)
                                    .text_color(col)
                                    .child(txt),
                            )
                        })
                        .when_some(me.active_item, |d, item| {
                            let (txt, col) = match item {
                                ActiveItemKind::StealthMine => ("💣 GİZLİ MAYIN [E]", hex_hsla(0xf87171, 1.0)),
                                ActiveItemKind::Nitro => ("🔥 NİTRO [E]", hex_hsla(0x38bdf8, 1.0)),
                            };
                            d.child(
                                div()
                                    .px(px(7.5))
                                    .py(px(2.5))
                                    .rounded(px(6.0))
                                    .bg(col.opacity(0.18))
                                    .border_1()
                                    .border_color(col.opacity(0.75))
                                    .text_size(px(10.0))
                                    .font_weight(gpui::FontWeight::BLACK)
                                    .text_color(col)
                                    .child(txt),
                            )
                        })
                        .when(me.nitro_timer > 0.05, |d| {
                            d.child(
                                div()
                                    .px(px(7.5))
                                    .py(px(2.5))
                                    .rounded(px(6.0))
                                    .bg(hex_hsla(0x38bdf8, 0.25))
                                    .border_1()
                                    .border_color(hex_hsla(0x67e8f9, 0.9))
                                    .text_size(px(10.0))
                                    .font_weight(gpui::FontWeight::BLACK)
                                    .text_color(rgb(0xbae6fd))
                                    .child(format!("🔥 NİTRO {:.1}s", me.nitro_timer)),
                            )
                        })
                    },
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(
                    mini_hud_button(
                        if app.profile.settings.muted {
                            "🔇"
                        } else {
                            "🔊"
                        },
                        !app.profile.settings.muted,
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            this.toggle_mute();
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    mini_hud_button(
                        if app.show_overlay {
                            "Katman (T): AÇIK"
                        } else {
                            "Katman (T): KAPALI"
                        },
                        app.show_overlay,
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            this.show_overlay = !this.show_overlay;
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    mini_hud_button(
                        if is_fullscreen {
                            "Pencere (F11)"
                        } else {
                            "Tam Ekran (F11)"
                        },
                        is_fullscreen,
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|_, _, window, cx| {
                            cx.stop_propagation();
                            window.toggle_fullscreen();
                            cx.notify();
                        }),
                    ),
                )
                .child(mini_hud_button("Lobiye Dön", false).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        cx.stop_propagation();
                        this.return_to_lobby();
                        cx.notify();
                    }),
                )),
        )
}

fn render_bottom_hud(
    app: &IronAngleApp,
    compass_tank: Option<&TankSnapshot>,
    local_tank: Option<&TankSnapshot>,
    spectated_tank: Option<&TankSnapshot>,
    nearest_enemy: Option<&TankSnapshot>,
    aim_preview: Option<&ShotPreview>,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    div()
        .w_full()
        .flex()
        .flex_row()
        .items_end()
        .justify_between()
        .gap(px(12.0))
        .child(render_armor_compass_widget(compass_tank, nearest_enemy))
        .child(render_bottom_center(
            app.show_overlay,
            aim_preview,
            local_tank,
            spectated_tank,
            cx,
        ))
        .child(render_telemetry_card(local_tank))
}

fn render_armor_compass_widget(
    local_tank: Option<&TankSnapshot>,
    nearest_enemy: Option<&TankSnapshot>,
) -> impl IntoElement {
    let (angle_text, angle_color, rel_hull, front_col, side_left_col, side_right_col, rear_col) =
        if let (Some(me), Some(enemy)) = (local_tank, nearest_enemy) {
            let angle_to_enemy = (enemy.y - me.y).atan2(enemy.x - me.x);
            let rel = angle_diff(angle_to_enemy, me.hull_angle);
            let abs_deg = rad_to_deg(rel).abs();

            let range = (enemy.x - me.x).hypot(enemy.y - me.y);
            let enemy_spec = enemy.tank_model.spec();
            let enemy_pen = compute_shell_penetration(enemy_spec.penetration, range, 0);

            let front_angle = abs_deg.min(90.0);
            let side_angle = (90.0 - abs_deg).abs();
            let rear_angle = (180.0 - abs_deg).max(0.0);

            let front_eval = evaluate_armor_impact_for(
                me.tank_model,
                ArmorFace::Front,
                front_angle,
                enemy_pen,
                enemy_spec.damage,
            );
            let side_eval = evaluate_armor_impact_for(
                me.tank_model,
                ArmorFace::Side,
                side_angle,
                enemy_pen,
                enemy_spec.damage,
            );
            let rear_eval = evaluate_armor_impact_for(
                me.tank_model,
                ArmorFace::Rear,
                rear_angle,
                enemy_pen,
                enemy_spec.damage,
            );

            let plate_color = |outcome: ImpactOutcome, exposed: bool| -> Hsla {
                if !exposed {
                    return hex_hsla(0x64748b, 0.45);
                }
                match outcome {
                    ImpactOutcome::AutoRicochet | ImpactOutcome::Ricochet => {
                        hex_hsla(0x22d3ee, 1.0)
                    }
                    ImpactOutcome::NonPen => hex_hsla(0xfbbf24, 1.0),
                    ImpactOutcome::Penetration => hex_hsla(0xf87171, 1.0),
                }
            };

            let front_exposed = abs_deg < 88.0;
            let rear_exposed = abs_deg > 92.0;
            let left_exposed = rel > 0.06 && abs_deg < 174.0;
            let right_exposed = rel < -0.06 && abs_deg < 174.0;

            let (status_txt, status_col) = if abs_deg >= 135.0 {
                (
                    format!("ARKA AÇIK! ({}°)", abs_deg.round() as i32),
                    hex_hsla(0xf87171, 1.0),
                )
            } else if abs_deg >= 60.0 {
                (
                    format!("YAN AÇIK! ({}°)", abs_deg.round() as i32),
                    hex_hsla(0xf87171, 1.0),
                )
            } else if front_eval.outcome != ImpactOutcome::Penetration
                && (28.0..=50.0).contains(&abs_deg)
            {
                (
                    format!("ELMAS AÇI ({}°)", abs_deg.round() as i32),
                    hex_hsla(0x22d3ee, 1.0),
                )
            } else if side_angle >= SHELL_SPEC.auto_ricochet_deg && abs_deg > 8.0 {
                (
                    format!("YAN SEKTİRME ({}°)", side_angle.round() as i32),
                    hex_hsla(0x22d3ee, 1.0),
                )
            } else {
                (
                    format!("DİK ÖN ({}°)", abs_deg.round() as i32),
                    hex_hsla(0xfbbf24, 1.0),
                )
            };

            (
                status_txt,
                status_col,
                rel,
                plate_color(front_eval.outcome, front_exposed),
                plate_color(side_eval.outcome, left_exposed),
                plate_color(side_eval.outcome, right_exposed),
                plate_color(rear_eval.outcome, rear_exposed),
            )
        } else {
            (
                "TEHDİT YOK".to_string(),
                hex_hsla(0x94a3b8, 1.0),
                0.0,
                hex_hsla(0x38bdf8, 0.6),
                hex_hsla(0x64748b, 0.45),
                hex_hsla(0x64748b, 0.45),
                hex_hsla(0x64748b, 0.45),
            )
        };

    panel_box()
        .w(px(174.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.0))
        .child(
            div()
                .text_size(px(10.0))
                .font_weight(gpui::FontWeight::EXTRA_BOLD)
                .text_color(rgb(0x94a3b8))
                .child("ZIRH AÇI RADARI"),
        )
        .child(
            div().w(px(136.0)).h(px(136.0)).child(
                canvas(
                    |bounds, _, _| bounds,
                    move |bounds, _, window, _| {
                        let ox: f32 = bounds.origin.x.into();
                        let oy: f32 = bounds.origin.y.into();
                        let w: f32 = bounds.size.width.into();
                        let h: f32 = bounds.size.height.into();
                        let cx = ox + w * 0.5;
                        let cy = oy + h * 0.5;

                        // Outer tactical ring (GPU circular quad)
                        stroke_screen_circle_quad(window, cx, cy, 58.0, 1.5, hex_hsla(0x94a3b8, 0.28));

                        // Sweet-spot diamond angle wedges (33..46 deg left & right of 12 o'clock)
                        paint_compass_wedge(window, cx, cy, 56.0, -46.0, -33.0, hex_hsla(0x22d3ee, 0.18));
                        paint_compass_wedge(window, cx, cy, 56.0, 33.0, 46.0, hex_hsla(0x22d3ee, 0.18));

                        // Incoming enemy threat arrow at 12 o'clock
                        let mut arrow = PathBuilder::fill();
                        arrow.move_to(point(px(cx), px(oy + 18.0)));
                        arrow.line_to(point(px(cx - 6.0), px(oy + 7.0)));
                        arrow.line_to(point(px(cx + 6.0), px(oy + 7.0)));
                        arrow.close();
                        if let Ok(path) = arrow.build() {
                            window.paint_path(path, hex_hsla(0xf87171, 1.0));
                        }

                        // Rotated tank hull schematic
                        let rot = -PI * 0.5 + rel_hull;
                        let tcx = cx;
                        let tcy = cy + 4.0;
                        let hl = 25.0;
                        let hw = 15.0;
                        let to_pt = |lx: f32, ly: f32| -> Point<Pixels> {
                            let c = rot.cos();
                            let s = rot.sin();
                            point(px(tcx + lx * c - ly * s), px(tcy + lx * s + ly * c))
                        };

                        // Hull fill
                        let mut hull = PathBuilder::fill();
                        hull.move_to(to_pt(-hl, -hw));
                        hull.line_to(to_pt(hl, -hw));
                        hull.line_to(to_pt(hl, hw));
                        hull.line_to(to_pt(-hl, hw));
                        hull.close();
                        if let Ok(path) = hull.build() {
                            window.paint_path(path, hex_hsla(0x1e293b, 1.0));
                        }

                        // 4 Color-coded armor plates
                        paint_screen_line(window, to_pt(hl, -hw), to_pt(hl, hw), 4.2, front_col);
                        paint_screen_line(window, to_pt(-hl, -hw), to_pt(-hl, hw), 4.2, rear_col);
                        paint_screen_line(window, to_pt(-hl, -hw), to_pt(hl, -hw), 4.2, side_left_col);
                        paint_screen_line(window, to_pt(-hl, hw), to_pt(hl, hw), 4.2, side_right_col);

                        // Nose triangle indicator
                        let mut nose = PathBuilder::fill();
                        nose.move_to(to_pt(hl - 3.0, 0.0));
                        nose.line_to(to_pt(hl - 10.0, -5.0));
                        nose.line_to(to_pt(hl - 10.0, 5.0));
                        nose.close();
                        if let Ok(path) = nose.build() {
                            window.paint_path(path, hex_hsla(0xe2e8f0, 1.0));
                        }
                    },
                )
                .size_full(),
            ),
        )
        .child(badge_pill(&angle_text, angle_color))
        .child({
            let spec = local_tank
                .map(|t| t.tank_model.spec())
                .unwrap_or(TANK_SPEC);
            let model_name = local_tank
                .map(|t| t.tank_model.short_label_tr())
                .unwrap_or(TANK_SPEC.name);
            div()
                .text_size(px(10.0))
                .text_color(rgb(0x94a3b8))
                .child(format!(
                    "{} · {}/{}/{}mm",
                    model_name,
                    spec.armor_front as i32,
                    spec.armor_side as i32,
                    spec.armor_rear as i32
                ))
        })
}

fn render_bottom_center(
    show_overlay: bool,
    aim_preview: Option<&ShotPreview>,
    local_tank: Option<&TankSnapshot>,
    spectated_tank: Option<&TankSnapshot>,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let mut col = div().flex().flex_col().items_center().gap(px(8.0));

    if let Some(spec) = spectated_tank {
        let accent = team_accent_color(spec.team);
        col = col.child(
            panel_box()
                .px(px(12.0))
                .py(px(7.0))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(
                    mini_hud_button("◀ Önceki", false).on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            this.cycle_spectate(-1);
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(2.0))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.0))
                                .child(badge_pill("İZLENİYOR", accent))
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(gpui::FontWeight::EXTRA_BOLD)
                                        .text_color(rgb(0xf8fafc))
                                        .child(format!("{} ({} HP)", spec.name, spec.hp.max(0))),
                                ),
                        )
                        .child(
                            div()
                                .text_size(px(10.0))
                                .text_color(rgb(0x94a3b8))
                                .child("Q / E · Ok Tuşları · Sol Tık ile kamera değiştir"),
                        ),
                )
                .child(
                    mini_hud_button("Sonraki ▶", false).on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            this.cycle_spectate(1);
                            cx.notify();
                        }),
                    ),
                ),
        );
    } else if show_overlay {
        if let Some(ShotPreview::Tank { eval, .. }) = aim_preview {
            let (verdict_txt, verdict_col) = match eval.outcome {
                ImpactOutcome::Penetration => (
                    if eval.is_crit {
                        "DELER (KRİTİK!)"
                    } else {
                        "DELER"
                    },
                    hex_hsla(0x4ade80, 1.0),
                ),
                ImpactOutcome::AutoRicochet => ("OTO-SEKER!", hex_hsla(0x22d3ee, 1.0)),
                ImpactOutcome::Ricochet => ("SEKER!", hex_hsla(0x22d3ee, 1.0)),
                ImpactOutcome::NonPen => ("DELMEZ", hex_hsla(0xf87171, 1.0)),
            };

            col = col.child(
                panel_box()
                    .px(px(12.0))
                    .py(px(5.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .text_size(px(12.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .child(
                        div()
                            .text_color(rgb(0xcbd5e1))
                            .child(eval.face.label_tr()),
                    )
                    .child(
                        div()
                            .text_color(rgb(0xf8fafc))
                            .child(format!("{}°", eval.impact_angle_deg.round() as i32)),
                    )
                    .child(
                        div()
                            .text_color(rgb(0x94a3b8))
                            .child(format!(
                                "{}mm vs {}mm",
                                eval.effective_armor.round() as i32,
                                eval.shell_pen.round() as i32
                            )),
                    )
                    .child(badge_pill(verdict_txt, verdict_col)),
            );
        }
    }

    // Dedicated TOW / ATGM (Sağ Tık) cooldown weapon bar for Light/IFV vehicles!
    if spectated_tank.is_none() {
        if let Some(me) = local_tank.filter(|t| t.alive) {
            if let Some(atgm) = me.tank_model.spec().atgm {
                let ready = me.atgm_cooldown <= 0.02;
                let ratio = clamp(1.0 - me.atgm_cooldown / atgm.reload_secs.max(0.1), 0.0, 1.0);
                let guidance_txt = match atgm.guidance {
                    GuidanceKind::WireGuided => "TELLİ",
                    GuidanceKind::LaserGuided => "LAZER",
                };
                let bar_col = if ready {
                    hex_hsla(0x22c55e, 1.0)
                } else {
                    hex_hsla(0xf59e0b, 1.0)
                };
                let border_col = if ready {
                    hex_hsla(0x4ade80, 0.85)
                } else {
                    hex_hsla(0xf59e0b, 0.45)
                };
                col = col.child(
                    panel_box()
                        .w(px(360.0))
                        .px(px(12.0))
                        .py(px(7.0))
                        .border_color(border_col)
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(9.0))
                        .child(badge_pill(
                            "TOW / ATGM (Sağ Tık)",
                            if ready {
                                hex_hsla(0x22c55e, 1.0)
                            } else {
                                hex_hsla(0xf59e0b, 1.0)
                            },
                        ))
                        .child(badge_pill(
                            guidance_txt,
                            match atgm.guidance {
                                GuidanceKind::WireGuided => hex_hsla(0x38bdf8, 1.0),
                                GuidanceKind::LaserGuided => hex_hsla(0xf43f5e, 1.0),
                            },
                        ))
                        .child(div().flex_1().child(progress_bar(ratio, bar_col, 7.0)))
                        .child(
                            div()
                                .w(px(52.0))
                                .text_right()
                                .text_size(px(11.5))
                                .font_weight(gpui::FontWeight::BLACK)
                                .text_color(if ready {
                                    rgb(0x4ade80)
                                } else {
                                    rgb(0xfbbf24)
                                })
                                .child(if ready {
                                    "HAZIR!".to_string()
                                } else {
                                    format!("{:.1}s", me.atgm_cooldown)
                                }),
                        ),
                );
            }
        }
    }

    let has_atgm = local_tank
        .map(|t| t.tank_model.spec().atgm.is_some())
        .unwrap_or(false);

    col.child(
        panel_box()
            .px(px(12.0))
            .py(px(6.0))
            .text_size(px(11.0))
            .text_color(rgb(0x94a3b8))
            .child(if spectated_tank.is_some() {
                "Q / E · ◀ / ▶ · Sol Tık Kamera Değiştir · F11 Tam Ekran · ESC Lobi"
            } else if has_atgm {
                "WASD Hareket · Sol Tık Otomatik Top · Sağ Tık ATGM/TOW (Fare Takipli) · T Katman · F11 Tam Ekran"
            } else {
                "WASD Hareket · Fare Nişan · Sol Tık/Boşluk Ateş · T Katman · F11 Tam Ekran · R Yeni Tur"
            }),
    )
}

fn render_telemetry_card(local_tank: Option<&TankSnapshot>) -> impl IntoElement {
    let stats = local_tank.map(|t| &t.stats);
    let bounced = stats.map(|s| s.ricochets_deflected).unwrap_or(0);
    let blocked = stats.map(|s| s.damage_blocked).unwrap_or(0);
    let pens = stats.map(|s| s.pens).unwrap_or(0);
    let fired = stats.map(|s| s.shots_fired).unwrap_or(0);
    let kills = stats.map(|s| s.kills).unwrap_or(0);
    let dealt = stats.map(|s| s.damage_dealt).unwrap_or(0);

    panel_box()
        .w(px(214.0))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .text_size(px(10.0))
                .font_weight(gpui::FontWeight::EXTRA_BOLD)
                .text_color(rgb(0x94a3b8))
                .mb(px(2.0))
                .child("BALİSTİK TELEMETRİ"),
        )
        .child(tele_row("Sektirdiğin", &bounced.to_string(), rgb(0x22d3ee)))
        .child(tele_row("Engellenen Hasar", &blocked.to_string(), rgb(0x38bdf8)))
        .child(tele_row("İsabet / Atış", &format!("{pens} / {fired}"), rgb(0x4ade80)))
        .child(tele_row("Verilen Hasar", &dealt.to_string(), rgb(0xfbbf24)))
        .child(tele_row("İmha", &kills.to_string(), rgb(0xf87171)))
}

fn render_round_over_modal(
    app: &IronAngleApp,
    summary: &RoundSummary,
    local_tank: Option<&TankSnapshot>,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let my_team = local_tank.map(|t| t.team);
    let my_id = app.local_player_id.as_deref();

    let (title, title_col, desc) = match &summary.winner {
        Winner::Draw => (
            "BERABERE".to_string(),
            rgb(0xe2e8f0),
            "İki taraf da aynı anda imha oldu. Bir sonraki turda açını 38° civarında kilitle!"
                .to_string(),
        ),
        Winner::Team { team } => {
            let won = my_team == Some(*team);
            let label = if won {
                "ZAFER!".to_string()
            } else {
                format!("{} KAZANDI", team.label_tr().to_uppercase())
            };
            let col = if won {
                rgb(0x38bdf8)
            } else {
                rgb(0xf87171)
            };
            let d = if won {
                let b = local_tank.map(|t| t.stats.ricochets_deflected).unwrap_or(0);
                let blk = local_tank.map(|t| t.stats.damage_blocked).unwrap_or(0);
                format!("Harika zırh açısı! {b} mermi sektirdin ve {blk} hasar engelledin.")
            } else {
                "İpucu: Ateş ettikten sonra gövdeni 35°–42° elmas açısına çevir veya siper köşesinden sidescrape yap!".to_string()
            };
            (label, col, d)
        }
        Winner::Player { player_id, name } => {
            let won = my_id == Some(player_id.as_str());
            let label = if won {
                "ZAFER!".to_string()
            } else {
                format!("{} KAZANDI!", name.to_uppercase())
            };
            let col = if won {
                rgb(0x38bdf8)
            } else {
                rgb(0xfbbf24)
            };
            let d = if won {
                "Arenada ayakta kalan son tank sensin! Üstün balistik kontrol.".to_string()
            } else {
                format!("{name} turu kazandı. Yan zırhını 64° üstünde tutarak sektirmeyi dene!")
            };
            (label, col, d)
        }
    };

    let my_bounced = local_tank.map(|t| t.stats.ricochets_deflected).unwrap_or(0);
    let my_dealt = local_tank.map(|t| t.stats.damage_dealt).unwrap_or(0);
    let my_blocked = local_tank.map(|t| t.stats.damage_blocked).unwrap_or(0);

    div()
        .absolute()
        .inset_0()
        .bg(hex_hsla(0x080c12, 0.76))
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .w(px(520.0))
                .bg(hex_hsla(0x111822, 0.98))
                .border_1()
                .border_color(hex_hsla(0x94a3b8, 0.32))
                .rounded(px(16.0))
                .p(px(26.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(14.0))
                .child(badge_pill(
                    &format!("TUR {} SONUCU", summary.round),
                    hex_hsla(0x22d3ee, 1.0),
                ))
                .child(
                    div()
                        .text_size(px(30.0))
                        .font_weight(gpui::FontWeight::BLACK)
                        .text_color(title_col)
                        .child(title),
                )
                .child(
                    div()
                        .text_center()
                        .text_size(px(13.5))
                        .text_color(rgb(0xcbd5e1))
                        .child(desc),
                )
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .gap(px(10.0))
                        .child(stat_box("Sektirdiğin Mermi", &my_bounced.to_string(), rgb(0x22d3ee)))
                        .child(stat_box("Verdiğin Hasar", &my_dealt.to_string(), rgb(0x4ade80)))
                        .child(stat_box("Engellenen Hasar", &my_blocked.to_string(), rgb(0xfbbf24))),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(12.0))
                        .mt(px(6.0))
                        .child(
                            div()
                                .px(px(22.0))
                                .py(px(11.0))
                                .rounded(px(10.0))
                                .bg(rgb(0x0ea5e9))
                                .cursor_pointer()
                                .text_size(px(13.5))
                                .font_weight(gpui::FontWeight::BLACK)
                                .text_color(rgb(0x082f49))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        cx.stop_propagation();
                                        this.request_rematch();
                                        cx.notify();
                                    }),
                                )
                                .child("YENİ TUR (R)"),
                        )
                        .child(
                            div()
                                .px(px(20.0))
                                .py(px(11.0))
                                .rounded(px(10.0))
                                .bg(hex_hsla(0x1e293b, 0.95))
                                .border_1()
                                .border_color(hex_hsla(0x94a3b8, 0.35))
                                .cursor_pointer()
                                .text_size(px(13.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(rgb(0xe2e8f0))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        cx.stop_propagation();
                                        this.return_to_lobby();
                                        cx.notify();
                                    }),
                                )
                                .child("LOBİYE DÖN"),
                        ),
                ),
        )
}

fn find_nearest_enemy<'a>(
    me: &TankSnapshot,
    tanks: &'a [TankSnapshot],
) -> Option<&'a TankSnapshot> {
    tanks
        .iter()
        .filter(|t| t.alive && t.id != me.id && !me.team.is_ally_of(t.team))
        .min_by(|a, b| {
            let da = (a.x - me.x).hypot(a.y - me.y);
            let db = (b.x - me.x).hypot(b.y - me.y);
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        })
}

fn paint_compass_wedge(
    window: &mut Window,
    cx: f32,
    cy: f32,
    r: f32,
    start_deg: f32,
    end_deg: f32,
    color: Hsla,
) {
    let mut b = PathBuilder::fill();
    b.move_to(point(px(cx), px(cy)));
    let steps = 10;
    for i in 0..=steps {
        let deg = start_deg + (end_deg - start_deg) * (i as f32 / steps as f32);
        let rad = (-90.0 + deg).to_radians();
        b.line_to(point(px(cx + rad.cos() * r), px(cy + rad.sin() * r)));
    }
    b.close();
    if let Ok(path) = b.build() {
        window.paint_path(path, color);
    }
}

fn paint_screen_line(
    window: &mut Window,
    a: Point<Pixels>,
    b: Point<Pixels>,
    width: f32,
    color: Hsla,
) {
    let mut pb = PathBuilder::stroke(px(width));
    pb.move_to(a);
    pb.line_to(b);
    if let Ok(path) = pb.build() {
        window.paint_path(path, color);
    }
}

fn panel_box() -> gpui::Div {
    div()
        .bg(hex_hsla(0x0b111b, 0.90))
        .border_1()
        .border_color(hex_hsla(0x94a3b8, 0.26))
        .rounded(px(12.0))
        .px(px(13.0))
        .py(px(10.0))
}

fn badge_pill(label: &str, color: Hsla) -> gpui::Div {
    div()
        .px(px(7.0))
        .py(px(2.0))
        .rounded(px(6.0))
        .bg(color.opacity(0.16))
        .border_1()
        .border_color(color.opacity(0.48))
        .text_size(px(10.0))
        .font_weight(gpui::FontWeight::EXTRA_BOLD)
        .text_color(color)
        .child(label.to_string())
}

fn progress_bar(ratio: f32, color: Hsla, height: f32) -> gpui::Div {
    let pct = clamp(ratio, 0.0, 1.0) * 100.0;
    div()
        .w_full()
        .h(px(height))
        .rounded(px(99.0))
        .bg(hex_hsla(0x020617, 0.72))
        .border_1()
        .border_color(hex_hsla(0x94a3b8, 0.16))
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(gpui::relative(pct / 100.0))
                .rounded(px(99.0))
                .bg(color),
        )
}

fn mini_hud_button(label: &str, active: bool) -> gpui::Div {
    div()
        .px(px(8.0))
        .py(px(3.0))
        .rounded(px(5.0))
        .cursor_pointer()
        .bg(if active {
            hex_hsla(0x38bdf8, 0.20)
        } else {
            hex_hsla(0x1e293b, 0.90)
        })
        .border_1()
        .border_color(if active {
            hex_hsla(0x38bdf8, 0.55)
        } else {
            hex_hsla(0x94a3b8, 0.30)
        })
        .text_size(px(10.5))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(if active {
            rgb(0xbae6fd)
        } else {
            rgb(0xe2e8f0)
        })
        .child(label.to_string())
}

fn tele_row(label: &str, val: &str, val_color: gpui::Rgba) -> gpui::Div {
    div()
        .flex()
        .flex_row()
        .justify_between()
        .items_center()
        .py(px(2.0))
        .text_size(px(11.5))
        .child(div().text_color(rgb(0x94a3b8)).child(label.to_string()))
        .child(
            div()
                .font_weight(gpui::FontWeight::EXTRA_BOLD)
                .text_color(val_color)
                .child(val.to_string()),
        )
}

fn stat_box(label: &str, val: &str, val_color: gpui::Rgba) -> gpui::Div {
    div()
        .flex_1()
        .bg(hex_hsla(0x0f172a, 0.85))
        .border_1()
        .border_color(hex_hsla(0x94a3b8, 0.22))
        .rounded(px(8.0))
        .p(px(10.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(3.0))
        .child(
            div()
                .text_size(px(21.0))
                .font_weight(gpui::FontWeight::BLACK)
                .text_color(val_color)
                .child(val.to_string()),
        )
        .child(
            div()
                .text_size(px(10.5))
                .text_color(rgb(0x94a3b8))
                .child(label.to_string()),
        )
}
