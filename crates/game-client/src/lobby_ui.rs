use game_core::protocol::{
    ClientMessage, Difficulty, GameMode, GuidanceKind, LobbyState, MapId, Nation, TankClass,
    TankModel, Team,
};
use gpui::prelude::*;
use gpui::{div, px, rgb, Context, Hsla, IntoElement, MouseButton};

use crate::canvas_25d::{hex_hsla, team_accent_color};
use crate::net_client::TransportProtocol;
use crate::{ActiveTextField, BotPickerTarget, CopiedTarget, IronAngleApp};

#[path = "menu_tabs.rs"]
mod menu_tabs;
#[path = "squad_lobby.rs"]
mod squad_lobby;

pub fn render_main_menu(
    app: &IronAngleApp,
    is_fullscreen: bool,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    menu_tabs::render_tabbed_main_menu(app, is_fullscreen, cx)
}
pub fn render_lobby_waiting_room(
    app: &IronAngleApp,
    lobby: &LobbyState,
    is_fullscreen: bool,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    squad_lobby::render_squad_waiting_room(app, lobby, is_fullscreen, cx)
}
#[allow(dead_code)]
fn _legacy_render_lobby_waiting_room(
    app: &IronAngleApp,
    lobby: &LobbyState,
    is_fullscreen: bool,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let my_id = app.local_player_id.as_deref().unwrap_or("");
    let is_host = lobby.host_id == my_id;
    let me = lobby.players.iter().find(|p| p.id == my_id);
    let code_copied = app.is_copied_active(CopiedTarget::RoomCode);
    let addr_copied = app.is_copied_active(CopiedTarget::ShareAddr);
    let room_code_for_copy = lobby.room_code.clone();

    div()
        .size_full()
        .bg(rgb(0x070b11))
        .flex()
        .items_center()
        .justify_center()
        .p(px(18.0))
        .child(
            div()
                .w(px(880.0))
                .bg(hex_hsla(0x0e141f, 0.98))
                .border_1()
                .border_color(hex_hsla(0x38bdf8, 0.28))
                .rounded(px(18.0))
                .p(px(20.0))
                .flex()
                .flex_col()
                .gap(px(13.0))
                // Top Room Info Header
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_start()
                        .justify_between()
                        .gap(px(12.0))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(5.0))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(
                                            div()
                                                .text_size(px(11.0))
                                                .font_weight(gpui::FontWeight::EXTRA_BOLD)
                                                .text_color(rgb(0x94a3b8))
                                                .child("BEKLEME ODASI"),
                                        )
                                        .child(pill_badge(
                                            lobby.config.mode.label_tr(),
                                            hex_hsla(0x38bdf8, 1.0),
                                        )),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(10.0))
                                        .child(
                                            div()
                                                .text_size(px(25.0))
                                                .font_weight(gpui::FontWeight::BLACK)
                                                .text_color(rgb(0x22d3ee))
                                                .child(format!("ODA KODU: {}", lobby.room_code)),
                                        )
                                        .child(
                                            copy_action_btn(
                                                if code_copied {
                                                    "Kopyalandı ✓"
                                                } else {
                                                    "Kodu Kopyala"
                                                },
                                                code_copied,
                                            )
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |this, _, _, cx| {
                                                    this.copy_to_clipboard(
                                                        room_code_for_copy.clone(),
                                                        CopiedTarget::RoomCode,
                                                        cx,
                                                    );
                                                    cx.notify();
                                                }),
                                            ),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_end()
                                .gap(px(6.0))
                                .child(fullscreen_toggle_btn(is_fullscreen, cx))
                                .when_some(app.hosted_share_addr.clone(), |this, addr| {
                                    let addr_for_copy = addr.clone();
                                    this.child(
                                        div()
                                            .bg(hex_hsla(0x0f172a, 0.95))
                                            .border_1()
                                            .border_color(hex_hsla(0x22d3ee, 0.45))
                                            .rounded(px(10.0))
                                            .px(px(12.0))
                                            .py(px(8.0))
                                            .flex()
                                            .flex_col()
                                            .items_end()
                                            .gap(px(4.0))
                                            .child(
                                                div()
                                                    .text_size(px(10.0))
                                                    .font_weight(gpui::FontWeight::EXTRA_BOLD)
                                                    .text_color(rgb(0x94a3b8))
                                                    .child("ARKADAŞLARLA PAYLAŞ (UDP & TCP)"),
                                            )
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_row()
                                                    .items_center()
                                                    .gap(px(8.0))
                                                    .child(
                                                        div()
                                                            .text_size(px(14.5))
                                                            .font_weight(gpui::FontWeight::BLACK)
                                                            .text_color(rgb(0xf8fafc))
                                                            .child(addr),
                                                    )
                                                    .child(
                                                        copy_action_btn(
                                                            if addr_copied {
                                                                "Kopyalandı ✓"
                                                            } else {
                                                                "IP Kopyala"
                                                            },
                                                            addr_copied,
                                                        )
                                                        .on_mouse_down(
                                                            MouseButton::Left,
                                                            cx.listener(move |this, _, _, cx| {
                                                                this.copy_to_clipboard(
                                                                    addr_for_copy.clone(),
                                                                    CopiedTarget::ShareAddr,
                                                                    cx,
                                                                );
                                                                cx.notify();
                                                            }),
                                                        ),
                                                    ),
                                            )
                                            .when_some(app.hosted_local_port, |this, port| {
                                                this.child(
                                                    div()
                                                        .text_size(px(10.5))
                                                        .text_color(rgb(0x22d3ee))
                                                        .child(format!(
                                                            "Aktif Port (UDP & TCP): {port}"
                                                        )),
                                                )
                                            }),
                                    )
                                }),
                        ),
                )
                // Dedicated ODA AYARLARI Panel (Host editable / Guest read-only)
                .child(
                    div()
                        .bg(hex_hsla(0x0d121a, 0.92))
                        .border_1()
                        .border_color(hex_hsla(0x94a3b8, 0.2))
                        .rounded(px(10.0))
                        .p(px(12.0))
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(field_label("ODA AYARLARI"))
                                .child(
                                    div()
                                        .text_size(px(10.0))
                                        .text_color(rgb(0x64748b))
                                        .child(if is_host {
                                            "Oda sahibi ayarları canlı değiştirebilir"
                                        } else {
                                            "Ayarlar oda sahibi tarafından yönetilir"
                                        }),
                                ),
                        )
                        // Row 1: Dedicated 2x2 Map Cards
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .gap(px(8.0))
                                        .child(map_card(MapId::SteelArena, lobby.config.map == MapId::SteelArena, Some(lobby.config.clone()), is_host, cx))
                                        .child(map_card(MapId::TripleBridges, lobby.config.map == MapId::TripleBridges, Some(lobby.config.clone()), is_host, cx)),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .gap(px(8.0))
                                        .child(map_card(MapId::CitySquare, lobby.config.map == MapId::CitySquare, Some(lobby.config.clone()), is_host, cx))
                                        .child(map_card(MapId::DesertDunes, lobby.config.map == MapId::DesertDunes, Some(lobby.config.clone()), is_host, cx)),
                                ),
                        )
                        // Row 2: Mode + Bot Difficulty
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(10.0))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(6.0))
                                        .child(field_label("MOD:"))
                                        .child(lobby_mode_btn("1v1", GameMode::OneVsOne, lobby.config.mode, is_host, cx))
                                        .child(lobby_mode_btn("2v2", GameMode::TwoVsTwo, lobby.config.mode, is_host, cx))
                                        .child(lobby_mode_btn("Herkes Tek", GameMode::FreeForAll, lobby.config.mode, is_host, cx)),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(6.0))
                                        .child(field_label("BOT:"))
                                        .child(lobby_diff_btn("Kolay", Difficulty::Easy, lobby, is_host, cx))
                                        .child(lobby_diff_btn("Orta", Difficulty::Medium, lobby, is_host, cx))
                                        .child(lobby_diff_btn("Zor", Difficulty::Hard, lobby, is_host, cx)),
                                ),
                        )
                        // Row 3: Extensible Room Rules (Bot Fill, Fog of War, Friendly Fire)
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .child(field_label("KURALLAR:"))
                                .child({
                                    let mut next_cfg = lobby.config.clone();
                                    next_cfg.bot_fill = !next_cfg.bot_fill;
                                    let btn = rule_toggle_btn(
                                        if lobby.config.bot_fill {
                                            "Bot Doldur: AÇIK"
                                        } else {
                                            "Bot Doldur: KAPALI"
                                        },
                                        lobby.config.bot_fill,
                                        hex_hsla(0x22c55e, 1.0),
                                        is_host,
                                    );
                                    if is_host {
                                        btn.on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _, _, _| {
                                                this.net.send(ClientMessage::UpdateConfig {
                                                    config: next_cfg.clone(),
                                                });
                                            }),
                                        )
                                    } else {
                                        btn
                                    }
                                })
                                .child({
                                    let mut next_cfg = lobby.config.clone();
                                    next_cfg.friendly_fire = !next_cfg.friendly_fire;
                                    let btn = rule_toggle_btn(
                                        if lobby.config.friendly_fire {
                                            "Dost Ateşi: AÇIK"
                                        } else {
                                            "Dost Ateşi: KAPALI"
                                        },
                                        lobby.config.friendly_fire,
                                        hex_hsla(0xf59e0b, 1.0),
                                        is_host,
                                    );
                                    if is_host {
                                        btn.on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _, _, _| {
                                                this.net.send(ClientMessage::UpdateConfig {
                                                    config: next_cfg.clone(),
                                                });
                                            }),
                                        )
                                    } else {
                                        btn
                                    }
                                })
                                .child({
                                    let mut next_cfg = lobby.config.clone();
                                    next_cfg.drops_enabled = !next_cfg.drops_enabled;
                                    let btn = rule_toggle_btn(
                                        if lobby.config.drops_enabled {
                                            "Drop: AÇIK"
                                        } else {
                                            "Drop: KAPALI"
                                        },
                                        lobby.config.drops_enabled,
                                        hex_hsla(0x22d3ee, 1.0),
                                        is_host,
                                    );
                                    if is_host {
                                        btn.on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _, _, _| {
                                                this.net.send(ClientMessage::UpdateConfig {
                                                    config: next_cfg.clone(),
                                                });
                                            }),
                                        )
                                    } else {
                                        btn
                                    }
                                })
                                .when(lobby.config.drops_enabled, |this| {
                                    let mut next_cfg = lobby.config.clone();
                                    next_cfg.drop_interval_secs = match next_cfg.drop_interval_secs {
                                        0..=15 => 25,
                                        16..=25 => 35,
                                        26..=35 => 45,
                                        36..=45 => 60,
                                        _ => 15,
                                    };
                                    let btn = rule_toggle_btn(
                                        &format!("Drop: {}s", lobby.config.drop_interval_secs),
                                        true,
                                        hex_hsla(0xfbbf24, 1.0),
                                        is_host,
                                    );
                                    this.child(if is_host {
                                        btn.on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _, _, _| {
                                                this.net.send(ClientMessage::UpdateConfig {
                                                    config: next_cfg.clone(),
                                                });
                                            }),
                                        )
                                    } else {
                                        btn
                                    })
                                })
                                .child({
                                    let mut next_cfg = lobby.config.clone();
                                    next_cfg.bouncy_walls = !next_cfg.bouncy_walls;
                                    let btn = rule_toggle_btn(
                                        if lobby.config.bouncy_walls {
                                            "Sektiren Duvar: AÇIK"
                                        } else {
                                            "Sektiren Duvar: KAPALI"
                                        },
                                        lobby.config.bouncy_walls,
                                        hex_hsla(0xa855f7, 1.0),
                                        is_host,
                                    );
                                    if is_host {
                                        btn.on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _, _, _| {
                                                this.net.send(ClientMessage::UpdateConfig {
                                                    config: next_cfg.clone(),
                                                });
                                            }),
                                        )
                                    } else {
                                        btn
                                    }
                                })
                                .when(lobby.config.bouncy_walls, |this| {
                                    let mut next_cfg = lobby.config.clone();
                                    next_cfg.wall_bounce_limit = match next_cfg.wall_bounce_limit {
                                        0..=2 => 3,
                                        3..=4 => 5,
                                        5..=7 => 8,
                                        8..=11 => 12,
                                        _ => 2,
                                    };
                                    let btn = rule_toggle_btn(
                                        &format!("Sekme: {}x", lobby.config.wall_bounce_limit),
                                        true,
                                        hex_hsla(0xc084fc, 1.0),
                                        is_host,
                                    );
                                    this.child(if is_host {
                                        btn.on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _, _, _| {
                                                this.net.send(ClientMessage::UpdateConfig {
                                                    config: next_cfg.clone(),
                                                });
                                            }),
                                        )
                                    } else {
                                        btn
                                    })
                                }),
                        )
                        // Row 4: Custom Bot Roster inside ODA AYARLARI (Add Bot + Name/Team/Difficulty/Nation/Vehicle)
                        .child(
                            div()
                                .w_full()
                                .pt(px(6.0))
                                .border_t_1()
                                .border_color(hex_hsla(0x94a3b8, 0.16))
                                .flex()
                                .flex_col()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .child(field_label(&format!(
                                            "ÖZEL BOTLAR ({} / 5)",
                                            lobby.config.custom_bots.len()
                                        )))
                                        .when(is_host, |this| {
                                            this.child(
                                                div()
                                                    .px(px(10.0))
                                                    .py(px(4.5))
                                                    .rounded(px(6.0))
                                                    .cursor_pointer()
                                                    .bg(hex_hsla(0x22c55e, 0.22))
                                                    .border_1()
                                                    .border_color(hex_hsla(0x22c55e, 0.65))
                                                    .text_size(px(10.5))
                                                    .font_weight(gpui::FontWeight::EXTRA_BOLD)
                                                    .text_color(rgb(0x86efac))
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _, _, cx| {
                                                            this.lobby_add_custom_bot();
                                                            cx.notify();
                                                        }),
                                                    )
                                                    .child("+ Bot Ekle"),
                                            )
                                        }),
                                )
                                .when(!lobby.config.custom_bots.is_empty(), |this| {
                                    let is_team_mode = lobby.config.mode.is_team_mode();
                                    this.children(lobby.config.custom_bots.iter().enumerate().map(|(idx, bot)| {
                                        let spec = bot.tank_model.spec();
                                        let team_accent = match bot.team {
                                            Team::Blue => hex_hsla(0x38bdf8, 1.0),
                                            Team::Red => hex_hsla(0xf87171, 1.0),
                                            Team::Free(_) => hex_hsla(0xfbbf24, 1.0),
                                        };
                                        let team_lbl = if is_team_mode {
                                            match bot.team {
                                                Team::Blue => "Mavi",
                                                _ => "Kırmızı",
                                            }
                                        } else {
                                            "FFA"
                                        };
                                        let name_active = app.active_field == Some(ActiveTextField::LobbyBotName(idx));
                                        let name_sel = app.field_select_all && name_active;
                                        let name_display = if bot.name.is_empty() && !name_active {
                                            format!("Bot {}", idx + 1)
                                        } else if name_active && !name_sel {
                                            format!("{}|", bot.name)
                                        } else {
                                            bot.name.clone()
                                        };
                                        let veh_lbl = if spec.atgm.is_some() {
                                            format!("T{} {} [ATGM] ▾", spec.tier, spec.name)
                                        } else {
                                            format!("T{} {} ▾", spec.tier, spec.name)
                                        };
                                        let nation_open = app.active_bot_picker == Some(BotPickerTarget::LobbyNation(idx));
                                        let vehicle_open = app.active_bot_picker == Some(BotPickerTarget::LobbyVehicle(idx));
                                        div()
                                            .w_full()
                                            .flex()
                                            .flex_col()
                                            .gap(px(5.0))
                                            .child(
                                                div()
                                                    .w_full()
                                                    .px(px(8.0))
                                                    .py(px(5.0))
                                                    .rounded(px(7.0))
                                                    .bg(hex_hsla(0x111722, 0.92))
                                                    .border_1()
                                                    .border_color(if nation_open || vehicle_open {
                                                        hex_hsla(0x22d3ee, 0.55)
                                                    } else {
                                                        hex_hsla(0x94a3b8, 0.20)
                                                    })
                                                    .flex()
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .gap(px(6.0))
                                                    .child(
                                                        div()
                                                            .flex()
                                                            .flex_row()
                                                            .items_center()
                                                            .gap(px(6.0))
                                                            .child({
                                                                let name_box = div()
                                                                    .w(px(110.0))
                                                                    .px(px(7.0))
                                                                    .py(px(3.5))
                                                                    .rounded(px(5.0))
                                                                    .bg(if name_sel {
                                                                        hex_hsla(0x0284c7, 0.35)
                                                                    } else {
                                                                        hex_hsla(0x0b1017, 0.95)
                                                                    })
                                                                    .border_1()
                                                                    .border_color(if name_active {
                                                                        hex_hsla(0x22d3ee, 0.85)
                                                                    } else {
                                                                        hex_hsla(0x94a3b8, 0.25)
                                                                    })
                                                                    .text_size(px(11.0))
                                                                    .font_weight(gpui::FontWeight::BOLD)
                                                                    .text_color(rgb(0xf8fafc))
                                                                    .child(name_display);
                                                                if is_host {
                                                                    name_box.cursor_pointer().on_mouse_down(
                                                                        MouseButton::Left,
                                                                        cx.listener(move |this, _, window, cx| {
                                                                            this.active_field = Some(ActiveTextField::LobbyBotName(idx));
                                                                            this.field_select_all = false;
                                                                            this.focus_handle.focus(window, cx);
                                                                            cx.notify();
                                                                        }),
                                                                    )
                                                                } else {
                                                                    name_box
                                                                }
                                                            })
                                                            .child({
                                                                let btn = rule_toggle_btn(team_lbl, true, team_accent, is_host && is_team_mode);
                                                                if is_host && is_team_mode {
                                                                    btn.on_mouse_down(
                                                                        MouseButton::Left,
                                                                        cx.listener(move |this, _, _, cx| {
                                                                            this.lobby_cycle_bot_team(idx);
                                                                            cx.notify();
                                                                        }),
                                                                    )
                                                                } else {
                                                                    btn
                                                                }
                                                            })
                                                            .child({
                                                                let btn = rule_toggle_btn(
                                                                    bot.difficulty.label_tr(),
                                                                    true,
                                                                    hex_hsla(0xf59e0b, 1.0),
                                                                    is_host,
                                                                );
                                                                if is_host {
                                                                    btn.on_mouse_down(
                                                                        MouseButton::Left,
                                                                        cx.listener(move |this, _, _, cx| {
                                                                            this.lobby_cycle_bot_difficulty(idx);
                                                                            cx.notify();
                                                                        }),
                                                                    )
                                                                } else {
                                                                    btn
                                                                }
                                                            })
                                                            .child({
                                                                let btn = rule_toggle_btn(
                                                                    &format!("{} {} ▾", spec.nation.code(), spec.nation.label_tr()),
                                                                    true,
                                                                    nation_accent(spec.nation),
                                                                    is_host,
                                                                );
                                                                if is_host {
                                                                    btn.on_mouse_down(
                                                                        MouseButton::Left,
                                                                        cx.listener(move |this, _, _, cx| {
                                                                            this.toggle_bot_picker(BotPickerTarget::LobbyNation(idx));
                                                                            cx.notify();
                                                                        }),
                                                                    )
                                                                } else {
                                                                    btn
                                                                }
                                                            })
                                                            .child({
                                                                let btn = rule_toggle_btn(
                                                                    &veh_lbl,
                                                                    true,
                                                                    if spec.atgm.is_some() {
                                                                        hex_hsla(0xf59e0b, 1.0)
                                                                    } else {
                                                                        hex_hsla(0x22d3ee, 1.0)
                                                                    },
                                                                    is_host,
                                                                );
                                                                if is_host {
                                                                    btn.on_mouse_down(
                                                                        MouseButton::Left,
                                                                        cx.listener(move |this, _, _, cx| {
                                                                            this.toggle_bot_picker(BotPickerTarget::LobbyVehicle(idx));
                                                                            cx.notify();
                                                                        }),
                                                                    )
                                                                } else {
                                                                    btn
                                                                }
                                                            }),
                                                    )
                                                    .when(is_host, |row| {
                                                        row.child(
                                                            div()
                                                                .px(px(8.0))
                                                                .py(px(3.5))
                                                                .rounded(px(5.0))
                                                                .cursor_pointer()
                                                                .bg(hex_hsla(0xef4444, 0.18))
                                                                .border_1()
                                                                .border_color(hex_hsla(0xef4444, 0.5))
                                                                .text_size(px(10.5))
                                                                .font_weight(gpui::FontWeight::BOLD)
                                                                .text_color(rgb(0xfca5a5))
                                                                .on_mouse_down(
                                                                    MouseButton::Left,
                                                                    cx.listener(move |this, _, _, cx| {
                                                                        this.lobby_remove_custom_bot(idx);
                                                                        cx.notify();
                                                                    }),
                                                                )
                                                                .child("Sil"),
                                                        )
                                                    }),
                                            )
                                            .when(is_host && nation_open, |d| {
                                                d.child(render_bot_nation_picker(
                                                    idx,
                                                    spec.nation,
                                                    true,
                                                    cx,
                                                ))
                                            })
                                            .when(is_host && vehicle_open, |d| {
                                                d.child(render_bot_vehicle_picker(
                                                    idx,
                                                    spec.nation,
                                                    bot.tank_model,
                                                    true,
                                                    cx,
                                                ))
                                            })
                                    }))
                                }),
                        ),
                )
                // Player Tank Model Selector in Waiting Room (5 Nations × 6 Tiers)
                .child(
                    div()
                        .bg(hex_hsla(0x0d121a, 0.92))
                        .border_1()
                        .border_color(hex_hsla(0x94a3b8, 0.2))
                        .rounded(px(10.0))
                        .p(px(10.0))
                        .child({
                            let current = me
                                .map(|p| p.tank_model)
                                .unwrap_or(app.selected_tank_model);
                            render_tank_selector(app, current, true, cx)
                        }),
                )
                // Player List
                .child(render_lobby_player_list(lobby, my_id))
                // Team switch + Ready controls
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(10.0))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap(px(8.0))
                                .when(lobby.config.mode.is_team_mode(), |this| {
                                    let next_team = match me.map(|p| p.team) {
                                        Some(Team::Blue) => Team::Red,
                                        _ => Team::Blue,
                                    };
                                    this.child(
                                        secondary_btn("Takım Değiştir").on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _, _, _| {
                                                this.net.send(ClientMessage::SetTeam {
                                                    team: next_team,
                                                });
                                            }),
                                        ),
                                    )
                                })
                                .child({
                                    let currently_ready = me.map(|p| p.ready).unwrap_or(false);
                                    secondary_btn(if currently_ready {
                                        "Hazır: EVET"
                                    } else {
                                        "Hazır Ol"
                                    })
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _, _, _| {
                                            this.net.send(ClientMessage::SetReady {
                                                ready: !currently_ready,
                                            });
                                        }),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(10.0))
                                .child(secondary_btn("Odadan Ayrıl").on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        this.leave_to_main_menu();
                                        cx.notify();
                                    }),
                                ))
                                .child(if is_host {
                                    primary_btn("SAVAŞI BAŞLAT", rgb(0x22d3ee), rgb(0x082f49))
                                        .px(px(26.0))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _, _, _| {
                                                this.net.send(ClientMessage::StartMatch);
                                            }),
                                        )
                                        .into_any_element()
                                } else {
                                    div()
                                        .px(px(14.0))
                                        .py(px(10.0))
                                        .rounded(px(10.0))
                                        .bg(hex_hsla(0x1e293b, 0.7))
                                        .text_size(px(12.5))
                                        .text_color(rgb(0x94a3b8))
                                        .child("Oda sahibinin başlatması bekleniyor...")
                                        .into_any_element()
                                }),
                        ),
                )
                .when_some(app.status_message.clone(), |this, msg| {
                    this.child(
                        div()
                            .px(px(12.0))
                            .py(px(7.0))
                            .rounded(px(8.0))
                            .bg(hex_hsla(0xef4444, 0.16))
                            .border_1()
                            .border_color(hex_hsla(0xef4444, 0.4))
                            .text_size(px(12.0))
                            .text_color(rgb(0xfca5a5))
                            .child(msg),
                    )
                }),
        )
}

