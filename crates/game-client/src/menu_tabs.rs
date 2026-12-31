use super::*;
use crate::canvas_25d::render_tank_preview_canvas;
use crate::profile::{KeyAction, KeyBindings};
use crate::MenuTab;
use gpui::{img, relative, ObjectFit};

// =========================================================================
// SQUAD TACTICAL PALETTE (Matches squad_lobby.rs 1:1)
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

pub(super) fn render_tabbed_main_menu(
    app: &IronAngleApp,
    is_fullscreen: bool,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let active_spec = app.selected_tank_model.spec();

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
        // 2. Dark Semi-Transparent Scrim + Edge Vignette
        .child(div().absolute().inset_0().bg(hex_hsla(0x080c0b, 0.58)))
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
        // 3. Foreground Full-Screen Squad Briefing Layout
        .child(
            div()
                .relative()
                .size_full()
                .flex()
                .flex_col()
                .p(px(10.0))
                .gap(px(8.0))
                // TOP COMMAND BAR (Single Row)
                .child(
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
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .child(div().w(px(3.0)).h(px(22.0)).bg(sq_amber(1.0)))
                                .child(
                                    div()
                                        .text_size(px(15.0))
                                        .font_weight(gpui::FontWeight::BLACK)
                                        .text_color(rgb(SQ_AMBER))
                                        .child("IRON ANGLE"),
                                )
                                .child(div().w(px(1.0)).h(px(18.0)).bg(sq_border()))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(4.0))
                                        .child(sq_nav_tab("OYNA", MenuTab::Play, app.menu_tab, cx))
                                        .child(sq_nav_tab(
                                            &format!("TANKLAR ({})", active_spec.name.to_uppercase()),
                                            MenuTab::Garage,
                                            app.menu_tab,
                                            cx,
                                        ))
                                        .child(sq_nav_tab(
                                            &if app.custom_bots.is_empty() {
                                                "BOTLAR".to_string()
                                            } else {
                                                format!("BOTLAR ({})", app.custom_bots.len())
                                            },
                                            MenuTab::Bots,
                                            app.menu_tab,
                                            cx,
                                        ))
                                        .child(sq_nav_tab(
                                            &if app.server_rooms.is_empty() {
                                                "SUNUCULAR".to_string()
                                            } else {
                                                format!("SUNUCULAR ({})", app.server_rooms.len())
                                            },
                                            MenuTab::Servers,
                                            app.menu_tab,
                                            cx,
                                        ))
                                        .child(sq_nav_tab("AYARLAR", MenuTab::Settings, app.menu_tab, cx)),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(7.0))
                                .child(
                                    div()
                                        .px(px(8.0))
                                        .py(px(3.5))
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
                                            .py(px(3.5))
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
                                )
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
                        ),
                )
                // ACTIVE TAB CONTENT (Fills remaining height cleanly)
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .w_full()
                        .child(match app.menu_tab {
                            MenuTab::Play => render_play_tab(app, cx).into_any_element(),
                            MenuTab::Garage => render_garage_tab(app, cx).into_any_element(),
                            MenuTab::Bots => render_bots_tab(app, cx).into_any_element(),
                            MenuTab::Servers => render_servers_tab(app, cx).into_any_element(),
                            MenuTab::Settings => {
                                render_settings_tab(app, is_fullscreen, cx).into_any_element()
                            }
                        }),
                )
                // GLOBAL STATUS / ERROR BANNER
                .when_some(app.status_message.clone(), |this, msg| {
                    this.child(
                        div()
                            .w_full()
                            .px(px(10.0))
                            .py(px(6.0))
                            .rounded(px(2.0))
                            .bg(if app.status_is_error {
                                sq_red(0.28)
                            } else {
                                sq_green(0.22)
                            })
                            .border_1()
                            .border_color(if app.status_is_error {
                                sq_red(0.75)
                            } else {
                                sq_green(0.65)
                            })
                            .text_size(px(10.5))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(if app.status_is_error {
                                rgb(0xfca5a5)
                            } else {
                                rgb(SQ_TEXT)
                            })
                            .child(msg.to_uppercase()),
                    )
                }),
        )
}

fn sq_nav_tab(
    label: &str,
    tab: MenuTab,
    current: MenuTab,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let active = tab == current;
    div()
        .px(px(11.0))
        .py(px(5.0))
        .rounded(px(2.0))
        .cursor_pointer()
        .bg(if active { sq_amber(0.24) } else { sq_card_bg() })
        .border_1()
        .border_color(if active { sq_amber(0.90) } else { sq_border() })
        .text_size(px(10.5))
        .font_weight(gpui::FontWeight::EXTRA_BOLD)
        .text_color(if active { rgb(SQ_AMBER) } else { rgb(SQ_MUTED) })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                this.menu_tab = tab;
                this.rebinding_action = None;
                cx.notify();
            }),
        )
        .child(label.to_string())
}

