use game_core::protocol::{
    ClientMessage, Difficulty, GameMode, GuidanceKind, LobbyState, MapId, Nation, TankClass,
    TankModel, Team,
};
use gpui::prelude::*;
use gpui::{div, img, px, relative, rgb, Context, Hsla, IntoElement, MouseButton, ObjectFit};

use crate::canvas_25d::{hex_hsla, render_tank_preview_canvas};
use crate::{ActiveTextField, BotPickerTarget, CopiedTarget, IronAngleApp};

// =========================================================================
// SQUAD TACTICAL PALETTE
// =========================================================================
const SQ_AMBER: u32 = 0xe5a93b;
const SQ_GREEN: u32 = 0x5c8a58;
const SQ_RED: u32 = 0xb84a39;
const SQ_TEXT: u32 = 0xe6eae5;
const SQ_MUTED: u32 = 0x9aa39a;
const SQ_DIM: u32 = 0x6b746c;

#[inline]
fn sq_panel_bg() -> Hsla {
    hex_hsla(0x0e1211, 0.80)
}

#[inline]
fn sq_card_bg() -> Hsla {
    hex_hsla(0x181e1d, 0.84)
}

#[inline]
fn sq_border() -> Hsla {
    hex_hsla(0xd6dcd6, 0.14)
}

#[inline]
fn sq_amber(a: f32) -> Hsla {
    hex_hsla(SQ_AMBER, a)
}

#[inline]
fn sq_green(a: f32) -> Hsla {
    hex_hsla(SQ_GREEN, a)
}

#[inline]
fn sq_red(a: f32) -> Hsla {
    hex_hsla(SQ_RED, a)
}

#[inline]
fn sq_team_stripe(team: Team) -> Hsla {
    match team {
        Team::Blue => sq_green(1.0),
        Team::Red => sq_red(1.0),
        Team::Free(_) => sq_amber(1.0),
    }
}

pub fn render_squad_waiting_room(
    app: &IronAngleApp,
    lobby: &LobbyState,
    is_fullscreen: bool,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let my_id = app.local_player_id.as_deref().unwrap_or("");
    let is_host = lobby.host_id == my_id;
    let me = lobby.players.iter().find(|p| p.id == my_id);

    div()
        .relative()
        .size_full()
        .bg(rgb(0x0c0f0e))
        .overflow_hidden()
        // 1. Fullscreen 40-Tank Blueprint Background (ObjectFit::Cover, graceful fallback)
        .when_some(app.lobby_bg_path.clone(), |this, bg_path| {
            this.child(
                img(bg_path)
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Cover),
            )
        })
        // 2. Dark Semi-Transparent Scrim Overlay + Edge Vignette
        .child(
            div()
                .absolute()
                .inset_0()
                .bg(hex_hsla(0x080c0b, 0.58)),
        )
        // Subtle perimeter vignette borders for tactical focus
        .child(
            div()
                .absolute()
                .inset_0()
                .border_color(hex_hsla(0x050807, 0.65))
                .border_t(px(18.0))
                .border_b(px(18.0))
                .border_l(px(14.0))
                .border_r(px(14.0)),
        )
        // 3. Foreground 3-Tier Briefing Layout (Top Bar / 3 Columns / Bottom Footer)
        .child(
            div()
                .relative()
                .size_full()
                .flex()
                .flex_col()
                .justify_between()
                .p(px(10.0))
                .gap(px(8.0))
                // TOP COMMAND BAR (Single Row)
                .child(render_top_command_bar(app, lobby, is_fullscreen, cx))
                // MIDDLE 3-COLUMN SQUAD OPERATIONS GRID (28% / 24% / 48%)
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .flex()
                        .flex_row()
                        .gap(px(8.0))
                        // LEFT COLUMN (28%): MÜFREZE / TAKIMLAR
                        .child(
                            div()
                                .w(relative(0.28))
                                .h_full()
                                .min_w_0()
                                .child(render_left_squad_column(app, lobby, my_id, is_host, cx)),
                        )
                        // CENTER COLUMN (24%): OPERASYON / HARİTA
                        .child(
                            div()
                                .w(relative(0.24))
                                .h_full()
                                .min_w_0()
                                .child(render_center_ops_column(app, lobby, is_host, cx)),
                        )
                        // RIGHT COLUMN (48%): ARAÇ ENVANTERİ (40 ARAÇ)
                        .child(
                            div()
                                .flex_1()
                                .h_full()
                                .min_w_0()
                                .child(render_right_inventory_column(app, me, cx)),
                        ),
                )
                // Optional Error Status Banner
                .when_some(app.status_message.clone(), |this, msg| {
                    this.child(
                        div()
                            .w_full()
                            .px(px(10.0))
                            .py(px(5.0))
                            .rounded(px(2.0))
                            .bg(sq_red(0.28))
                            .border_1()
                            .border_color(sq_red(0.75))
                            .text_size(px(10.5))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(0xfca5a5))
                            .child(msg.to_uppercase()),
                    )
                })
                // BOTTOM OPERATIONS BAR (Fixed Footer)
                .child(render_bottom_ops_bar(lobby, me, is_host, cx)),
        )
}