fn render_lobby_player_list(lobby: &LobbyState, my_id: &str) -> impl IntoElement {
    let mut list = div()
        .w_full()
        .bg(hex_hsla(0x0d121a, 0.85))
        .border_1()
        .border_color(hex_hsla(0x94a3b8, 0.18))
        .rounded(px(10.0))
        .p(px(12.0))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .text_size(px(11.0))
                .font_weight(gpui::FontWeight::EXTRA_BOLD)
                .text_color(rgb(0x94a3b8))
                .child(format!(
                    "OYUNCULAR ({} / {})",
                    lobby.players.len(),
                    lobby.config.max_players
                ))
                .child(if lobby.config.bot_fill {
                    "Kalan slotlar yapay zeka botlarla dolacak"
                } else {
                    "Sadece gerçek oyuncular"
                }),
        );

    for p in &lobby.players {
        let is_me = p.id == my_id;
        let accent = team_accent_color(p.team);
        let team_label = match p.team {
            Team::Blue => "MAVİ TAKIM".to_string(),
            Team::Red => "KIRMIZI TAKIM".to_string(),
            Team::Free(s) => format!("SERBEST #{}", s + 1),
        };

        list = list.child(
            div()
                .w_full()
                .px(px(12.0))
                .py(px(9.0))
                .rounded(px(8.0))
                .bg(if is_me {
                    hex_hsla(0x38bdf8, 0.12)
                } else {
                    hex_hsla(0x161f2c, 0.85)
                })
                .border_1()
                .border_color(if is_me {
                    hex_hsla(0x38bdf8, 0.42)
                } else {
                    hex_hsla(0x94a3b8, 0.16)
                })
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .child(pill_badge(&team_label, accent))
                        .child(
                            div()
                                .text_size(px(13.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(rgb(0xf8fafc))
                                .child(if is_me {
                                    format!("{} (Sen)", p.name)
                                } else {
                                    p.name.clone()
                                }),
                        )
                        .child(pill_badge(
                            p.tank_model.short_label_tr(),
                            hex_hsla(0x22d3ee, 1.0),
                        ))
                        .when(p.is_host, |this| {
                            this.child(pill_badge("ODA SAHİBİ", hex_hsla(0xf59e0b, 1.0)))
                        }),
                )
                .child(pill_badge(
                    if p.ready || p.is_host {
                        "HAZIR"
                    } else {
                        "BEKLİYOR"
                    },
                    if p.ready || p.is_host {
                        hex_hsla(0x22c55e, 1.0)
                    } else {
                        hex_hsla(0x94a3b8, 1.0)
                    },
                )),
        );
    }

    list
}