// =========================================================================
// TAB 1: OYNA (3-Column Squad Operations Layout matching Waiting Room!)
// =========================================================================
fn render_play_tab(app: &IronAngleApp, cx: &mut Context<IronAngleApp>) -> impl IntoElement {
    let spec = app.selected_tank_model.spec();
    let maps = [
        (MapId::SteelArena, "ÇELİK ARENA", "SİMETRİK ZIRH DÜELLOSU"),
        (MapId::TripleBridges, "ÜÇÜZ KÖPRÜLER", "3 KÖPRÜ · NEHİR HATTI"),
        (MapId::CitySquare, "ŞEHİR MEYDANI", "YAKIN SOKAK ÇATIŞMASI"),
        (MapId::DesertDunes, "ÇÖL FIRTINASI", "AÇIK KUMUL · UZUN MENZİL"),
    ];

    div()
        .size_full()
        .flex()
        .flex_row()
        .gap(px(8.0))
        // LEFT COLUMN (34%): KOMUTAN, SEÇİLİ ARAÇ, TEK OYUNCU & ONLİNE BAŞLAT
        .child(
            div()
                .w(relative(0.34))
                .h_full()
                .min_w_0()
                .rounded(px(2.0))
                .bg(sq_panel_bg())
                .border_1()
                .border_color(sq_border())
                .p(px(10.0))
                .flex()
                .flex_col()
                .justify_between()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(sq_section_header("KOMUTAN & SEÇİLİ ARAÇ", "HAZIR"))
                        .child(sq_text_input(
                            "OYUNCU ADI",
                            &app.player_name,
                            "KOMUTAN",
                            app.active_field == Some(ActiveTextField::PlayerName),
                            app.field_select_all
                                && app.active_field == Some(ActiveTextField::PlayerName),
                            ActiveTextField::PlayerName,
                            false,
                            cx,
                        ))
                        // Selected Vehicle Briefing Card
                        .child(
                            div()
                                .w_full()
                                .rounded(px(2.0))
                                .cursor_pointer()
                                .bg(hex_hsla(0x1f1d15, 0.88))
                                .border_1()
                                .border_color(sq_amber(0.65))
                                .flex()
                                .flex_row()
                                .overflow_hidden()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        this.menu_tab = MenuTab::Garage;
                                        cx.notify();
                                    }),
                                )
                                .child(div().w(px(4.0)).bg(sq_amber(1.0)))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .px(px(9.0))
                                        .py(px(7.0))
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.5))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .justify_between()
                                                .child(sq_sub_label("SEÇİLİ ARAÇ"))
                                                .child(
                                                    div()
                                                        .text_size(px(9.0))
                                                        .font_weight(gpui::FontWeight::BLACK)
                                                        .text_color(rgb(SQ_AMBER))
                                                        .child("DEĞİŞTİR →"),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(12.5))
                                                .font_weight(gpui::FontWeight::BLACK)
                                                .text_color(rgb(SQ_TEXT))
                                                .child(format!(
                                                    "{} T{} · {}",
                                                    spec.nation.code(),
                                                    spec.tier,
                                                    spec.name.to_uppercase()
                                                )),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(9.0))
                                                .text_color(rgb(SQ_MUTED))
                                                .child(format!(
                                                    "{} HP · ZIRH {}/{}/{} · D{} · H{}",
                                                    spec.max_hp,
                                                    spec.armor_front as i32,
                                                    spec.armor_side as i32,
                                                    spec.armor_rear as i32,
                                                    spec.penetration as i32,
                                                    spec.damage,
                                                )),
                                        ),
                                )
                                .child(
                                    div()
                                        .w(px(110.0))
                                        .flex_shrink_0()
                                        .pr(px(7.0))
                                        .py(px(6.0))
                                        .flex()
                                        .items_center()
                                        .child(render_tank_preview_canvas(
                                            app.selected_tank_model,
                                            54.0,
                                            true,
                                        )),
                                ),
                        )
                        // Solo Launch Summary
                        .child(
                            div()
                                .w_full()
                                .p(px(9.0))
                                .rounded(px(2.0))
                                .bg(sq_card_bg())
                                .border_1()
                                .border_color(sq_border())
                                .flex()
                                .flex_col()
                                .gap(px(7.0))
                                .child(sq_sub_label("TEK OYUNCU (BOTLARA KARŞI)"))
                                .child(
                                    div()
                                        .text_size(px(10.0))
                                        .text_color(rgb(SQ_MUTED))
                                        .child(if app.custom_bots.is_empty() {
                                            format!(
                                                "{} · {} · {} BOT · DROP {}SN",
                                                app.selected_mode.label_tr().to_uppercase(),
                                                app.selected_map.label_tr().to_uppercase(),
                                                app.selected_difficulty.label_tr().to_uppercase(),
                                                app.effective_drop_interval_secs()
                                            )
                                        } else {
                                            format!(
                                                "{} · {} · {} ÖZEL BOT · DROP {}SN",
                                                app.selected_mode.label_tr().to_uppercase(),
                                                app.selected_map.label_tr().to_uppercase(),
                                                app.custom_bots.len(),
                                                app.effective_drop_interval_secs()
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .w_full()
                                        .py(px(10.0))
                                        .rounded(px(2.0))
                                        .cursor_pointer()
                                        .text_center()
                                        .bg(rgb(SQ_AMBER))
                                        .border_1()
                                        .border_color(rgb(0xf6c96c))
                                        .text_size(px(12.5))
                                        .font_weight(gpui::FontWeight::BLACK)
                                        .text_color(rgb(0x14120b))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _, _, cx| {
                                                this.start_singleplayer();
                                                cx.notify();
                                            }),
                                        )
                                        .child("HEMEN BAŞLA"),
                                ),
                        ),
                )
                // Online / Local Host Box at bottom of left column
                .child(
                    div()
                        .w_full()
                        .p(px(9.0))
                        .rounded(px(2.0))
                        .bg(sq_card_bg())
                        .border_1()
                        .border_color(sq_border())
                        .flex()
                        .flex_col()
                        .gap(px(7.0))
                        .child(sq_sub_label("ONLİNE / YEREL ODA"))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_end()
                                .gap(px(6.0))
                                .child(div().w(px(96.0)).child(sq_text_input(
                                    "YEREL PORT",
                                    &app.host_port_input,
                                    "7777",
                                    app.active_field == Some(ActiveTextField::HostPort),
                                    app.field_select_all
                                        && app.active_field == Some(ActiveTextField::HostPort),
                                    ActiveTextField::HostPort,
                                    false,
                                    cx,
                                )))
                                .child(
                                    div()
                                        .flex_1()
                                        .py(px(7.5))
                                        .rounded(px(2.0))
                                        .cursor_pointer()
                                        .text_center()
                                        .bg(sq_green(0.28))
                                        .border_1()
                                        .border_color(sq_green(0.75))
                                        .text_size(px(10.5))
                                        .font_weight(gpui::FontWeight::BLACK)
                                        .text_color(rgb(0xd9f99d))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _, _, cx| {
                                                this.host_online_room();
                                                cx.notify();
                                            }),
                                        )
                                        .child("YEREL ODA KUR"),
                                ),
                        )
                        .child(
                            div()
                                .w_full()
                                .py(px(7.5))
                                .rounded(px(2.0))
                                .cursor_pointer()
                                .text_center()
                                .bg(sq_amber(0.20))
                                .border_1()
                                .border_color(sq_amber(0.70))
                                .text_size(px(10.5))
                                .font_weight(gpui::FontWeight::BLACK)
                                .text_color(rgb(SQ_AMBER))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        this.menu_tab = MenuTab::Servers;
                                        cx.notify();
                                    }),
                                )
                                .child("ONLİNE SUNUCULARA GİT →"),
                        ),
                ),
        )
        // CENTER COLUMN (32%): OPERASYON / HARİTA + OYUN MODU
        .child(
            div()
                .w(relative(0.32))
                .h_full()
                .min_w_0()
                .rounded(px(2.0))
                .bg(sq_panel_bg())
                .border_1()
                .border_color(sq_border())
                .p(px(10.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(sq_section_header("OPERASYON / HARİTA", "4 BÖLGE"))
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .children(maps.into_iter().map(|(map_id, title, sub)| {
                            let active = app.selected_map == map_id;
                            div()
                                .w_full()
                                .rounded(px(2.0))
                                .cursor_pointer()
                                .bg(if active {
                                    hex_hsla(0x232016, 0.88)
                                } else {
                                    sq_card_bg()
                                })
                                .border_1()
                                .border_color(if active { sq_amber(0.75) } else { sq_border() })
                                .flex()
                                .flex_row()
                                .overflow_hidden()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, cx| {
                                        this.selected_map = map_id;
                                        cx.notify();
                                    }),
                                )
                                .child(div().w(px(if active { 4.0 } else { 2.0 })).bg(if active {
                                    sq_amber(1.0)
                                } else {
                                    hex_hsla(SQ_DIM, 0.35)
                                }))
                                .child(
                                    div()
                                        .flex_1()
                                        .px(px(10.0))
                                        .py(px(8.0))
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.0))
                                        .child(
                                            div()
                                                .text_size(px(11.5))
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
                                                .text_size(px(9.0))
                                                .text_color(rgb(SQ_MUTED))
                                                .child(sub),
                                        ),
                                )
                        })),
                )
                .child(
                    div()
                        .w_full()
                        .pt(px(8.0))
                        .border_t_1()
                        .border_color(sq_border())
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(sq_sub_label("OYUN MODU"))
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .flex_row()
                                .gap(px(5.0))
                                .children([
                                    ("1V1 DÜELLO", GameMode::OneVsOne),
                                    ("2V2 TAKIM", GameMode::TwoVsTwo),
                                    ("HERKES TEK", GameMode::FreeForAll),
                                ].into_iter().map(|(lbl, mode)| {
                                    let active = app.selected_mode == mode;
                                    sq_choice_btn(lbl, active).on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _, _, cx| {
                                            this.selected_mode = mode;
                                            cx.notify();
                                        }),
                                    )
                                })),
                        ),
                ),
        )
        // RIGHT COLUMN (34%): ODA AYARLARI & KURALLAR
        .child(
            div()
                .flex_1()
                .h_full()
                .min_w_0()
                .rounded(px(2.0))
                .bg(sq_panel_bg())
                .border_1()
                .border_color(sq_border())
                .p(px(10.0))
                .flex()
                .flex_col()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(sq_section_header("ODA AYARLARI", "KURALLAR"))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(4.0))
                                .child(sq_sub_label("BOT ZORLUĞU"))
                                .child(
                                    div()
                                        .w_full()
                                        .flex()
                                        .flex_row()
                                        .gap(px(5.0))
                                        .children([
                                            ("KOLAY", Difficulty::Easy),
                                            ("ORTA", Difficulty::Medium),
                                            ("ZOR", Difficulty::Hard),
                                        ].into_iter().map(|(lbl, diff)| {
                                            let active = app.selected_difficulty == diff;
                                            sq_choice_btn(lbl, active).on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |this, _, _, cx| {
                                                    this.selected_difficulty = diff;
                                                    cx.notify();
                                                }),
                                            )
                                        })),
                                ),
                        )
                        .child(
                            sq_rule_toggle_row("BOŞ YERLERİ OTO BOT DOLDUR", app.bot_fill)
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        this.bot_fill = !this.bot_fill;
                                        cx.notify();
                                    }),
                                ),
                        )
                        .child(
                            sq_rule_toggle_row("DOST ATEŞİ", app.friendly_fire).on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.friendly_fire = !this.friendly_fire;
                                    cx.notify();
                                }),
                            ),
                        )
                        .child(
                            sq_rule_toggle_row("İKMAL DROPU", app.drops_enabled).on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.drops_enabled = !this.drops_enabled;
                                    cx.notify();
                                }),
                            ),
                        )
                        .when(app.drops_enabled, |this| {
                            this.child(sq_text_input(
                                "DROP SÜRESİ (SANİYE)",
                                &app.drop_interval_input,
                                "25",
                                app.active_field == Some(ActiveTextField::DropInterval),
                                app.field_select_all
                                    && app.active_field == Some(ActiveTextField::DropInterval),
                                ActiveTextField::DropInterval,
                                false,
                                cx,
                            ))
                        })
                        .child(
                            sq_rule_toggle_row("SEKTİREN DUVAR", app.bouncy_walls).on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.bouncy_walls = !this.bouncy_walls;
                                    cx.notify();
                                }),
                            ),
                        )
                        .when(app.bouncy_walls, |this| {
                            this.child(sq_text_input(
                                "SEKME SAYISI (1-20)",
                                &app.wall_bounce_input,
                                "3",
                                app.active_field == Some(ActiveTextField::WallBounces),
                                app.field_select_all
                                    && app.active_field == Some(ActiveTextField::WallBounces),
                                ActiveTextField::WallBounces,
                                false,
                                cx,
                            ))
                        }),
                )
                .child(
                    div()
                        .w_full()
                        .py(px(8.0))
                        .rounded(px(2.0))
                        .cursor_pointer()
                        .text_center()
                        .bg(sq_green(0.24))
                        .border_1()
                        .border_color(sq_green(0.75))
                        .text_size(px(11.0))
                        .font_weight(gpui::FontWeight::BLACK)
                        .text_color(rgb(0xd9f99d))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.add_custom_bot();
                                this.menu_tab = MenuTab::Bots;
                                cx.notify();
                            }),
                        )
                        .child(if app.custom_bots.is_empty() {
                            "+ BOT EKLE & ÖZELLEŞTİR".to_string()
                        } else {
                            format!("+ BOT EKLE ({}/5 ÖZEL BOT)", app.custom_bots.len())
                        }),
                ),
        )
}