// =========================================================================
// TOP COMMAND BAR (SINGLE ROW)
// =========================================================================
fn render_top_command_bar(
    app: &IronAngleApp,
    lobby: &LobbyState,
    is_fullscreen: bool,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let code_copied = app.is_copied_active(CopiedTarget::RoomCode);
    let addr_copied = app.is_copied_active(CopiedTarget::ShareAddr);
    let room_code_for_copy = lobby.room_code.clone();

    div()
        .w_full()
        .px(px(10.0))
        .py(px(6.0))
        .rounded(px(2.0))
        .bg(sq_panel_bg())
        .border_1()
        .border_color(sq_border())
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(10.0))
        // LEFT: Amber vertical accent + BEKLEME ODASI · ODA KODU + [KOPYALA]
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(div().w(px(3.0)).h(px(20.0)).bg(sq_amber(1.0)))
                .child(
                    div()
                        .text_size(px(11.0))
                        .font_weight(gpui::FontWeight::EXTRA_BOLD)
                        .text_color(rgb(SQ_MUTED))
                        .child("BEKLEME ODASI"),
                )
                .child(div().text_size(px(11.0)).text_color(rgb(SQ_DIM)).child("·"))
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(gpui::FontWeight::BLACK)
                        .text_color(rgb(SQ_AMBER))
                        .child(format!("ODA KODU: {}", lobby.room_code)),
                )
                .child(
                    sq_small_btn(
                        if code_copied { "KOPYALANDI ✓" } else { "KOPYALA" },
                        if code_copied { sq_green(1.0) } else { sq_amber(1.0) },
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
        )
        // CENTER: KREDİ · [DEV MODE] · [SES]
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .px(px(8.0))
                        .py(px(3.0))
                        .rounded(px(2.0))
                        .bg(sq_amber(0.14))
                        .border_1()
                        .border_color(sq_amber(0.45))
                        .text_size(px(10.5))
                        .font_weight(gpui::FontWeight::BLACK)
                        .text_color(rgb(SQ_AMBER))
                        .child(format!("KREDİ: {} CR", app.profile.credits)),
                )
                .when(app.dev_mode, |this| {
                    this.child(
                        div()
                            .px(px(7.0))
                            .py(px(3.0))
                            .rounded(px(2.0))
                            .bg(sq_green(0.24))
                            .border_1()
                            .border_color(sq_green(0.75))
                            .text_size(px(9.5))
                            .font_weight(gpui::FontWeight::BLACK)
                            .text_color(rgb(0xd9f99d))
                            .child("DEV MODE"),
                    )
                })
                .child(
                    sq_small_btn(
                        if app.profile.settings.muted {
                            "SES: KAPALI"
                        } else {
                            "SES: AÇIK"
                        },
                        if app.profile.settings.muted {
                            sq_red(1.0)
                        } else {
                            sq_green(1.0)
                        },
                        !app.profile.settings.muted,
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.toggle_mute();
                            cx.notify();
                        }),
                    ),
                ),
        )
        // RIGHT: IP:Port + [IP KOPYALA] + [F11]
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(7.0))
                .when_some(app.hosted_share_addr.clone(), |this, addr| {
                    let addr_for_copy = addr.clone();
                    this.child(
                        div()
                            .text_size(px(11.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(rgb(SQ_TEXT))
                            .child(addr),
                    )
                    .child(
                        sq_small_btn(
                            if addr_copied {
                                "KOPYALANDI ✓"
                            } else {
                                "IP KOPYALA"
                            },
                            if addr_copied {
                                sq_green(1.0)
                            } else {
                                sq_amber(1.0)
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
                    )
                })
                .child(
                    sq_small_btn(
                        if is_fullscreen { "PENCERE [F11]" } else { "TAM EKRAN [F11]" },
                        sq_amber(1.0),
                        is_fullscreen,
                    )
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|_, _, window, cx| {
                            window.toggle_fullscreen();
                            cx.notify();
                        }),
                    ),
                ),
        )
}