#[allow(dead_code)]
fn text_field_box(
    label: &str,
    value: &str,
    placeholder: &str,
    active: bool,
    selected_all: bool,
    field: ActiveTextField,
    show_paste_btn: bool,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let display = if value.is_empty() && !active {
        placeholder.to_string()
    } else if active && !selected_all {
        format!("{value}|")
    } else {
        value.to_string()
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(field_label(label))
                .when(show_paste_btn, |this| {
                    this.child(
                        div()
                            .px(px(6.0))
                            .py(px(1.5))
                            .rounded(px(4.0))
                            .cursor_pointer()
                            .bg(hex_hsla(0x1e293b, 0.92))
                            .border_1()
                            .border_color(hex_hsla(0x94a3b8, 0.3))
                            .text_size(px(9.5))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(0x94a3b8))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, window, cx| {
                                    cx.stop_propagation();
                                    this.active_field = Some(field);
                                    this.field_select_all = false;
                                    this.focus_handle.focus(window, cx);
                                    if let Some(text) =
                                        cx.read_from_clipboard().and_then(|item| item.text())
                                    {
                                        this.paste_into_field(field, &text, true);
                                    }
                                    cx.notify();
                                }),
                            )
                            .child("Yapıştır"),
                    )
                }),
        )
        .child(
            div()
                .w_full()
                .px(px(10.0))
                .py(px(7.5))
                .rounded(px(7.0))
                .cursor_pointer()
                .bg(if selected_all {
                    hex_hsla(0x0284c7, 0.35)
                } else {
                    hex_hsla(0x0b1017, 0.96)
                })
                .border_1()
                .border_color(if active {
                    hex_hsla(0x22d3ee, 0.9)
                } else {
                    hex_hsla(0x94a3b8, 0.28)
                })
                .text_size(px(12.5))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(if value.is_empty() && !active {
                    rgb(0x64748b)
                } else {
                    rgb(0xf8fafc)
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| {
                        this.active_field = Some(field);
                        this.field_select_all = false;
                        this.focus_handle.focus(window, cx);
                        cx.notify();
                    }),
                )
                .child(display),
        )
}