// =========================================================================
// TAB 2: TANKLAR (Squad ARAÇ ENVANTERİ — 5 Ülke × 40 Araç, 4×2 Grid)
// =========================================================================
fn render_garage_tab(app: &IronAngleApp, cx: &mut Context<IronAngleApp>) -> impl IntoElement {
    let selected_model = app.selected_tank_model;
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
        .p(px(10.0))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(sq_section_header("ARAÇ ENVANTERİ", "5 ÜLKE · 40 ARAÇ"))
        // Nation Tabs + Class Filter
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
                        .flex_1()
                        .flex()
                        .flex_row()
                        .gap(px(5.0))
                        .children(Nation::ALL.into_iter().map(|nation| {
                            let active = nation == selected_nation;
                            div()
                                .flex_1()
                                .py(px(6.0))
                                .rounded(px(2.0))
                                .cursor_pointer()
                                .text_center()
                                .bg(if active { sq_amber(0.24) } else { sq_card_bg() })
                                .border_1()
                                .border_color(if active { sq_amber(0.90) } else { sq_border() })
                                .text_size(px(11.0))
                                .font_weight(gpui::FontWeight::BLACK)
                                .text_color(if active { rgb(SQ_AMBER) } else { rgb(SQ_TEXT) })
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, cx| {
                                        this.selected_nation = nation;
                                        let candidate = nation.tank_for_tier(active_tier);
                                        if this.is_tank_unlocked(candidate) {
                                            this.select_tank(candidate, false);
                                        }
                                        cx.notify();
                                    }),
                                )
                                .child(format!(
                                    "{} · {}",
                                    nation.code(),
                                    nation.label_tr().to_uppercase()
                                ))
                        })),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(4.0))
                        .children([
                            ("TÜMÜ", None),
                            ("MBT", Some(TankClass::Mbt)),
                            ("HAFİF & ATGM", Some(TankClass::LightIfv)),
                        ].into_iter().map(|(lbl, filt)| {
                            let active = class_filter == filt;
                            div()
                                .px(px(10.0))
                                .py(px(6.0))
                                .rounded(px(2.0))
                                .cursor_pointer()
                                .bg(if active { sq_amber(0.22) } else { sq_card_bg() })
                                .border_1()
                                .border_color(if active { sq_amber(0.85) } else { sq_border() })
                                .text_size(px(10.0))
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
        // Technical Telemetry Strip
        .child(
            div()
                .w_full()
                .px(px(10.0))
                .py(px(5.5))
                .rounded(px(2.0))
                .bg(hex_hsla(0x141a18, 0.90))
                .border_1()
                .border_color(sq_amber(0.38))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(10.5))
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
                                this.buy_tank(selected_model, false);
                                cx.notify();
                            }),
                        ),
                    )
                }),
        )
        // 4×2 Tank Cards Grid
        .child({
            let mut grid = div()
                .flex_1()
                .min_h_0()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(6.0));
            for chunk in filtered_vehicles.chunks(4) {
                grid = grid.child(
                    div()
                        .flex_1()
                        .w_full()
                        .flex()
                        .flex_row()
                        .gap(px(6.0))
                        .children(chunk.iter().copied().map(|model| {
                            let unlocked = app.is_tank_unlocked(model);
                            sq_garage_tank_card(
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
        // Bottom Promo Code + Economy + Return to Play
        .child(
            div()
                .w_full()
                .pt(px(6.0))
                .border_t_1()
                .border_color(sq_border())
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
                                .w(px(140.0))
                                .px(px(8.0))
                                .py(px(5.0))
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
                                .text_size(px(10.5))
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
                        )
                        .child(if let Some((msg, is_err)) = app.hangar_notice.clone() {
                            div()
                                .px(px(8.0))
                                .py(px(4.0))
                                .rounded(px(2.0))
                                .bg(if is_err { sq_red(0.22) } else { sq_green(0.22) })
                                .border_1()
                                .border_color(if is_err { sq_red(0.65) } else { sq_green(0.65) })
                                .text_size(px(9.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(rgb(SQ_TEXT))
                                .child(msg.to_uppercase())
                                .into_any_element()
                        } else {
                            div()
                                .text_size(px(9.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(rgb(SQ_MUTED))
                                .child("SEKTİRME +40 · İMHA +250 · ZAFER +500 CR")
                                .into_any_element()
                        }),
                )
                .child(
                    div()
                        .px(px(16.0))
                        .py(px(7.0))
                        .rounded(px(2.0))
                        .cursor_pointer()
                        .bg(rgb(SQ_AMBER))
                        .text_size(px(11.0))
                        .font_weight(gpui::FontWeight::BLACK)
                        .text_color(rgb(0x14120b))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.menu_tab = MenuTab::Play;
                                cx.notify();
                            }),
                        )
                        .child("OYNA SEKMESİNE DÖN →"),
                ),
        )
}

fn sq_garage_tank_card(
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
        .p(px(7.0))
        .flex()
        .flex_col()
        .justify_between()
        .gap(px(3.5))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                if this.is_tank_unlocked(model) {
                    this.select_tank(model, false);
                } else {
                    this.buy_tank(model, false);
                }
                cx.notify();
            }),
        )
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
                        .gap(px(4.0))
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
                        .text_size(px(9.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(SQ_MUTED))
                        .child(format!("{} HP", spec.max_hp)),
                ),
        )
        .child(render_tank_preview_canvas(model, 76.0, unlocked))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .text_size(px(11.5))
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
                        .text_size(px(9.0))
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
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(3.0))
                .child(sq_stat_bar("ZIRH", armor_pct, hex_hsla(0x9aa39a, 0.90)))
                .child(sq_stat_bar("DELİŞ", pen_pct, sq_amber(0.95)))
                .child(sq_stat_bar("HIZ", spd_pct, sq_green(0.95)))
                .when(!unlocked, |d| {
                    d.child(
                        div()
                            .mt(px(3.0))
                            .w_full()
                            .py(px(3.5))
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
                            .text_size(px(9.0))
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
// TAB 3: BOTLAR (Squad Custom Bot Roster)
// =========================================================================
fn render_bots_tab(app: &IronAngleApp, cx: &mut Context<IronAngleApp>) -> impl IntoElement {
    div()
        .size_full()
        .rounded(px(2.0))
        .bg(sq_panel_bg())
        .border_1()
        .border_color(sq_border())
        .p(px(10.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(sq_section_header(
                    "ÖZEL BOT KADROSU",
                    &format!("{} / 5 BOT", app.custom_bots.len()),
                )),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(rgb(SQ_MUTED))
                        .child("HER BOTUN İSMİNİ, TAKIMINI, ZORLUĞUNU, ÜLKESİNİ VE ARACINI AYRI AYRI AYARLA."),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            sq_small_btn(
                                if app.bot_fill {
                                    "OTO DOLDUR: AÇIK"
                                } else {
                                    "OTO DOLDUR: KAPALI"
                                },
                                if app.bot_fill {
                                    sq_green(1.0)
                                } else {
                                    hex_hsla(SQ_DIM, 1.0)
                                },
                                app.bot_fill,
                            )
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.bot_fill = !this.bot_fill;
                                    cx.notify();
                                }),
                            ),
                        )
                        .child(
                            sq_small_btn("+ BOT EKLE", sq_green(1.0), true).on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.add_custom_bot();
                                    cx.notify();
                                }),
                            ),
                        ),
                ),
        )
        .child(if app.custom_bots.is_empty() {
            div()
                .w_full()
                .p(px(18.0))
                .rounded(px(2.0))
                .bg(sq_card_bg())
                .border_1()
                .border_color(sq_border())
                .text_size(px(11.0))
                .text_color(rgb(SQ_MUTED))
                .child("HENÜZ ÖZEL BOT EKLENMEDİ. '+ BOT EKLE' İLE BOT KADRONU KURABİLİR VEYA 'OTO DOLDUR' AÇIK BIRAKARAK OTOMATİK BOTLARLA OYNAYABİLİRSİN.")
                .into_any_element()
        } else {
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .children(app.custom_bots.iter().enumerate().map(|(idx, bot)| {
                    let spec = bot.tank_model.spec();
                    let stripe = sq_team_stripe(bot.team);
                    let team_lbl = if app.selected_mode.is_team_mode() {
                        match bot.team {
                            Team::Blue => "MAVİ TAKIM",
                            _ => "KIRMIZI TAKIM",
                        }
                    } else {
                        "SERBEST (FFA)"
                    };
                    let name_active = app.active_field == Some(ActiveTextField::BotName(idx));
                    let name_sel = app.field_select_all && name_active;
                    let name_display = if bot.name.is_empty() && !name_active {
                        format!("BOT {}", idx + 1)
                    } else if name_active && !name_sel {
                        format!("{}|", bot.name)
                    } else {
                        bot.name.clone()
                    };
                    let veh_lbl = if spec.atgm.is_some() {
                        format!("T{} · {} [ATGM] ▾", spec.tier, spec.name.to_uppercase())
                    } else {
                        format!("T{} · {} ▾", spec.tier, spec.name.to_uppercase())
                    };
                    let nation_open = app.active_bot_picker == Some(BotPickerTarget::MenuNation(idx));
                    let vehicle_open = app.active_bot_picker == Some(BotPickerTarget::MenuVehicle(idx));

                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .w_full()
                                .rounded(px(2.0))
                                .bg(sq_card_bg())
                                .border_1()
                                .border_color(if nation_open || vehicle_open {
                                    sq_amber(0.75)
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
                                        .px(px(10.0))
                                        .py(px(7.0))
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
                                                .gap(px(7.0))
                                                .child(
                                                    div()
                                                        .w(px(130.0))
                                                        .px(px(8.0))
                                                        .py(px(4.0))
                                                        .rounded(px(2.0))
                                                        .cursor_pointer()
                                                        .bg(if name_sel {
                                                            sq_amber(0.28)
                                                        } else {
                                                            hex_hsla(0x0b0e0d, 0.94)
                                                        })
                                                        .border_1()
                                                        .border_color(if name_active {
                                                            sq_amber(0.90)
                                                        } else {
                                                            sq_border()
                                                        })
                                                        .text_size(px(11.0))
                                                        .font_weight(gpui::FontWeight::EXTRA_BOLD)
                                                        .text_color(rgb(SQ_TEXT))
                                                        .on_mouse_down(
                                                            MouseButton::Left,
                                                            cx.listener(move |this, _, window, cx| {
                                                                this.active_field =
                                                                    Some(ActiveTextField::BotName(idx));
                                                                this.field_select_all = false;
                                                                this.focus_handle.focus(window, cx);
                                                                cx.notify();
                                                            }),
                                                        )
                                                        .child(name_display),
                                                )
                                                .child(
                                                    sq_small_btn(
                                                        team_lbl,
                                                        stripe,
                                                        app.selected_mode.is_team_mode(),
                                                    )
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(move |this, _, _, cx| {
                                                            if this.selected_mode.is_team_mode() {
                                                                this.cycle_bot_team(idx);
                                                                cx.notify();
                                                            }
                                                        }),
                                                    ),
                                                )
                                                .child(
                                                    sq_small_btn(
                                                        &format!(
                                                            "ZORLUK: {}",
                                                            bot.difficulty.label_tr().to_uppercase()
                                                        ),
                                                        sq_amber(1.0),
                                                        true,
                                                    )
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(move |this, _, _, cx| {
                                                            this.cycle_bot_difficulty(idx);
                                                            cx.notify();
                                                        }),
                                                    ),
                                                )
                                                .child(
                                                    sq_small_btn(
                                                        &format!(
                                                            "{} {} ▾",
                                                            spec.nation.code(),
                                                            spec.nation.label_tr().to_uppercase()
                                                        ),
                                                        sq_amber(1.0),
                                                        true,
                                                    )
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(move |this, _, _, cx| {
                                                            this.toggle_bot_picker(
                                                                BotPickerTarget::MenuNation(idx),
                                                            );
                                                            cx.notify();
                                                        }),
                                                    ),
                                                )
                                                .child(
                                                    sq_small_btn(
                                                        &veh_lbl,
                                                        if spec.atgm.is_some() {
                                                            sq_amber(1.0)
                                                        } else {
                                                            hex_hsla(SQ_TEXT, 0.9)
                                                        },
                                                        true,
                                                    )
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(move |this, _, _, cx| {
                                                            this.toggle_bot_picker(
                                                                BotPickerTarget::MenuVehicle(idx),
                                                            );
                                                            cx.notify();
                                                        }),
                                                    ),
                                                ),
                                        )
                                        .child(
                                            sq_small_btn("SİL", sq_red(1.0), true).on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |this, _, _, cx| {
                                                    this.remove_custom_bot(idx);
                                                    cx.notify();
                                                }),
                                            ),
                                        ),
                                ),
                        )
                        .when(nation_open, |d| {
                            d.child(render_bot_nation_picker(idx, spec.nation, false, cx))
                        })
                        .when(vehicle_open, |d| {
                            d.child(render_bot_vehicle_picker(
                                idx,
                                spec.nation,
                                bot.tank_model,
                                false,
                                cx,
                            ))
                        })
                }))
                .into_any_element()
        })
}