// =========================================================================
// LEFT COLUMN (28%): MÜFREZE / TAKIMLAR (OYUNCULAR + ÖZEL BOTLAR)
// =========================================================================
fn render_left_squad_column(
    app: &IronAngleApp,
    lobby: &LobbyState,
    my_id: &str,
    is_host: bool,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let is_team_mode = lobby.config.mode.is_team_mode();

    div()
        .size_full()
        .rounded(px(2.0))
        .bg(sq_panel_bg())
        .border_1()
        .border_color(sq_border())
        .p(px(8.0))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .overflow_hidden()
        .child(sq_section_header(
            "MÜFREZE / TAKIMLAR",
            &format!("{} / {}", lobby.players.len(), lobby.config.max_players),
        ))
        // PLAYERS LIST
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(sq_sub_label("OYUNCULAR"))
                .children(lobby.players.iter().map(|p| {
                    let is_me = p.id == my_id;
                    let stripe = sq_team_stripe(p.team);
                    let ready = p.ready || p.is_host;
                    div()
                        .w_full()
                        .rounded(px(2.0))
                        .bg(if is_me {
                            hex_hsla(0x1f2623, 0.90)
                        } else {
                            sq_card_bg()
                        })
                        .border_1()
                        .border_color(if is_me { sq_amber(0.45) } else { sq_border() })
                        .flex()
                        .flex_row()
                        .overflow_hidden()
                        .child(div().w(px(3.0)).bg(stripe))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .px(px(7.0))
                                .py(px(5.0))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(4.0))
                                .child(
                                    div()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        .gap(px(1.0))
                                        .child(
                                            div()
                                                .text_size(px(11.0))
                                                .font_weight(gpui::FontWeight::EXTRA_BOLD)
                                                .text_color(rgb(SQ_TEXT))
                                                .child(if is_me {
                                                    format!("{} (SEN)", p.name.to_uppercase())
                                                } else {
                                                    p.name.to_uppercase()
                                                }),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(9.0))
                                                .font_weight(gpui::FontWeight::BOLD)
                                                .text_color(rgb(SQ_MUTED))
                                                .child(format!(
                                                    "{} · {}",
                                                    p.tank_model.nation().code(),
                                                    p.tank_model.short_label_tr().to_uppercase()
                                                )),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .items_end()
                                        .gap(px(2.0))
                                        .when(p.is_host, |d| {
                                            d.child(sq_tag("ODA SAHİBİ", sq_amber(1.0)))
                                        })
                                        .child(sq_tag(
                                            if ready { "HAZIR" } else { "BEKLİYOR" },
                                            if ready {
                                                sq_green(1.0)
                                            } else {
                                                hex_hsla(SQ_DIM, 1.0)
                                            },
                                        )),
                                ),
                        )
                })),
        )
        // CUSTOM BOTS SECTION
        .child(
            div()
                .flex_1()
                .min_h_0()
                .w_full()
                .pt(px(6.0))
                .border_t_1()
                .border_color(sq_border())
                .flex()
                .flex_col()
                .gap(px(5.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(sq_sub_label(&format!(
                            "ÖZEL BOTLAR ({} / 5)",
                            lobby.config.custom_bots.len()
                        )))
                        .child(
                            div()
                                .text_size(px(8.5))
                                .text_color(rgb(SQ_DIM))
                                .child(if lobby.config.bot_fill {
                                    "OTO DOLDUR: AÇIK"
                                } else {
                                    "SADECE SEÇİLİLER"
                                }),
                        ),
                )
                .children(lobby.config.custom_bots.iter().enumerate().map(|(idx, bot)| {
                    let spec = bot.tank_model.spec();
                    let stripe = sq_team_stripe(bot.team);
                    let team_lbl = if is_team_mode {
                        match bot.team {
                            Team::Blue => "MAVİ",
                            _ => "KIRMIZI",
                        }
                    } else {
                        "FFA"
                    };
                    let name_active = app.active_field == Some(ActiveTextField::LobbyBotName(idx));
                    let name_sel = app.field_select_all && name_active;
                    let name_display = if bot.name.is_empty() && !name_active {
                        format!("BOT {}", idx + 1)
                    } else if name_active && !name_sel {
                        format!("{}|", bot.name)
                    } else {
                        bot.name.clone()
                    };
                    let nation_open = app.active_bot_picker == Some(BotPickerTarget::LobbyNation(idx));
                    let vehicle_open = app.active_bot_picker == Some(BotPickerTarget::LobbyVehicle(idx));
                    let veh_short = if spec.atgm.is_some() {
                        format!("T{} {} [ATGM] ▾", spec.tier, spec.name.to_uppercase())
                    } else {
                        format!("T{} {} ▾", spec.tier, spec.name.to_uppercase())
                    };

                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(px(3.0))
                        .child(
                            div()
                                .w_full()
                                .rounded(px(2.0))
                                .bg(sq_card_bg())
                                .border_1()
                                .border_color(if nation_open || vehicle_open {
                                    sq_amber(0.65)
                                } else {
                                    sq_border()
                                })
                                .flex()
                                .flex_row()
                                .overflow_hidden()
                                .child(div().w(px(3.0)).bg(stripe))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .px(px(6.0))
                                        .py(px(4.5))
                                        .flex()
                                        .flex_col()
                                        .gap(px(4.0))
                                        // Row A: Bot Name + Team + Difficulty + Delete
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .gap(px(4.0))
                                                .child({
                                                    let name_box = div()
                                                        .flex_1()
                                                        .min_w_0()
                                                        .px(px(5.0))
                                                        .py(px(2.0))
                                                        .rounded(px(2.0))
                                                        .bg(if name_sel {
                                                            sq_amber(0.28)
                                                        } else {
                                                            hex_hsla(0x0b0e0d, 0.90)
                                                        })
                                                        .border_1()
                                                        .border_color(if name_active {
                                                            sq_amber(0.85)
                                                        } else {
                                                            sq_border()
                                                        })
                                                        .text_size(px(10.0))
                                                        .font_weight(gpui::FontWeight::BOLD)
                                                        .text_color(rgb(SQ_TEXT))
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
                                                    let btn = sq_micro_btn(team_lbl, stripe, is_host && is_team_mode);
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
                                                    let btn = sq_micro_btn(
                                                        &bot.difficulty.label_tr().to_uppercase(),
                                                        sq_amber(1.0),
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
                                                .when(is_host, |row| {
                                                    row.child(
                                                        sq_micro_btn("SİL", sq_red(1.0), true)
                                                            .on_mouse_down(
                                                                MouseButton::Left,
                                                                cx.listener(move |this, _, _, cx| {
                                                                    this.lobby_remove_custom_bot(idx);
                                                                    cx.notify();
                                                                }),
                                                            ),
                                                    )
                                                }),
                                        )
                                        // Row B: Nation Picker + Vehicle Picker
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(4.0))
                                                .child({
                                                    let btn = sq_micro_btn(
                                                        &format!("{} ▾", spec.nation.code()),
                                                        sq_amber(1.0),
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
                                                    let btn = div().flex_1().min_w_0().child(
                                                        sq_micro_btn(
                                                            &veh_short,
                                                            if spec.atgm.is_some() {
                                                                sq_amber(1.0)
                                                            } else {
                                                                hex_hsla(SQ_TEXT, 0.9)
                                                            },
                                                            is_host,
                                                        ),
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
                                        ),
                                ),
                        )
                        .when(is_host && nation_open, |d| {
                            d.child(render_squad_bot_nation_picker(idx, spec.nation, cx))
                        })
                        .when(is_host && vehicle_open, |d| {
                            d.child(render_squad_bot_vehicle_picker(
                                idx,
                                spec.nation,
                                bot.tank_model,
                                cx,
                            ))
                        })
                })),
        )
        // Bottom [+ BOT EKLE] button for Host
        .when(is_host, |this| {
            let full = lobby.config.custom_bots.len() >= 5;
            this.child(
                div()
                    .w_full()
                    .py(px(6.0))
                    .rounded(px(2.0))
                    .text_center()
                    .bg(if full {
                        hex_hsla(0x181e1d, 0.5)
                    } else {
                        sq_green(0.24)
                    })
                    .border_1()
                    .border_color(if full { sq_border() } else { sq_green(0.75) })
                    .text_size(px(10.5))
                    .font_weight(gpui::FontWeight::EXTRA_BOLD)
                    .text_color(if full {
                        rgb(SQ_DIM)
                    } else {
                        rgb(0xd9f99d)
                    })
                    .when(!full, |btn| {
                        btn.cursor_pointer().on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.lobby_add_custom_bot();
                                cx.notify();
                            }),
                        )
                    })
                    .child("+ BOT EKLE"),
            )
        })
}

fn render_squad_bot_nation_picker(
    idx: usize,
    current: Nation,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    div()
        .w_full()
        .p(px(4.0))
        .rounded(px(2.0))
        .bg(hex_hsla(0x090c0b, 0.96))
        .border_1()
        .border_color(sq_amber(0.55))
        .flex()
        .flex_row()
        .gap(px(3.0))
        .children(Nation::ALL.into_iter().map(|nation| {
            let sel = nation == current;
            div()
                .flex_1()
                .py(px(3.5))
                .rounded(px(2.0))
                .cursor_pointer()
                .text_center()
                .bg(if sel { sq_amber(0.26) } else { sq_card_bg() })
                .border_1()
                .border_color(if sel { sq_amber(0.9) } else { sq_border() })
                .text_size(px(9.5))
                .font_weight(gpui::FontWeight::BLACK)
                .text_color(if sel { rgb(SQ_AMBER) } else { rgb(SQ_TEXT) })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, _, cx| {
                        this.lobby_set_bot_nation(idx, nation);
                        cx.notify();
                    }),
                )
                .child(nation.code())
        }))
}