#[allow(dead_code)]
fn mute_toggle_btn(muted: bool, cx: &mut Context<IronAngleApp>) -> gpui::Div {
    div()
        .px(px(9.0))
        .py(px(4.5))
        .rounded(px(7.0))
        .cursor_pointer()
        .bg(if muted {
            hex_hsla(0xef4444, 0.18)
        } else {
            hex_hsla(0x22c55e, 0.16)
        })
        .border_1()
        .border_color(if muted {
            hex_hsla(0xef4444, 0.55)
        } else {
            hex_hsla(0x22c55e, 0.5)
        })
        .text_size(px(10.5))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(if muted {
            rgb(0xfca5a5)
        } else {
            rgb(0x86efac)
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.toggle_mute();
                cx.notify();
            }),
        )
        .child(if muted { "🔇 Sessiz" } else { "🔊 Ses" })
}

fn fullscreen_toggle_btn(is_fullscreen: bool, cx: &mut Context<IronAngleApp>) -> gpui::Div {
    div()
        .px(px(10.0))
        .py(px(5.0))
        .rounded(px(7.0))
        .cursor_pointer()
        .bg(if is_fullscreen {
            hex_hsla(0x38bdf8, 0.22)
        } else {
            hex_hsla(0x1e293b, 0.9)
        })
        .border_1()
        .border_color(if is_fullscreen {
            hex_hsla(0x38bdf8, 0.55)
        } else {
            hex_hsla(0x94a3b8, 0.32)
        })
        .text_size(px(11.0))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(if is_fullscreen {
            rgb(0xbae6fd)
        } else {
            rgb(0xe2e8f0)
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|_, _, window, cx| {
                cx.stop_propagation();
                window.toggle_fullscreen();
                cx.notify();
            }),
        )
        .child(if is_fullscreen {
            "Pencere (F11)"
        } else {
            "Tam Ekran (F11)"
        })
}