// =========================================================================
// TAB 4: SUNUCULAR (Squad Online Server Browser + Code Join)
// =========================================================================
fn render_servers_tab(app: &IronAngleApp, cx: &mut Context<IronAngleApp>) -> impl IntoElement {
    div()
        .size_full()
        .rounded(px(2.0))
        .bg(sq_panel_bg())
        .border_1()
        .border_color(sq_border())
        .p(px(10.0))
        .flex()
        .flex_col()
        .justify_between()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(sq_section_header("ONLİNE SUNUCU TARAYICISI", "TCP / UDP"))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_end()
                        .gap(px(8.0))
                        .child(div().flex_1().child(sq_text_input(
                            "DIŞ SUNUCU ADRESİ (IP:PORT — OTOMATİK KAYDEDİLİR)",
                            &app.join_addr_input,
                            "ÖRN. SUNUCU-IP:7777",
                            app.active_field == Some(ActiveTextField::JoinAddr),
                            app.field_select_all
                                && app.active_field == Some(ActiveTextField::JoinAddr),
                            ActiveTextField::JoinAddr,
                            true,
                            cx,
                        )))
                        .child(
                            sq_small_btn(
                                match app.join_protocol {
                                    TransportProtocol::Tcp => "TCP (ÖNERİLEN)",
                                    TransportProtocol::Udp => "UDP",
                                },
                                sq_amber(1.0),
                                true,
                            )
                            .py(px(8.0))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.join_protocol = match this.join_protocol {
                                        TransportProtocol::Tcp => TransportProtocol::Udp,
                                        TransportProtocol::Udp => TransportProtocol::Tcp,
                                    };
                                    cx.notify();
                                }),
                            ),
                        )
                        .child(
                            sq_small_btn(
                                if app.fetching_rooms {
                                    "YENİLENİYOR..."
                                } else {
                                    "LİSTEYİ YENİLE"
                                },
                                sq_amber(1.0),
                                true,
                            )
                            .py(px(8.0))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.refresh_room_list();
                                    cx.notify();
                                }),
                            ),
                        )
                        .child(
                            sq_small_btn("+ SUNUCUDA ODA KUR", sq_green(1.0), true)
                                .py(px(8.0))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        this.create_remote_room();
                                        cx.notify();
                                    }),
                                ),
                        ),
                )
                .child(if app.server_rooms.is_empty() {
                    div()
                        .w_full()
                        .p(px(16.0))
                        .rounded(px(2.0))
                        .bg(sq_card_bg())
                        .border_1()
                        .border_color(sq_border())
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_size(px(11.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(rgb(SQ_TEXT))
                                .child("AÇIK ODA BULUNAMADI VEYA LİSTE HENÜZ YENİLENMEDİ."),
                        )
                        .child(
                            div()
                                .text_size(px(10.0))
                                .text_color(rgb(SQ_MUTED))
                                .child("DIŞ SUNUCUDA GÜNCEL 'IRON-ANGLE-SERVER.EXE' ÇALIŞIYOR OLMALI. '+ SUNUCUDA ODA KUR' İLE AÇILAN ODALAR BURADA ANINDA GÖRÜNÜR."),
                        )
                        .into_any_element()
                } else {
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(px(5.0))
                        .children(app.server_rooms.iter().take(8).cloned().map(|room| {
                            let joinable = !room.in_match && room.player_count < room.max_players;
                            let room_for_click = room.clone();
                            div()
                                .w_full()
                                .px(px(10.0))
                                .py(px(7.0))
                                .rounded(px(2.0))
                                .bg(sq_card_bg())
                                .border_1()
                                .border_color(if joinable { sq_amber(0.45) } else { sq_border() })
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
                                        .child(sq_tag(&room.room_code, sq_amber(1.0)))
                                        .child(
                                            div()
                                                .text_size(px(11.5))
                                                .font_weight(gpui::FontWeight::EXTRA_BOLD)
                                                .text_color(rgb(SQ_TEXT))
                                                .child(format!("{} ODASI", room.host_name.to_uppercase())),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(10.0))
                                                .text_color(rgb(SQ_MUTED))
                                                .child(format!(
                                                    "{} · {} · {}/{}",
                                                    room.mode.label_tr().to_uppercase(),
                                                    room.map.label_tr().to_uppercase(),
                                                    room.player_count,
                                                    room.max_players,
                                                )),
                                        ),
                                )
                                .child(if joinable {
                                    div()
                                        .px(px(12.0))
                                        .py(px(5.0))
                                        .rounded(px(2.0))
                                        .cursor_pointer()
                                        .bg(rgb(SQ_AMBER))
                                        .text_size(px(10.5))
                                        .font_weight(gpui::FontWeight::BLACK)
                                        .text_color(rgb(0x14120b))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _, _, cx| {
                                                this.join_listed_room(&room_for_click);
                                                cx.notify();
                                            }),
                                        )
                                        .child("KATIL")
                                        .into_any_element()
                                } else {
                                    sq_tag(
                                        if room.in_match { "MAÇTA" } else { "DOLU" },
                                        hex_hsla(SQ_DIM, 1.0),
                                    )
                                    .into_any_element()
                                })
                        }))
                        .into_any_element()
                }),
        )
        // Bottom Row: Direct Room Code Join
        .child(
            div()
                .pt(px(8.0))
                .border_t_1()
                .border_color(sq_border())
                .flex()
                .flex_row()
                .items_end()
                .gap(px(8.0))
                .child(div().w(px(230.0)).child(sq_text_input(
                    "ODA KODU İLE DOĞRUDAN KATIL",
                    &app.join_code_input,
                    "IRON42",
                    app.active_field == Some(ActiveTextField::JoinCode),
                    app.field_select_all && app.active_field == Some(ActiveTextField::JoinCode),
                    ActiveTextField::JoinCode,
                    true,
                    cx,
                )))
                .child(
                    div()
                        .px(px(20.0))
                        .py(px(8.0))
                        .rounded(px(2.0))
                        .cursor_pointer()
                        .bg(rgb(SQ_AMBER))
                        .text_size(px(11.0))
                        .font_weight(gpui::FontWeight::BLACK)
                        .text_color(rgb(0x14120b))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.join_online_room();
                                cx.notify();
                            }),
                        )
                        .child("KODLA KATIL"),
                ),
        )
}