fn render_squad_bot_vehicle_picker(
    idx: usize,
    nation: Nation,
    current: TankModel,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let vehicles = nation.all_vehicles();
    let mut panel = div()
        .w_full()
        .p(px(4.0))
        .rounded(px(2.0))
        .bg(hex_hsla(0x090c0b, 0.96))
        .border_1()
        .border_color(sq_amber(0.55))
        .flex()
        .flex_col()
        .gap(px(3.0));

    for chunk in vehicles.chunks(2) {
        panel = panel.child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .gap(px(3.0))
                .children(chunk.iter().copied().map(|model| {
                    let spec = model.spec();
                    let sel = model == current;
                    let is_atgm = spec.atgm.is_some();
                    div()
                        .flex_1()
                        .min_w_0()
                        .px(px(5.0))
                        .py(px(3.0))
                        .rounded(px(2.0))
                        .cursor_pointer()
                        .bg(if sel { sq_amber(0.26) } else { sq_card_bg() })
                        .border_1()
                        .border_color(if sel { sq_amber(0.9) } else { sq_border() })
                        .text_size(px(9.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(if sel {
                            rgb(SQ_AMBER)
                        } else if is_atgm {
                            rgb(0xfde68a)
                        } else {
                            rgb(SQ_TEXT)
                        })
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, cx| {
                                this.lobby_set_bot_vehicle(idx, model);
                                cx.notify();
                            }),
                        )
                        .child(if is_atgm {
                            format!("T{} {} [ATGM]", spec.tier, spec.name.to_uppercase())
                        } else {
                            format!("T{} {}", spec.tier, spec.name.to_uppercase())
                        })
                })),
        );
    }
    panel
}

// =========================================================================
// CENTER COLUMN (24%): OPERASYON / HARİTA + MOD + ZORLUK + KURALLAR
// =========================================================================
fn render_center_ops_column(
    app: &IronAngleApp,
    lobby: &LobbyState,
    is_host: bool,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let maps = [
        (MapId::SteelArena, "ÇELİK ARENA", "SİMETRİK ZIRH DÜELLOSU"),
        (MapId::TripleBridges, "ÜÇÜZ KÖPRÜLER", "3 KÖPRÜ · NEHİR HATTİ"),
        (MapId::CitySquare, "ŞEHİR MEYDANI", "YAKIN SOKAK ÇATIŞMASI"),
        (MapId::DesertDunes, "ÇÖL FIRTINASI", "AÇIK KUMUL · UZUN MENZİL"),
    ];

    div()
        .size_full()
        .rounded(px(2.0))
        .bg(sq_panel_bg())
        .border_1()
        .border_color(sq_border())
        .p(px(8.0))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .overflow_hidden()
        .child(sq_section_header(
            "OPERASYON / HARİTA",
            if is_host { "CANLI" } else { "KİLİTLİ" },
        ))
        // 4 Maps Vertical Compact List
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .children(maps.into_iter().map(|(map_id, title, sub)| {
                    let active = lobby.config.map == map_id;
                    let mut next_cfg = lobby.config.clone();
                    next_cfg.map = map_id;
                    let row = div()
                        .w_full()
                        .rounded(px(2.0))
                        .bg(if active {
                            hex_hsla(0x232016, 0.88)
                        } else {
                            sq_card_bg()
                        })
                        .border_1()
                        .border_color(if active { sq_amber(0.70) } else { sq_border() })
                        .flex()
                        .flex_row()
                        .overflow_hidden()
                        .child(div().w(px(if active { 4.0 } else { 2.0 })).bg(if active {
                            sq_amber(1.0)
                        } else {
                            hex_hsla(SQ_DIM, 0.35)
                        }))
                        .child(
                            div()
                                .flex_1()
                                .px(px(8.0))
                                .py(px(5.5))
                                .flex()
                                .flex_col()
                                .gap(px(1.0))
                                .child(
                                    div()
                                        .text_size(px(11.0))
                                        .font_weight(gpui::FontWeight::EXTRA_BOLD)
                                        .text_color(if active {
                                            rgb(SQ_AMBER)
                                        } else {
                                            rgb(SQ_TEXT)
                                        })
                                        .child(title),
                                )
                                .child(
                                    div()
                                        .text_size(px(8.5))
                                        .text_color(rgb(SQ_MUTED))
                                        .child(sub),
                                ),
                        );
                    if is_host {
                        row.cursor_pointer().on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, _| {
                                this.net.send(ClientMessage::UpdateConfig {
                                    config: next_cfg.clone(),
                                });
                            }),
                        )
                    } else {
                        row
                    }
                })),
        )
        // MOD (1V1 / 2V2 / HERKES TEK)
        .child(
            div()
                .w_full()
                .pt(px(6.0))
                .border_t_1()
                .border_color(sq_border())
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(sq_sub_label("OYUN MODU"))
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .gap(px(4.0))
                        .children([
                            ("1V1", GameMode::OneVsOne),
                            ("2V2", GameMode::TwoVsTwo),
                            ("HERKES TEK", GameMode::FreeForAll),
                        ].into_iter().map(|(label, mode)| {
                            let active = lobby.config.mode == mode;
                            let btn = sq_choice_btn(label, active, is_host);
                            if is_host {
                                btn.on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, _| {
                                        this.net.send(ClientMessage::SetMode { mode });
                                    }),
                                )
                            } else {
                                btn
                            }
                        })),
                ),
        )
        // BOT ZORLUĞU
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(sq_sub_label("BOT ZORLUĞU"))
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .gap(px(4.0))
                        .children([
                            ("KOLAY", Difficulty::Easy),
                            ("ORTA", Difficulty::Medium),
                            ("ZOR", Difficulty::Hard),
                        ].into_iter().map(|(label, diff)| {
                            let active = lobby.config.difficulty == diff;
                            let mut next_cfg = lobby.config.clone();
                            next_cfg.difficulty = diff;
                            let btn = sq_choice_btn(label, active, is_host);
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
                        })),
                ),
        )
        // KURALLAR (Square [AÇIK] / [KAPALI] Toggles)
        .child(
            div()
                .w_full()
                .pt(px(6.0))
                .border_t_1()
                .border_color(sq_border())
                .flex()
                .flex_col()
                .gap(px(4.5))
                .child(sq_sub_label("KURALLAR"))
                .child({
                    let mut next = lobby.config.clone();
                    next.bot_fill = !next.bot_fill;
                    sq_rule_row("BOT DOLDUR", lobby.config.bot_fill, None, is_host, next, cx)
                })
                .child({
                    let mut next = lobby.config.clone();
                    next.friendly_fire = !next.friendly_fire;
                    sq_rule_row("DOST ATEŞİ", lobby.config.friendly_fire, None, is_host, next, cx)
                })
                .child({
                    let mut next = lobby.config.clone();
                    next.drops_enabled = !next.drops_enabled;
                    sq_rule_row("İKMAL DROPU", lobby.config.drops_enabled, None, is_host, next, cx)
                })
                .when(lobby.config.drops_enabled, |this| {
                    this.child(sq_numeric_rule_row(
                        "DROP SÜRESİ (SN)",
                        ActiveTextField::LobbyDropInterval,
                        &app.lobby_drop_interval_input,
                        &format!("{} SN", lobby.config.drop_interval_secs),
                        "SN",
                        "25",
                        app.active_field == Some(ActiveTextField::LobbyDropInterval),
                        app.field_select_all
                            && app.active_field == Some(ActiveTextField::LobbyDropInterval),
                        is_host,
                        cx,
                    ))
                })
                .child({
                    let mut next = lobby.config.clone();
                    next.bouncy_walls = !next.bouncy_walls;
                    sq_rule_row("SEKTİREN DUVAR", lobby.config.bouncy_walls, None, is_host, next, cx)
                })
                .when(lobby.config.bouncy_walls, |this| {
                    this.child(sq_numeric_rule_row(
                        "SEKME SAYISI (1-20)",
                        ActiveTextField::LobbyWallBounces,
                        &app.lobby_wall_bounce_input,
                        &format!("{}X", lobby.config.wall_bounce_limit),
                        "X",
                        "3",
                        app.active_field == Some(ActiveTextField::LobbyWallBounces),
                        app.field_select_all
                            && app.active_field == Some(ActiveTextField::LobbyWallBounces),
                        is_host,
                        cx,
                    ))
                }),
        )
}