fn copy_action_btn(label: &str, copied: bool) -> gpui::Div {
    div()
        .px(px(9.0))
        .py(px(4.5))
        .rounded(px(6.0))
        .cursor_pointer()
        .bg(if copied {
            hex_hsla(0x22c55e, 0.22)
        } else {
            hex_hsla(0x1e293b, 0.92)
        })
        .border_1()
        .border_color(if copied {
            hex_hsla(0x22c55e, 0.55)
        } else {
            hex_hsla(0x22d3ee, 0.45)
        })
        .text_size(px(11.0))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(if copied {
            rgb(0x4ade80)
        } else {
            rgb(0x67e8f9)
        })
        .child(label.to_string())
}

#[allow(dead_code)]
fn mode_tab(
    label: &str,
    mode: GameMode,
    selected: GameMode,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let active = mode == selected;
    div()
        .flex_1()
        .px(px(10.0))
        .py(px(8.0))
        .rounded(px(7.0))
        .cursor_pointer()
        .text_center()
        .bg(if active {
            hex_hsla(0x38bdf8, 0.22)
        } else {
            hex_hsla(0x1e293b, 0.72)
        })
        .border_1()
        .border_color(if active {
            hex_hsla(0x38bdf8, 0.7)
        } else {
            hex_hsla(0x94a3b8, 0.22)
        })
        .text_size(px(12.5))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(if active {
            rgb(0xe0f2fe)
        } else {
            rgb(0x94a3b8)
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                this.selected_mode = mode;
                cx.notify();
            }),
        )
        .child(label.to_string())
}

#[allow(dead_code)]
fn diff_btn(
    label: &str,
    diff: Difficulty,
    selected: Difficulty,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let active = diff == selected;
    div()
        .px(px(10.0))
        .py(px(5.0))
        .rounded(px(6.0))
        .cursor_pointer()
        .bg(if active {
            hex_hsla(0xf59e0b, 0.22)
        } else {
            hex_hsla(0x1e293b, 0.75)
        })
        .border_1()
        .border_color(if active {
            hex_hsla(0xf59e0b, 0.65)
        } else {
            hex_hsla(0x94a3b8, 0.22)
        })
        .text_size(px(11.5))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(if active {
            rgb(0xfef3c7)
        } else {
            rgb(0x94a3b8)
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                this.selected_difficulty = diff;
                cx.notify();
            }),
        )
        .child(label.to_string())
}

fn lobby_mode_btn(
    label: &str,
    mode: GameMode,
    current: GameMode,
    is_host: bool,
    cx: &mut Context<IronAngleApp>,
) -> gpui::Div {
    let active = mode == current;
    let d = div()
        .px(px(9.0))
        .py(px(5.0))
        .rounded(px(6.0))
        .bg(if active {
            hex_hsla(0x38bdf8, 0.22)
        } else {
            hex_hsla(0x1e293b, 0.8)
        })
        .border_1()
        .border_color(if active {
            hex_hsla(0x38bdf8, 0.65)
        } else {
            hex_hsla(0x94a3b8, 0.22)
        })
        .text_size(px(11.0))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(if active {
            rgb(0xe0f2fe)
        } else {
            rgb(0x94a3b8)
        })
        .child(label.to_string());

    if is_host {
        d.cursor_pointer().on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, _| {
                this.net.send(ClientMessage::SetMode { mode });
            }),
        )
    } else {
        d
    }
}

fn lobby_diff_btn(
    label: &str,
    diff: Difficulty,
    lobby: &LobbyState,
    is_host: bool,
    cx: &mut Context<IronAngleApp>,
) -> gpui::Div {
    let active = lobby.config.difficulty == diff;
    let mut next_cfg = lobby.config.clone();
    next_cfg.difficulty = diff;

    let d = div()
        .px(px(8.0))
        .py(px(5.0))
        .rounded(px(6.0))
        .bg(if active {
            hex_hsla(0xf59e0b, 0.22)
        } else {
            hex_hsla(0x1e293b, 0.8)
        })
        .border_1()
        .border_color(if active {
            hex_hsla(0xf59e0b, 0.6)
        } else {
            hex_hsla(0x94a3b8, 0.2)
        })
        .text_size(px(11.0))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(if active {
            rgb(0xfef3c7)
        } else {
            rgb(0x94a3b8)
        })
        .child(label.to_string());

    if is_host {
        d.cursor_pointer().on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, _| {
                this.net.send(ClientMessage::UpdateConfig {
                    config: next_cfg.clone(),
                });
            }),
        )
    } else {
        d
    }
}

#[allow(dead_code)]
fn action_card(title: &str, subtitle: &str) -> gpui::Div {
    div()
        .flex_1()
        .min_w_0()
        .bg(hex_hsla(0x0d121a, 0.92))
        .border_1()
        .border_color(hex_hsla(0x94a3b8, 0.2))
        .rounded(px(12.0))
        .p(px(14.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(gpui::FontWeight::EXTRA_BOLD)
                        .text_color(rgb(0xf8fafc))
                        .child(title.to_string()),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(rgb(0x64748b))
                        .child(subtitle.to_string()),
                ),
        )
}

fn field_label(text: &str) -> gpui::Div {
    div()
        .text_size(px(10.5))
        .font_weight(gpui::FontWeight::EXTRA_BOLD)
        .text_color(rgb(0x94a3b8))
        .child(text.to_string())
}

fn pill_badge(label: &str, color: Hsla) -> gpui::Div {
    div()
        .px(px(9.0))
        .py(px(3.0))
        .rounded(px(99.0))
        .bg(color.opacity(0.14))
        .border_1()
        .border_color(color.opacity(0.45))
        .text_size(px(10.5))
        .font_weight(gpui::FontWeight::EXTRA_BOLD)
        .text_color(color)
        .child(label.to_string())
}

fn primary_btn(label: &str, bg_col: gpui::Rgba, fg_col: gpui::Rgba) -> gpui::Div {
    div()
        .w_full()
        .py(px(10.0))
        .px(px(16.0))
        .rounded(px(9.0))
        .bg(bg_col)
        .cursor_pointer()
        .text_center()
        .text_size(px(13.0))
        .font_weight(gpui::FontWeight::BLACK)
        .text_color(fg_col)
        .child(label.to_string())
}

fn secondary_btn(label: &str) -> gpui::Div {
    div()
        .px(px(14.0))
        .py(px(9.0))
        .rounded(px(9.0))
        .bg(hex_hsla(0x1e293b, 0.92))
        .border_1()
        .border_color(hex_hsla(0x94a3b8, 0.32))
        .cursor_pointer()
        .text_size(px(12.5))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(rgb(0xe2e8f0))
        .child(label.to_string())
}