// =========================================================================
// TAB 5: AYARLAR (Squad Audio, Display & Custom Keybindings)
// =========================================================================
fn render_settings_tab(
    app: &IronAngleApp,
    is_fullscreen: bool,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let settings = &app.profile.settings;
    let steps: [(f32, &str); 5] = [
        (0.0, "%0"),
        (0.25, "%25"),
        (0.50, "%50"),
        (0.75, "%75"),
        (1.0, "%100"),
    ];

    div()
        .size_full()
        .flex()
        .flex_row()
        .gap(px(8.0))
        // Left: Audio & Display
        .child(
            div()
                .w(relative(0.42))
                .h_full()
                .rounded(px(2.0))
                .bg(sq_panel_bg())
                .border_1()
                .border_color(sq_border())
                .p(px(10.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(sq_section_header("SES & GÖRÜNTÜ", "OTOMATİK KAYIT"))
                .child(
                    sq_rule_toggle_row("SES SİSTEMİ", !settings.muted).on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.toggle_mute();
                            cx.notify();
                        }),
                    ),
                )
                .child(sq_volume_row(
                    "ANA SES",
                    settings.master_volume,
                    &steps,
                    |this, v| this.set_master_volume(v),
                    cx,
                ))
                .child(sq_volume_row(
                    "TOP ATIŞ SESİ",
                    settings.fire_volume,
                    &steps,
                    |this, v| this.set_fire_volume(v),
                    cx,
                ))
                .child(sq_volume_row(
                    "SEKME / DELME / PATLAMA",
                    settings.impact_volume,
                    &steps,
                    |this, v| this.set_impact_volume(v),
                    cx,
                ))
                .child(
                    div()
                        .w_full()
                        .py(px(7.0))
                        .rounded(px(2.0))
                        .cursor_pointer()
                        .text_center()
                        .bg(sq_amber(0.20))
                        .border_1()
                        .border_color(sq_amber(0.65))
                        .text_size(px(10.5))
                        .font_weight(gpui::FontWeight::BLACK)
                        .text_color(rgb(SQ_AMBER))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, _| {
                                this.play_test_sound();
                            }),
                        )
                        .child("TEST SESİ ÇAL"),
                )
                .child(div().w_full().h(px(1.0)).bg(sq_border()))
                .child(
                    sq_rule_toggle_row("TAM EKRAN (F11)", is_fullscreen).on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|_, _, window, cx| {
                            window.toggle_fullscreen();
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    sq_rule_toggle_row("NİŞAN & ZIRH KATMANI (T)", app.show_overlay).on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            this.show_overlay = !this.show_overlay;
                            cx.notify();
                        }),
                    ),
                ),
        )
        // Right: Custom Keybindings
        .child(
            div()
                .flex_1()
                .h_full()
                .rounded(px(2.0))
                .bg(sq_panel_bg())
                .border_1()
                .border_color(sq_border())
                .p(px(10.0))
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(sq_section_header("TUŞ ATAMALARI", "DEĞİŞTİRMEK İÇİN TIKLA")),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(9.5))
                                .text_color(rgb(SQ_MUTED))
                                .child("BİR TUŞA TIKLAYIP YENİ TUŞA BAS (ESC İPTAL EDER)."),
                        )
                        .child(
                            sq_small_btn("VARSAYILANA SIFIRLA", sq_red(1.0), true).on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.reset_keybindings();
                                    cx.notify();
                                }),
                            ),
                        ),
                )
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(px(4.5))
                        .children(KeyAction::ALL.into_iter().map(|action| {
                            let listening = app.rebinding_action == Some(action);
                            let current_key = KeyBindings::display_key(settings.keys.get(action));
                            div()
                                .w_full()
                                .px(px(10.0))
                                .py(px(5.0))
                                .rounded(px(2.0))
                                .bg(sq_card_bg())
                                .border_1()
                                .border_color(if listening { sq_amber(0.90) } else { sq_border() })
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(rgb(SQ_TEXT))
                                        .child(action.label_tr().to_uppercase()),
                                )
                                .child(
                                    div()
                                        .min_w(px(96.0))
                                        .px(px(10.0))
                                        .py(px(3.5))
                                        .rounded(px(2.0))
                                        .cursor_pointer()
                                        .text_center()
                                        .bg(if listening {
                                            sq_amber(0.28)
                                        } else {
                                            hex_hsla(0x0b0e0d, 0.92)
                                        })
                                        .border_1()
                                        .border_color(if listening {
                                            sq_amber(0.95)
                                        } else {
                                            sq_border()
                                        })
                                        .text_size(px(10.0))
                                        .font_weight(gpui::FontWeight::BLACK)
                                        .text_color(if listening {
                                            rgb(SQ_AMBER)
                                        } else {
                                            rgb(SQ_TEXT)
                                        })
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _, window, cx| {
                                                this.active_field = None;
                                                this.rebinding_action = Some(action);
                                                this.focus_handle.focus(window, cx);
                                                cx.notify();
                                            }),
                                        )
                                        .child(if listening {
                                            "TUŞA BAS...".to_string()
                                        } else {
                                            current_key
                                        }),
                                )
                        })),
                ),
        )
}