#[allow(clippy::too_many_arguments)]
fn sq_numeric_rule_row(
    label: &str,
    field: ActiveTextField,
    input_value: &str,
    readonly_value: &str,
    unit_suffix: &str,
    placeholder: &str,
    active: bool,
    sel_all: bool,
    is_host: bool,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let display = if active && !sel_all {
        format!("{input_value}|")
    } else if input_value.is_empty() {
        placeholder.to_string()
    } else {
        input_value.to_string()
    };

    div()
        .w_full()
        .px(px(7.0))
        .py(px(3.5))
        .rounded(px(2.0))
        .bg(sq_card_bg())
        .border_1()
        .border_color(if active { sq_amber(0.55) } else { sq_border() })
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(6.0))
        .child(
            div()
                .text_size(px(9.5))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(SQ_TEXT))
                .child(label.to_string()),
        )
        .child(if is_host {
            div()
                .w(px(64.0))
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(2.0))
                .cursor_text()
                .bg(if sel_all {
                    sq_amber(0.28)
                } else {
                    hex_hsla(0x0b0e0d, 0.92)
                })
                .border_1()
                .border_color(if active {
                    sq_amber(0.92)
                } else {
                    sq_amber(0.45)
                })
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(3.0))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| {
                        this.focus_lobby_numeric_field(field);
                        this.focus_handle.focus(window, cx);
                        cx.notify();
                    }),
                )
                .child(
                    div()
                        .text_size(px(9.5))
                        .font_weight(gpui::FontWeight::BLACK)
                        .text_color(if input_value.is_empty() && !active {
                            rgb(SQ_DIM)
                        } else if active {
                            rgb(SQ_AMBER)
                        } else {
                            rgb(SQ_TEXT)
                        })
                        .child(display),
                )
                .child(
                    div()
                        .text_size(px(8.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(SQ_MUTED))
                        .child(unit_suffix.to_string()),
                )
                .into_any_element()
        } else {
            div()
                .px(px(6.0))
                .py(px(1.5))
                .rounded(px(2.0))
                .bg(sq_amber(0.22))
                .border_1()
                .border_color(sq_amber(0.72))
                .text_size(px(9.0))
                .font_weight(gpui::FontWeight::BLACK)
                .text_color(rgb(SQ_TEXT))
                .child(readonly_value.to_string())
                .into_any_element()
        })
}

fn sq_rule_row(
    label: &str,
    enabled: bool,
    custom_val: Option<&str>,
    is_host: bool,
    next_cfg: game_core::protocol::RoomConfig,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let val_txt = custom_val.unwrap_or(if enabled { "AÇIK" } else { "KAPALI" });
    let val_col = if custom_val.is_some() {
        sq_amber(1.0)
    } else if enabled {
        sq_green(1.0)
    } else {
        hex_hsla(SQ_DIM, 1.0)
    };
    let row = div()
        .w_full()
        .px(px(7.0))
        .py(px(4.5))
        .rounded(px(2.0))
        .bg(sq_card_bg())
        .border_1()
        .border_color(sq_border())
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_size(px(9.5))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(SQ_TEXT))
                .child(label.to_string()),
        )
        .child(
            div()
                .px(px(6.0))
                .py(px(1.5))
                .rounded(px(2.0))
                .bg(val_col.opacity(0.22))
                .border_1()
                .border_color(val_col.opacity(0.72))
                .text_size(px(9.0))
                .font_weight(gpui::FontWeight::BLACK)
                .text_color(if enabled || custom_val.is_some() {
                    rgb(SQ_TEXT)
                } else {
                    rgb(SQ_MUTED)
                })
                .child(val_txt.to_string()),
        );
    if is_host {
        row.cursor_pointer().on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, _| {
                this.net.send(ClientMessage::UpdateConfig {
                    config: next_cfg.clone(),
                });
            }),
        )
    } else {
        row
    }
}