fn map_card(
    map: MapId,
    active: bool,
    lobby_cfg: Option<game_core::protocol::RoomConfig>,
    enabled: bool,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let accent = match map {
        MapId::SteelArena => hex_hsla(0x38bdf8, 1.0),
        MapId::TripleBridges => hex_hsla(0x4ade80, 1.0),
        MapId::CitySquare => hex_hsla(0xfbbf24, 1.0),
        MapId::DesertDunes => hex_hsla(0xfb923c, 1.0),
    };
    let card = div()
        .flex_1()
        .px(px(11.0))
        .py(px(7.0))
        .rounded(px(9.0))
        .bg(if active {
            accent.opacity(0.16)
        } else {
            hex_hsla(0x131b27, 0.90)
        })
        .border_1()
        .border_color(if active {
            accent.opacity(0.72)
        } else {
            hex_hsla(0x94a3b8, 0.20)
        })
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .w(px(4.0))
                        .h(px(24.0))
                        .rounded(px(99.0))
                        .bg(if active { accent } else { accent.opacity(0.4) }),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(1.0))
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(gpui::FontWeight::EXTRA_BOLD)
                                .text_color(if active { accent } else { hex_hsla(0xf1f5f9, 1.0) })
                                .child(map.label_tr()),
                        )
                        .child(
                            div()
                                .text_size(px(10.0))
                                .text_color(rgb(0x94a3b8))
                                .child(map.subtitle_tr()),
                        ),
                ),
        )
        .child(if active {
            pill_badge("SEÇİLİ", accent)
        } else {
            pill_badge("HARİTA", hex_hsla(0x64748b, 1.0))
        });

    if enabled {
        card.cursor_pointer().on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                this.selected_map = map;
                if let Some(mut cfg) = lobby_cfg.clone() {
                    cfg.map = map;
                    this.net.send(ClientMessage::UpdateConfig { config: cfg });
                }
                cx.notify();
            }),
        )
    } else {
        card
    }
}

fn rule_toggle_btn(label: &str, active: bool, accent: Hsla, clickable: bool) -> gpui::Div {
    let base = div()
        .px(px(10.0))
        .py(px(5.0))
        .rounded(px(7.0))
        .bg(if active {
            accent.opacity(0.18)
        } else {
            hex_hsla(0x1e293b, 0.85)
        })
        .border_1()
        .border_color(if active {
            accent.opacity(0.55)
        } else {
            hex_hsla(0x94a3b8, 0.25)
        })
        .text_size(px(11.0))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(if active { accent } else { hex_hsla(0x94a3b8, 1.0) })
        .child(label.to_string());
    if clickable {
        base.cursor_pointer()
    } else {
        base
    }
}

fn nation_accent(nation: Nation) -> Hsla {
    match nation {
        Nation::Turkey => hex_hsla(0xf43f5e, 1.0),
        Nation::Russia => hex_hsla(0xef4444, 1.0),
        Nation::Usa => hex_hsla(0x84cc16, 1.0),
        Nation::Germany => hex_hsla(0x38bdf8, 1.0),
        Nation::Uk => hex_hsla(0xfbbf24, 1.0),
    }
}

fn render_tank_selector(
    app: &IronAngleApp,
    selected_model: TankModel,
    send_network: bool,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let selected_nation = app.selected_nation;
    let active_spec = selected_model.spec();
    let active_tier = active_spec.tier;
    let class_filter = app.garage_class_filter;
    let filtered_vehicles: Vec<TankModel> = selected_nation
        .all_vehicles()
        .into_iter()
        .filter(|m| match class_filter {
            None => true,
            Some(cls) => m.tank_class() == cls,
        })
        .collect();
    let credits = app.profile.credits;
    let dev_mode = app.dev_mode;
    let promo_active = app.active_field == Some(ActiveTextField::PromoCode);
    let promo_sel_all = app.field_select_all && promo_active;
    let promo_display = if app.promo_code_input.is_empty() && !promo_active {
        "Özel Kod".to_string()
    } else if promo_active && !promo_sel_all {
        format!("{}|", app.promo_code_input)
    } else {
        app.promo_code_input.clone()
    };

    let active_telemetry = if let Some(atgm) = active_spec.atgm {
        let g_lbl = match atgm.guidance {
            GuidanceKind::WireGuided => "TELLİ",
            GuidanceKind::LaserGuided => "LAZER",
        };
        format!(
            "{} T{} {} · {} HP · Top D{}/H{} · ATGM({}) D{}/H{} ({:.1}s)",
            active_spec.nation.code(),
            active_spec.tier,
            active_spec.name,
            active_spec.max_hp,
            active_spec.penetration as i32,
            active_spec.damage,
            g_lbl,
            atgm.penetration as i32,
            atgm.damage,
            atgm.reload_secs,
        )
    } else {
        format!(
            "{} T{} {} · {} HP · Zırh {}/{}/{} · Deliş {} · Hasar {} · {:.1}s",
            active_spec.nation.code(),
            active_spec.tier,
            active_spec.name,
            active_spec.max_hp,
            active_spec.armor_front as i32,
            active_spec.armor_side as i32,
            active_spec.armor_rear as i32,
            active_spec.penetration as i32,
            active_spec.damage,
            active_spec.reload_secs,
        )
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(7.0))
        // Header + Credits badge + Dev Mode badge + live selected tank telemetry
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(field_label("TANK HANGARI · 5 ÜLKE · 40 ARAÇ"))
                        .child(
                            div()
                                .px(px(8.0))
                                .py(px(2.5))
                                .rounded(px(6.0))
                                .bg(hex_hsla(0xf59e0b, 0.16))
                                .border_1()
                                .border_color(hex_hsla(0xf59e0b, 0.55))
                                .text_size(px(10.5))
                                .font_weight(gpui::FontWeight::BLACK)
                                .text_color(rgb(0xfcd34d))
                                .child(format!("KREDİ: {} Cr", credits)),
                        )
                        .when(dev_mode, |this| {
                            this.child(
                                div()
                                    .px(px(7.0))
                                    .py(px(2.5))
                                    .rounded(px(6.0))
                                    .bg(hex_hsla(0xa855f7, 0.22))
                                    .border_1()
                                    .border_color(hex_hsla(0xc084fc, 0.65))
                                    .text_size(px(9.5))
                                    .font_weight(gpui::FontWeight::BLACK)
                                    .text_color(rgb(0xe9d5ff))
                                    .child("DEV MODE"),
                            )
                        }),
                )
                .child(
                    div()
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded(px(6.0))
                        .bg(hex_hsla(0x22d3ee, 0.12))
                        .border_1()
                        .border_color(hex_hsla(0x22d3ee, 0.42))
                        .text_size(px(10.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(0x67e8f9))
                        .child(active_telemetry),
                ),
        )
        // Row 1: 5 Nation Tabs + Compact Class Filter (Tümü / MBT / Hafif & ATGM)
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_row()
                        .gap(px(6.0))
                        .children(Nation::ALL.into_iter().map(|nation| {
                            let is_active = nation == selected_nation;
                            let accent = nation_accent(nation);
                            div()
                                .flex_1()
                                .px(px(8.0))
                                .py(px(6.0))
                                .rounded(px(7.0))
                                .cursor_pointer()
                                .bg(if is_active {
                                    accent.opacity(0.18)
                                } else {
                                    hex_hsla(0x131b27, 0.85)
                                })
                                .border_1()
                                .border_color(if is_active {
                                    accent.opacity(0.75)
                                } else {
                                    hex_hsla(0x94a3b8, 0.22)
                                })
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_center()
                                .gap(px(6.0))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, cx| {
                                        this.selected_nation = nation;
                                        let candidate = nation.tank_for_tier(active_tier);
                                        if this.is_tank_unlocked(candidate) {
                                            this.select_tank(candidate, send_network);
                                        }
                                        cx.notify();
                                    }),
                                )
                                .child(
                                    div()
                                        .px(px(4.5))
                                        .py(px(1.0))
                                        .rounded(px(4.0))
                                        .bg(accent.opacity(if is_active { 0.35 } else { 0.16 }))
                                        .text_size(px(9.5))
                                        .font_weight(gpui::FontWeight::BLACK)
                                        .text_color(if is_active {
                                            hex_hsla(0xf8fafc, 1.0)
                                        } else {
                                            accent
                                        })
                                        .child(nation.code()),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.0))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(if is_active {
                                            rgb(0xf8fafc)
                                        } else {
                                            rgb(0x94a3b8)
                                        })
                                        .child(nation.label_tr()),
                                )
                        })),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(4.0))
                        .p(px(3.0))
                        .rounded(px(8.0))
                        .bg(hex_hsla(0x0b1017, 0.92))
                        .border_1()
                        .border_color(hex_hsla(0x94a3b8, 0.20))
                        .children([
                            ("Tümü", None, hex_hsla(0x22d3ee, 1.0)),
                            ("MBT", Some(TankClass::Mbt), hex_hsla(0x38bdf8, 1.0)),
                            ("Hafif & ATGM", Some(TankClass::LightIfv), hex_hsla(0xf59e0b, 1.0)),
                        ].into_iter().map(|(label, filter_val, col)| {
                            let active = class_filter == filter_val;
                            div()
                                .px(px(8.0))
                                .py(px(4.0))
                                .rounded(px(6.0))
                                .cursor_pointer()
                                .bg(if active {
                                    col.opacity(0.22)
                                } else {
                                    hex_hsla(0x131b27, 0.5)
                                })
                                .border_1()
                                .border_color(if active {
                                    col.opacity(0.75)
                                } else {
                                    hex_hsla(0x94a3b8, 0.14)
                                })
                                .text_size(px(10.0))
                                .font_weight(gpui::FontWeight::EXTRA_BOLD)
                                .text_color(if active {
                                    col
                                } else {
                                    hex_hsla(0x94a3b8, 1.0)
                                })
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, cx| {
                                        this.garage_class_filter = filter_val;
                                        cx.notify();
                                    }),
                                )
                                .child(label)
                        })),
                ),
        )
        // Row 2: Vehicle Cards (1 row for MBT/IFV, 2 balanced rows of 4 for Tümü)
        .child({
            let mut grid = div().w_full().flex().flex_col().gap(px(6.0));
            let chunk_size = if filtered_vehicles.len() > 6 { 4 } else { 6 };
            for chunk in filtered_vehicles.chunks(chunk_size) {
                grid = grid.child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .gap(px(6.0))
                        .children(chunk.iter().copied().map(|model| {
                            let unlocked = app.is_tank_unlocked(model);
                            tank_model_card(
                                model,
                                selected_model == model,
                                unlocked,
                                credits,
                                send_network,
                                cx,
                            )
                        })),
                );
            }
            grid
        })
        // Row 3: Compact Özel Kod / Dev Mode bar + status notice
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .w(px(160.0))
                                .px(px(8.0))
                                .py(px(4.5))
                                .rounded(px(6.0))
                                .cursor_pointer()
                                .bg(if promo_sel_all {
                                    hex_hsla(0x0284c7, 0.35)
                                } else {
                                    hex_hsla(0x0b1017, 0.96)
                                })
                                .border_1()
                                .border_color(if promo_active {
                                    hex_hsla(0x22d3ee, 0.85)
                                } else {
                                    hex_hsla(0x94a3b8, 0.25)
                                })
                                .text_size(px(11.0))
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(if app.promo_code_input.is_empty() && !promo_active {
                                    rgb(0x64748b)
                                } else {
                                    rgb(0xf8fafc)
                                })
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, window, cx| {
                                        this.active_field = Some(ActiveTextField::PromoCode);
                                        this.field_select_all = false;
                                        this.focus_handle.focus(window, cx);
                                        cx.notify();
                                    }),
                                )
                                .child(promo_display),
                        )
                        .child(
                            div()
                                .px(px(10.0))
                                .py(px(4.5))
                                .rounded(px(6.0))
                                .cursor_pointer()
                                .bg(hex_hsla(0x38bdf8, 0.20))
                                .border_1()
                                .border_color(hex_hsla(0x38bdf8, 0.55))
                                .text_size(px(10.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(rgb(0xbae6fd))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        this.submit_promo_code();
                                        cx.notify();
                                    }),
                                )
                                .child("Onayla"),
                        )
                        .child(
                            div()
                                .text_size(px(9.5))
                                .text_color(rgb(0x64748b))
                                .child("Sektirme +40 · İmha +250 · Zafer +500 Cr"),
                        ),
                )
                .when_some(app.hangar_notice.clone(), |this, (msg, is_err)| {
                    this.child(
                        div()
                            .px(px(9.0))
                            .py(px(3.5))
                            .rounded(px(6.0))
                            .bg(if is_err {
                                hex_hsla(0xef4444, 0.16)
                            } else if dev_mode {
                                hex_hsla(0xa855f7, 0.20)
                            } else {
                                hex_hsla(0x22c55e, 0.16)
                            })
                            .border_1()
                            .border_color(if is_err {
                                hex_hsla(0xef4444, 0.45)
                            } else if dev_mode {
                                hex_hsla(0xc084fc, 0.55)
                            } else {
                                hex_hsla(0x22c55e, 0.45)
                            })
                            .text_size(px(10.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(if is_err {
                                rgb(0xfca5a5)
                            } else if dev_mode {
                                rgb(0xe9d5ff)
                            } else {
                                rgb(0x86efac)
                            })
                            .child(msg),
                    )
                }),
        )
}