// =========================================================================
// SHARED SQUAD MENU PRIMITIVES
// =========================================================================
fn sq_section_header(title: &str, right: &str) -> gpui::Div {
    div()
        .w_full()
        .pb(px(4.5))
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
                .gap(px(6.0))
                .child(div().w(px(3.0)).h(px(12.0)).bg(sq_amber(1.0)))
                .child(
                    div()
                        .text_size(px(11.0))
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
        .px(px(5.0))
        .py(px(1.5))
        .rounded(px(2.0))
        .bg(accent.opacity(0.20))
        .border_1()
        .border_color(accent.opacity(0.65))
        .text_size(px(8.5))
        .font_weight(gpui::FontWeight::BLACK)
        .text_color(accent)
        .child(text.to_string())
}

fn sq_small_btn(text: &str, accent: Hsla, active: bool) -> gpui::Div {
    div()
        .px(px(9.0))
        .py(px(4.0))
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

fn sq_choice_btn(text: &str, active: bool) -> gpui::Div {
    div()
        .flex_1()
        .py(px(5.5))
        .rounded(px(2.0))
        .cursor_pointer()
        .text_center()
        .bg(if active { sq_amber(0.24) } else { sq_card_bg() })
        .border_1()
        .border_color(if active { sq_amber(0.90) } else { sq_border() })
        .text_size(px(9.5))
        .font_weight(gpui::FontWeight::EXTRA_BOLD)
        .text_color(if active { rgb(SQ_AMBER) } else { rgb(SQ_MUTED) })
        .child(text.to_string())
}

fn sq_rule_toggle_row(label: &str, enabled: bool) -> gpui::Div {
    let col = if enabled {
        sq_green(1.0)
    } else {
        hex_hsla(SQ_DIM, 1.0)
    };
    div()
        .w_full()
        .px(px(9.0))
        .py(px(6.0))
        .rounded(px(2.0))
        .cursor_pointer()
        .bg(sq_card_bg())
        .border_1()
        .border_color(sq_border())
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_size(px(10.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(SQ_TEXT))
                .child(label.to_string()),
        )
        .child(
            div()
                .px(px(7.0))
                .py(px(2.0))
                .rounded(px(2.0))
                .bg(col.opacity(0.22))
                .border_1()
                .border_color(col.opacity(0.75))
                .text_size(px(9.0))
                .font_weight(gpui::FontWeight::BLACK)
                .text_color(if enabled { rgb(SQ_TEXT) } else { rgb(SQ_MUTED) })
                .child(if enabled { "AÇIK" } else { "KAPALI" }),
        )
}

fn sq_stat_bar(label: &str, ratio: f32, color: Hsla) -> gpui::Div {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(5.0))
        .child(
            div()
                .w(px(32.0))
                .text_size(px(8.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(rgb(SQ_DIM))
                .child(label.to_string()),
        )
        .child(
            div()
                .flex_1()
                .h(px(4.0))
                .bg(hex_hsla(0xffffff, 0.08))
                .child(div().h_full().w(relative(ratio)).bg(color)),
        )
}

fn sq_text_input(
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
        .gap(px(3.5))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(sq_sub_label(label))
                .when(show_paste_btn, |this| {
                    this.child(
                        sq_small_btn("YAPIŞTIR", sq_amber(1.0), false)
                            .py(px(1.5))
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
                            ),
                    )
                }),
        )
        .child(
            div()
                .w_full()
                .px(px(9.0))
                .py(px(6.5))
                .rounded(px(2.0))
                .cursor_pointer()
                .bg(if selected_all {
                    sq_amber(0.28)
                } else {
                    hex_hsla(0x0b0e0d, 0.94)
                })
                .border_1()
                .border_color(if active { sq_amber(0.90) } else { sq_border() })
                .text_size(px(11.5))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(if value.is_empty() && !active {
                    rgb(SQ_DIM)
                } else {
                    rgb(SQ_TEXT)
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

fn sq_volume_row(
    label: &str,
    current: f32,
    steps: &[(f32, &str)],
    setter: fn(&mut IronAngleApp, f32),
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .child(
                    div()
                        .text_size(px(10.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(SQ_TEXT))
                        .child(label.to_string()),
                )
                .child(
                    div()
                        .text_size(px(10.0))
                        .font_weight(gpui::FontWeight::BLACK)
                        .text_color(rgb(SQ_AMBER))
                        .child(format!("%{}", (current * 100.0).round() as i32)),
                ),
        )
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .gap(px(4.0))
                .children(steps.iter().copied().map(|(val, text)| {
                    let active = (current - val).abs() < 0.08;
                    sq_choice_btn(text, active).on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            setter(this, val);
                            cx.notify();
                        }),
                    )
                })),
        )
}