// =========================================================================
// RIGHT COLUMN (48%): ARAÇ ENVANTERİ (40 ARAÇ — 4x2 GRID + PROMO CODE)
// =========================================================================
fn render_right_inventory_column(
    app: &IronAngleApp,
    me: Option<&game_core::protocol::LobbyPlayer>,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let selected_model = me.map(|p| p.tank_model).unwrap_or(app.selected_tank_model);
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
    let selected_unlocked = app.is_tank_unlocked(selected_model);

    let promo_active = app.active_field == Some(ActiveTextField::PromoCode);
    let promo_sel_all = app.field_select_all && promo_active;
    let promo_display = if app.promo_code_input.is_empty() && !promo_active {
        "ÖZEL KOD".to_string()
    } else if promo_active && !promo_sel_all {
        format!("{}|", app.promo_code_input)
    } else {
        app.promo_code_input.clone()
    };

    let telemetry = if let Some(atgm) = active_spec.atgm {
        let g = match atgm.guidance {
            GuidanceKind::WireGuided => "TELLİ",
            GuidanceKind::LaserGuided => "LAZER",
        };
        format!(
            "{} T{} {} · {} HP · TOP D{}/H{} · ATGM({}) D{}/H{} · {:.1}S",
            active_spec.nation.code(),
            active_spec.tier,
            active_spec.name.to_uppercase(),
            active_spec.max_hp,
            active_spec.penetration as i32,
            active_spec.damage,
            g,
            atgm.penetration as i32,
            atgm.damage,
            atgm.reload_secs,
        )
    } else {
        format!(
            "{} T{} {} · {} HP · ZIRH {}/{}/{} · DELİŞ {} · HASAR {} · {:.1}S",
            active_spec.nation.code(),
            active_spec.tier,
            active_spec.name.to_uppercase(),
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
        .size_full()
        .rounded(px(2.0))
        .bg(sq_panel_bg())
        .border_1()
        .border_color(sq_border())
        .p(px(8.0))
        .flex()
        .flex_col()
        .gap(px(6.0))
        .overflow_hidden()
        .child(sq_section_header("ARAÇ ENVANTERİ", "5 ÜLKE · 40 ARAÇ"))
        // Top Single Row: 5 Nation Tabs + Class Filter (TÜMÜ / MBT / ATGM)
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_row()
                        .gap(px(4.0))
                        .children(Nation::ALL.into_iter().map(|nation| {
                            let active = nation == selected_nation;
                            div()
                                .flex_1()
                                .py(px(5.0))
                                .rounded(px(2.0))
                                .cursor_pointer()
                                .text_center()
                                .bg(if active { sq_amber(0.24) } else { sq_card_bg() })
                                .border_1()
                                .border_color(if active { sq_amber(0.90) } else { sq_border() })
                                .text_size(px(10.5))
                                .font_weight(gpui::FontWeight::BLACK)
                                .text_color(if active { rgb(SQ_AMBER) } else { rgb(SQ_TEXT) })
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, cx| {
                                        this.selected_nation = nation;
                                        let candidate = nation.tank_for_tier(active_tier);
                                        if this.is_tank_unlocked(candidate) {
                                            this.select_tank(candidate, true);
                                        }
                                        cx.notify();
                                    }),
                                )
                                .child(nation.code())
                        })),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(3.0))
                        .children([
                            ("TÜMÜ", None),
                            ("MBT", Some(TankClass::Mbt)),
                            ("ATGM", Some(TankClass::LightIfv)),
                        ].into_iter().map(|(lbl, filt)| {
                            let active = class_filter == filt;
                            div()
                                .px(px(8.0))
                                .py(px(5.0))
                                .rounded(px(2.0))
                                .cursor_pointer()
                                .bg(if active { sq_amber(0.22) } else { sq_card_bg() })
                                .border_1()
                                .border_color(if active { sq_amber(0.85) } else { sq_border() })
                                .text_size(px(9.5))
                                .font_weight(gpui::FontWeight::EXTRA_BOLD)
                                .text_color(if active { rgb(SQ_AMBER) } else { rgb(SQ_MUTED) })
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, cx| {
                                        this.garage_class_filter = filt;
                                        cx.notify();
                                    }),
                                )
                                .child(lbl)
                        })),
                ),
        )
        // Thin Technical Telemetry Strip for Selected Tank
        .child(
            div()
                .w_full()
                .px(px(8.0))
                .py(px(4.5))
                .rounded(px(2.0))
                .bg(hex_hsla(0x141a18, 0.90))
                .border_1()
                .border_color(sq_amber(0.35))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(9.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(SQ_TEXT))
                        .child(telemetry),
                )
                .when(!selected_unlocked, |this| {
                    this.child(
                        sq_small_btn(
                            &format!("SATIN AL · {} CR", active_spec.unlock_cost),
                            sq_amber(1.0),
                            true,
                        )
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, cx| {
                                this.buy_tank(selected_model, true);
                                cx.notify();
                            }),
                        ),
                    )
                }),
        )
        // 4×2 TANK CARDS GRID
        .child({
            let mut grid = div()
                .flex_1()
                .min_h_0()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(5.0));
            for chunk in filtered_vehicles.chunks(4) {
                grid = grid.child(
                    div()
                        .flex_1()
                        .w_full()
                        .flex()
                        .flex_row()
                        .gap(px(5.0))
                        .children(chunk.iter().copied().map(|model| {
                            let unlocked = app.is_tank_unlocked(model);
                            render_squad_tank_card(
                                model,
                                selected_model == model,
                                unlocked,
                                credits,
                                cx,
                            )
                        })),
                );
            }
            grid
        })
        // Bottom Thin Strip: ÖZEL KOD + [ONAYLA] + Hangar Notice / Economy Summary
        .child(
            div()
                .w_full()
                .pt(px(5.0))
                .border_t_1()
                .border_color(sq_border())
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
                        .gap(px(5.0))
                        .child(
                            div()
                                .w(px(120.0))
                                .px(px(7.0))
                                .py(px(4.0))
                                .rounded(px(2.0))
                                .cursor_pointer()
                                .bg(if promo_sel_all {
                                    sq_amber(0.28)
                                } else {
                                    hex_hsla(0x0a0d0c, 0.92)
                                })
                                .border_1()
                                .border_color(if promo_active {
                                    sq_amber(0.85)
                                } else {
                                    sq_border()
                                })
                                .text_size(px(10.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(if app.promo_code_input.is_empty() && !promo_active {
                                    rgb(SQ_DIM)
                                } else {
                                    rgb(SQ_TEXT)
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
                            sq_small_btn("ONAYLA", sq_amber(1.0), true).on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.submit_promo_code();
                                    cx.notify();
                                }),
                            ),
                        ),
                )
                .child(if let Some((msg, is_err)) = app.hangar_notice.clone() {
                    div()
                        .px(px(7.0))
                        .py(px(3.0))
                        .rounded(px(2.0))
                        .bg(if is_err { sq_red(0.22) } else { sq_green(0.22) })
                        .border_1()
                        .border_color(if is_err { sq_red(0.65) } else { sq_green(0.65) })
                        .text_size(px(9.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(SQ_TEXT))
                        .child(msg.to_uppercase())
                        .into_any_element()
                } else {
                    div()
                        .text_size(px(9.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(SQ_MUTED))
                        .child("SEKTİRME +40 · İMHA +250 · ZAFER +500 CR")
                        .into_any_element()
                }),
        )
}

fn render_squad_tank_card(
    model: TankModel,
    active: bool,
    unlocked: bool,
    credits: u32,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let spec = model.spec();
    let is_atgm = spec.atgm.is_some();
    let can_afford = credits >= spec.unlock_cost;
    let armor_pct = ((spec.armor_front - 20.0) / 230.0).clamp(0.10, 1.0);
    let pen_pct = if let Some(atgm) = spec.atgm {
        ((atgm.penetration - 105.0) / 240.0).clamp(0.12, 1.0)
    } else {
        ((spec.penetration - 105.0) / 150.0).clamp(0.12, 1.0)
    };
    let spd_pct = ((spec.move_speed - 36.0) / 44.0).clamp(0.12, 1.0);

    div()
        .flex_1()
        .min_w_0()
        .rounded(px(2.0))
        .cursor_pointer()
        .bg(if active && unlocked {
            hex_hsla(0x232016, 0.90)
        } else if !unlocked {
            hex_hsla(0x101413, 0.86)
        } else {
            sq_card_bg()
        })
        .border_1()
        .border_color(if active && unlocked {
            sq_amber(0.95)
        } else if !unlocked && can_afford {
            sq_amber(0.45)
        } else {
            sq_border()
        })
        .p(px(5.0))
        .flex()
        .flex_col()
        .justify_between()
        .gap(px(2.5))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                if this.is_tank_unlocked(model) {
                    this.select_tank(model, true);
                } else {
                    this.buy_tank(model, true);
                }
                cx.notify();
            }),
        )
        // Top Row: T1..T6 + ATGM square badge | HP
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
                        .gap(px(3.0))
                        .child(sq_tag(
                            &if unlocked {
                                format!("T{}", spec.tier)
                            } else {
                                format!("🔒 T{}", spec.tier)
                            },
                            if active && unlocked {
                                sq_amber(1.0)
                            } else {
                                hex_hsla(SQ_MUTED, 1.0)
                            },
                        ))
                        .when(is_atgm, |d| d.child(sq_tag("ATGM", sq_amber(1.0)))),
                )
                .child(
                    div()
                        .text_size(px(8.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(SQ_MUTED))
                        .child(format!("{} HP", spec.max_hp)),
                ),
        )
        // Live 2.5D Tank Model Preview
        .child(render_tank_preview_canvas(model, 50.0, unlocked))
        // Middle: Tank Name + Short Spec Line
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(1.5))
                .child(
                    div()
                        .text_size(px(10.0))
                        .font_weight(gpui::FontWeight::EXTRA_BOLD)
                        .text_color(if active && unlocked {
                            rgb(SQ_AMBER)
                        } else if !unlocked {
                            rgb(SQ_MUTED)
                        } else {
                            rgb(SQ_TEXT)
                        })
                        .child(spec.name.to_uppercase()),
                )
                .child(
                    div()
                        .text_size(px(8.5))
                        .text_color(rgb(SQ_MUTED))
                        .child(if let Some(atgm) = spec.atgm {
                            format!(
                                "TOP D{} · ATGM D{}/H{}",
                                spec.penetration as i32,
                                atgm.penetration as i32,
                                atgm.damage
                            )
                        } else {
                            format!(
                                "D{} · H{} · {:.1}S",
                                spec.penetration as i32, spec.damage, spec.reload_secs
                            )
                        }),
                ),
        )
        // Bottom: Sharp Stat Bars (ZIRH, DELİŞ, HIZ) + Optional Buy Strip
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.5))
                .child(sq_stat_bar("ZIRH", armor_pct, hex_hsla(0x9aa39a, 0.90)))
                .child(sq_stat_bar("DELİŞ", pen_pct, sq_amber(0.95)))
                .child(sq_stat_bar("HIZ", spd_pct, sq_green(0.95)))
                .when(!unlocked, |d| {
                    d.child(
                        div()
                            .mt(px(2.0))
                            .w_full()
                            .py(px(2.5))
                            .rounded(px(2.0))
                            .text_center()
                            .bg(if can_afford {
                                sq_green(0.28)
                            } else {
                                hex_hsla(0x181e1d, 0.9)
                            })
                            .border_1()
                            .border_color(if can_afford {
                                sq_green(0.75)
                            } else {
                                sq_amber(0.35)
                            })
                            .text_size(px(8.5))
                            .font_weight(gpui::FontWeight::BLACK)
                            .text_color(if can_afford {
                                rgb(0xd9f99d)
                            } else {
                                rgb(SQ_AMBER)
                            })
                            .child(format!("SATIN AL · {} CR", spec.unlock_cost)),
                    )
                }),
        )
}