fn tank_model_card(
    model: TankModel,
    active: bool,
    unlocked: bool,
    credits: u32,
    send_network: bool,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let spec = model.spec();
    let nation_col = nation_accent(spec.nation);
    let armor_pct = ((spec.armor_front - 20.0) / 230.0).clamp(0.12, 1.0);
    let pen_pct = if let Some(atgm) = spec.atgm {
        ((atgm.penetration - 105.0) / 240.0).clamp(0.14, 1.0)
    } else {
        ((spec.penetration - 105.0) / 150.0).clamp(0.14, 1.0)
    };
    let spd_pct = ((spec.move_speed - 36.0) / 44.0).clamp(0.14, 1.0);
    let can_afford = credits >= spec.unlock_cost;
    let is_atgm = spec.atgm.is_some();

    div()
        .flex_1()
        .min_w_0()
        .rounded(px(8.0))
        .overflow_hidden()
        .cursor_pointer()
        .bg(if active && unlocked {
            hex_hsla(0x22d3ee, 0.14)
        } else if !unlocked {
            hex_hsla(0x0c111a, 0.92)
        } else {
            hex_hsla(0x131b27, 0.90)
        })
        .border_1()
        .border_color(if active && unlocked {
            hex_hsla(0x22d3ee, 0.78)
        } else if !unlocked {
            if can_afford {
                hex_hsla(0xf59e0b, 0.48)
            } else {
                hex_hsla(0x475569, 0.30)
            }
        } else {
            hex_hsla(0x94a3b8, 0.20)
        })
        .flex()
        .flex_col()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                if this.is_tank_unlocked(model) {
                    this.select_tank(model, send_network);
                } else {
                    this.buy_tank(model, send_network);
                }
                cx.notify();
            }),
        )
        .child(
            div()
                .w_full()
                .h(px(3.0))
                .bg(if active && unlocked {
                    hex_hsla(0x22d3ee, 1.0)
                } else if !unlocked {
                    hex_hsla(0xf59e0b, if can_afford { 0.7 } else { 0.25 })
                } else {
                    nation_col.opacity(0.55)
                }),
        )
        .child(
            div()
                .px(px(7.0))
                .py(px(6.0))
                .flex()
                .flex_col()
                .gap(px(3.5))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(3.0))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(4.0))
                                .child(
                                    div()
                                        .px(px(4.0))
                                        .py(px(0.5))
                                        .rounded(px(4.0))
                                        .bg(if active && unlocked {
                                            hex_hsla(0x22d3ee, 0.24)
                                        } else if !unlocked {
                                            hex_hsla(0xf59e0b, 0.16)
                                        } else {
                                            nation_col.opacity(0.18)
                                        })
                                        .text_size(px(8.5))
                                        .font_weight(gpui::FontWeight::BLACK)
                                        .text_color(if active && unlocked {
                                            hex_hsla(0x67e8f9, 1.0)
                                        } else if !unlocked {
                                            hex_hsla(0xfbbf24, 1.0)
                                        } else {
                                            nation_col
                                        })
                                        .child(if unlocked {
                                            format!("T{}", spec.tier)
                                        } else {
                                            format!("🔒 T{}", spec.tier)
                                        }),
                                )
                                .when(is_atgm, |this| {
                                    this.child(
                                        div()
                                            .px(px(4.5))
                                            .py(px(0.5))
                                            .rounded(px(4.0))
                                            .bg(hex_hsla(0xf59e0b, 0.24))
                                            .border_1()
                                            .border_color(hex_hsla(0xf59e0b, 0.65))
                                            .text_size(px(8.0))
                                            .font_weight(gpui::FontWeight::BLACK)
                                            .text_color(rgb(0xfde68a))
                                            .child("ATGM"),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(8.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(rgb(0x94a3b8))
                                .child(format!("{} HP", spec.max_hp)),
                        ),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .font_weight(gpui::FontWeight::EXTRA_BOLD)
                        .text_color(if active && unlocked {
                            rgb(0x67e8f9)
                        } else if !unlocked {
                            rgb(0x94a3b8)
                        } else {
                            rgb(0xf8fafc)
                        })
                        .child(spec.name),
                )
                .child(
                    div()
                        .text_size(px(8.5))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(rgb(0x94a3b8))
                        .child(if let Some(atgm) = spec.atgm {
                            format!(
                                "Top D{} · ATGM D{}/H{}",
                                spec.penetration as i32,
                                atgm.penetration as i32,
                                atgm.damage
                            )
                        } else {
                            format!(
                                "D{} · H{} · {:.1}s",
                                spec.penetration as i32, spec.damage, spec.reload_secs
                            )
                        }),
                )
                .child(mini_stat_bar("ZIRH", armor_pct, hex_hsla(0x38bdf8, 0.9)))
                .child(mini_stat_bar("DELİŞ", pen_pct, hex_hsla(0xf59e0b, 0.92)))
                .child(mini_stat_bar("HIZ", spd_pct, hex_hsla(0x4ade80, 0.9)))
                .when(!unlocked, |this| {
                    this.child(
                        div()
                            .mt(px(2.0))
                            .w_full()
                            .py(px(3.0))
                            .rounded(px(5.0))
                            .text_center()
                            .bg(if can_afford {
                                hex_hsla(0x22c55e, 0.24)
                            } else {
                                hex_hsla(0x1e293b, 0.85)
                            })
                            .border_1()
                            .border_color(if can_afford {
                                hex_hsla(0x22c55e, 0.65)
                            } else {
                                hex_hsla(0xf59e0b, 0.32)
                            })
                            .text_size(px(8.5))
                            .font_weight(gpui::FontWeight::EXTRA_BOLD)
                            .text_color(if can_afford {
                                rgb(0x86efac)
                            } else {
                                rgb(0xfcd34d)
                            })
                            .child(format!("Satın Al · {} Cr", spec.unlock_cost)),
                    )
                }),
        )
}