// =========================================================================
// BOTTOM OPERATIONS BAR (FIXED FOOTER)
// =========================================================================
fn render_bottom_ops_bar(
    lobby: &LobbyState,
    me: Option<&game_core::protocol::LobbyPlayer>,
    is_host: bool,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let currently_ready = me.map(|p| p.ready).unwrap_or(false);

    div()
        .w_full()
        .px(px(10.0))
        .py(px(7.0))
        .rounded(px(2.0))
        .bg(sq_panel_bg())
        .border_1()
        .border_color(sq_border())
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(10.0))
        // LEFT: [TAKIM DEĞİŞTİR] + [HAZIR OL]
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .when(lobby.config.mode.is_team_mode(), |this| {
                    let next_team = match me.map(|p| p.team) {
                        Some(Team::Blue) => Team::Red,
                        _ => Team::Blue,
                    };
                    this.child(
                        div()
                            .px(px(14.0))
                            .py(px(7.0))
                            .rounded(px(2.0))
                            .cursor_pointer()
                            .bg(sq_card_bg())
                            .border_1()
                            .border_color(sq_border())
                            .text_size(px(11.0))
                            .font_weight(gpui::FontWeight::EXTRA_BOLD)
                            .text_color(rgb(SQ_TEXT))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _, _, _| {
                                    this.net.send(ClientMessage::SetTeam { team: next_team });
                                }),
                            )
                            .child("TAKIM DEĞİŞTİR"),
                    )
                })
                .child(
                    div()
                        .px(px(16.0))
                        .py(px(7.0))
                        .rounded(px(2.0))
                        .cursor_pointer()
                        .bg(if currently_ready {
                            sq_green(0.88)
                        } else {
                            sq_card_bg()
                        })
                        .border_1()
                        .border_color(if currently_ready {
                            sq_green(1.0)
                        } else {
                            sq_green(0.55)
                        })
                        .text_size(px(11.0))
                        .font_weight(gpui::FontWeight::BLACK)
                        .text_color(if currently_ready {
                            rgb(0x0c120b)
                        } else {
                            rgb(SQ_TEXT)
                        })
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, _| {
                                this.net.send(ClientMessage::SetReady {
                                    ready: !currently_ready,
                                });
                            }),
                        )
                        .child(if currently_ready {
                            "HAZIR: EVET ✓"
                        } else {
                            "HAZIR OL"
                        }),
                ),
        )
        // RIGHT: [ODADAN AYRIL] + [ SAVAŞI BAŞLAT ]
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .px(px(14.0))
                        .py(px(7.0))
                        .rounded(px(2.0))
                        .cursor_pointer()
                        .bg(sq_red(0.24))
                        .border_1()
                        .border_color(sq_red(0.75))
                        .text_size(px(11.0))
                        .font_weight(gpui::FontWeight::EXTRA_BOLD)
                        .text_color(rgb(0xfca5a5))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.leave_to_main_menu();
                                cx.notify();
                            }),
                        )
                        .child("ODADAN AYRIL"),
                )
                .child(if is_host {
                    div()
                        .px(px(24.0))
                        .py(px(8.0))
                        .rounded(px(2.0))
                        .cursor_pointer()
                        .bg(rgb(SQ_AMBER))
                        .border_1()
                        .border_color(rgb(0xf6c96c))
                        .text_size(px(12.0))
                        .font_weight(gpui::FontWeight::BLACK)
                        .text_color(rgb(0x14120b))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, _| {
                                this.net.send(ClientMessage::StartMatch);
                            }),
                        )
                        .child("SAVAŞI BAŞLAT")
                        .into_any_element()
                } else {
                    div()
                        .px(px(16.0))
                        .py(px(8.0))
                        .rounded(px(2.0))
                        .bg(sq_card_bg())
                        .border_1()
                        .border_color(sq_border())
                        .text_size(px(11.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(SQ_MUTED))
                        .child("ODA SAHİBİ BEKLENİYOR...")
                        .into_any_element()
                }),
        )
}

// =========================================================================
// COMPACT SQUAD UI PRIMITIVES
// =========================================================================
fn sq_section_header(title: &str, right: &str) -> gpui::Div {
    div()
        .w_full()
        .pb(px(4.0))
        .border_b_1()
        .border_color(sq_border())
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(5.0))
                .child(div().w(px(3.0)).h(px(11.0)).bg(sq_amber(1.0)))
                .child(
                    div()
                        .text_size(px(10.5))
                        .font_weight(gpui::FontWeight::BLACK)
                        .text_color(rgb(SQ_TEXT))
                        .child(title.to_string()),
                ),
        )
        .child(
            div()
                .text_size(px(9.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(SQ_MUTED))
                .child(right.to_string()),
        )
}

fn sq_sub_label(text: &str) -> gpui::Div {
    div()
        .text_size(px(9.0))
        .font_weight(gpui::FontWeight::EXTRA_BOLD)
        .text_color(rgb(SQ_MUTED))
        .child(text.to_string())
}

fn sq_tag(text: &str, accent: Hsla) -> gpui::Div {
    div()
        .px(px(4.5))
        .py(px(1.0))
        .rounded(px(2.0))
        .bg(accent.opacity(0.20))
        .border_1()
        .border_color(accent.opacity(0.65))
        .text_size(px(8.0))
        .font_weight(gpui::FontWeight::BLACK)
        .text_color(accent)
        .child(text.to_string())
}

fn sq_small_btn(text: &str, accent: Hsla, active: bool) -> gpui::Div {
    div()
        .px(px(8.0))
        .py(px(3.5))
        .rounded(px(2.0))
        .cursor_pointer()
        .bg(if active {
            accent.opacity(0.22)
        } else {
            sq_card_bg()
        })
        .border_1()
        .border_color(if active {
            accent.opacity(0.75)
        } else {
            sq_border()
        })
        .text_size(px(9.5))
        .font_weight(gpui::FontWeight::EXTRA_BOLD)
        .text_color(if active { rgb(SQ_TEXT) } else { rgb(SQ_MUTED) })
        .child(text.to_string())
}

fn sq_micro_btn(text: &str, accent: Hsla, clickable: bool) -> gpui::Div {
    let d = div()
        .px(px(5.0))
        .py(px(2.0))
        .rounded(px(2.0))
        .bg(accent.opacity(0.16))
        .border_1()
        .border_color(accent.opacity(0.55))
        .text_size(px(8.5))
        .font_weight(gpui::FontWeight::EXTRA_BOLD)
        .text_color(accent)
        .child(text.to_string());
    if clickable {
        d.cursor_pointer()
    } else {
        d
    }
}

fn sq_choice_btn(text: &str, active: bool, clickable: bool) -> gpui::Div {
    let d = div()
        .flex_1()
        .py(px(4.5))
        .rounded(px(2.0))
        .text_center()
        .bg(if active { sq_amber(0.24) } else { sq_card_bg() })
        .border_1()
        .border_color(if active { sq_amber(0.90) } else { sq_border() })
        .text_size(px(9.5))
        .font_weight(gpui::FontWeight::EXTRA_BOLD)
        .text_color(if active { rgb(SQ_AMBER) } else { rgb(SQ_MUTED) })
        .child(text.to_string());
    if clickable {
        d.cursor_pointer()
    } else {
        d
    }
}

fn sq_stat_bar(label: &str, ratio: f32, color: Hsla) -> gpui::Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(4.0))
        .child(
            div()
                .w(px(30.0))
                .text_size(px(7.5))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(SQ_DIM))
                .child(label.to_string()),
        )
        .child(
            div()
                .flex_1()
                .h(px(3.5))
                .bg(hex_hsla(0xffffff, 0.08))
                .child(div().h_full().w(relative(ratio)).bg(color)),
        )
}