fn render_bot_nation_picker(
    idx: usize,
    current_nation: Nation,
    is_lobby: bool,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    div()
        .w_full()
        .p(px(6.0))
        .rounded(px(7.0))
        .bg(hex_hsla(0x090e16, 0.96))
        .border_1()
        .border_color(hex_hsla(0x38bdf8, 0.42))
        .flex()
        .flex_row()
        .gap(px(6.0))
        .children(Nation::ALL.into_iter().map(|nation| {
            let selected = nation == current_nation;
            let accent = nation_accent(nation);
            div()
                .flex_1()
                .px(px(8.0))
                .py(px(5.0))
                .rounded(px(6.0))
                .cursor_pointer()
                .bg(if selected {
                    accent.opacity(0.24)
                } else {
                    hex_hsla(0x131b27, 0.88)
                })
                .border_1()
                .border_color(if selected {
                    accent.opacity(0.85)
                } else {
                    hex_hsla(0x94a3b8, 0.22)
                })
                .flex()
                .flex_row()
                .items_center()
                .justify_center()
                .gap(px(5.0))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        if is_lobby {
                            this.lobby_set_bot_nation(idx, nation);
                        } else {
                            this.set_bot_nation(idx, nation);
                        }
                        cx.notify();
                    }),
                )
                .child(
                    div()
                        .text_size(px(9.5))
                        .font_weight(gpui::FontWeight::BLACK)
                        .text_color(accent)
                        .child(nation.code()),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(if selected { rgb(0xf8fafc) } else { rgb(0xcbd5e1) })
                        .child(nation.label_tr()),
                )
        }))
}

fn render_bot_vehicle_picker(
    idx: usize,
    nation: Nation,
    current_model: TankModel,
    is_lobby: bool,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let vehicles = nation.all_vehicles();
    let mut panel = div()
        .w_full()
        .p(px(6.0))
        .rounded(px(7.0))
        .bg(hex_hsla(0x090e16, 0.96))
        .border_1()
        .border_color(hex_hsla(0x22d3ee, 0.42))
        .flex()
        .flex_col()
        .gap(px(5.0));

    for chunk in vehicles.chunks(4) {
        panel = panel.child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .gap(px(5.0))
                .children(chunk.iter().copied().map(|model| {
                    let spec = model.spec();
                    let selected = model == current_model;
                    let is_atgm = spec.atgm.is_some();
                    let accent = if is_atgm {
                        hex_hsla(0xf59e0b, 1.0)
                    } else {
                        hex_hsla(0x22d3ee, 1.0)
                    };
                    div()
                        .flex_1()
                        .min_w_0()
                        .px(px(7.0))
                        .py(px(5.0))
                        .rounded(px(6.0))
                        .cursor_pointer()
                        .bg(if selected {
                            accent.opacity(0.24)
                        } else {
                            hex_hsla(0x131b27, 0.90)
                        })
                        .border_1()
                        .border_color(if selected {
                            accent.opacity(0.85)
                        } else {
                            hex_hsla(0x94a3b8, 0.22)
                        })
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(4.0))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, cx| {
                                if is_lobby {
                                    this.lobby_set_bot_vehicle(idx, model);
                                } else {
                                    this.set_bot_vehicle(idx, model);
                                }
                                cx.notify();
                            }),
                        )
                        .child(
                            div()
                                .text_size(px(10.0))
                                .font_weight(gpui::FontWeight::EXTRA_BOLD)
                                .text_color(if selected { rgb(0xf8fafc) } else { rgb(0xe2e8f0) })
                                .child(format!("T{} {}", spec.tier, spec.name)),
                        )
                        .when(is_atgm, |d| {
                            d.child(
                                div()
                                    .px(px(4.0))
                                    .py(px(0.5))
                                    .rounded(px(4.0))
                                    .bg(hex_hsla(0xf59e0b, 0.25))
                                    .text_size(px(8.0))
                                    .font_weight(gpui::FontWeight::BLACK)
                                    .text_color(rgb(0xfde68a))
                                    .child("ATGM"),
                            )
                        })
                })),
        );
    }

    panel
}

fn mini_stat_bar(label: &str, ratio: f32, color: Hsla) -> gpui::Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(5.0))
        .child(
            div()
                .w(px(34.0))
                .text_size(px(8.5))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(0x64748b))
                .child(label.to_string()),
        )
        .child(
            div()
                .flex_1()
                .h(px(4.0))
                .rounded(px(99.0))
                .bg(hex_hsla(0xffffff, 0.08))
                .overflow_hidden()
                .child(div().h_full().w(gpui::relative(ratio)).rounded(px(99.0)).bg(color)),
        )
}
