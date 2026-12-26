use super::*;
use crate::MenuTab;

pub(super) fn render_tabbed_main_menu(
    app: &IronAngleApp,
    is_fullscreen: bool,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let active_spec = app.selected_tank_model.spec();

    div()
        .size_full()
        .bg(rgb(0x070b11))
        .flex()
        .items_center()
        .justify_center()
        .p(px(16.0))
        .child(
            div()
                .w(px(960.0))
                .bg(hex_hsla(0x0e141f, 0.98))
                .border_1()
                .border_color(hex_hsla(0x38bdf8, 0.28))
                .rounded(px(18.0))
                .overflow_hidden()
                .flex()
                .flex_col()
                .child(div().w_full().h(px(3.0)).bg(hex_hsla(0x22d3ee, 0.85)))
                .child(
                    div()
                        .w_full()
                        .p(px(18.0))
                        .flex()
                        .flex_col()
                        .gap(px(13.0))
                        // Top Navigation Bar: Brand + 4 Clean Tabs + Credits + Fullscreen
                        .child(
                            div()
                                .w_full()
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
                                        .gap(px(10.0))
                                        .child(
                                            div()
                                                .px(px(11.0))
                                                .py(px(5.5))
                                                .rounded(px(9.0))
                                                .bg(hex_hsla(0x22d3ee, 0.14))
                                                .border_1()
                                                .border_color(hex_hsla(0x22d3ee, 0.45))
                                                .text_size(px(19.0))
                                                .font_weight(gpui::FontWeight::BLACK)
                                                .text_color(rgb(0xf8fafc))
                                                .child("IRON ANGLE"),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(6.0))
                                                .child(nav_tab_btn(
                                                    "OYNA",
                                                    MenuTab::Play,
                                                    app.menu_tab,
                                                    hex_hsla(0x22d3ee, 1.0),
                                                    cx,
                                                ))
                                                .child(nav_tab_btn(
                                                    &format!("TANKLAR ({})", active_spec.name),
                                                    MenuTab::Garage,
                                                    app.menu_tab,
                                                    hex_hsla(0xfbbf24, 1.0),
                                                    cx,
                                                ))
                                                .child(nav_tab_btn(
                                                    &if app.custom_bots.is_empty() {
                                                        "BOTLAR".to_string()
                                                    } else {
                                                        format!("BOTLAR ({})", app.custom_bots.len())
                                                    },
                                                    MenuTab::Bots,
                                                    app.menu_tab,
                                                    hex_hsla(0x4ade80, 1.0),
                                                    cx,
                                                ))
                                                .child(nav_tab_btn(
                                                    &if app.server_rooms.is_empty() {
                                                        "SUNUCULAR".to_string()
                                                    } else {
                                                        format!(
                                                            "SUNUCULAR ({})",
                                                            app.server_rooms.len()
                                                        )
                                                    },
                                                    MenuTab::Servers,
                                                    app.menu_tab,
                                                    hex_hsla(0x38bdf8, 1.0),
                                                    cx,
                                                )),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(
                                            div()
                                                .px(px(9.0))
                                                .py(px(4.5))
                                                .rounded(px(7.0))
                                                .bg(hex_hsla(0xf59e0b, 0.16))
                                                .border_1()
                                                .border_color(hex_hsla(0xf59e0b, 0.55))
                                                .text_size(px(11.0))
                                                .font_weight(gpui::FontWeight::BLACK)
                                                .text_color(rgb(0xfcd34d))
                                                .child(format!("{} Cr", app.profile.credits)),
                                        )
                                        .child(fullscreen_toggle_btn(is_fullscreen, cx)),
                                ),
                        )
                        // Active Tab Content (spacious & uncluttered!)
                        .child(match app.menu_tab {
                            MenuTab::Play => render_play_tab(app, cx).into_any_element(),
                            MenuTab::Garage => render_garage_tab(app, cx).into_any_element(),
                            MenuTab::Bots => render_bots_tab(app, cx).into_any_element(),
                            MenuTab::Servers => render_servers_tab(app, cx).into_any_element(),
                        })
                        // Global Status / Error Banner
                        .when_some(app.status_message.clone(), |this, msg| {
                            this.child(
                                div()
                                    .w_full()
                                    .px(px(14.0))
                                    .py(px(9.0))
                                    .rounded(px(8.0))
                                    .bg(if app.status_is_error {
                                        hex_hsla(0xef4444, 0.16)
                                    } else {
                                        hex_hsla(0x38bdf8, 0.14)
                                    })
                                    .border_1()
                                    .border_color(if app.status_is_error {
                                        hex_hsla(0xef4444, 0.45)
                                    } else {
                                        hex_hsla(0x38bdf8, 0.4)
                                    })
                                    .text_size(px(12.0))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .text_color(if app.status_is_error {
                                        rgb(0xfca5a5)
                                    } else {
                                        rgb(0xbae6fd)
                                    })
                                    .child(msg),
                            )
                        }),
                ),
        )
}

fn nav_tab_btn(
    label: &str,
    tab: MenuTab,
    current: MenuTab,
    accent: Hsla,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    let active = tab == current;
    div()
        .px(px(12.0))
        .py(px(6.5))
        .rounded(px(8.0))
        .cursor_pointer()
        .bg(if active {
            accent.opacity(0.20)
        } else {
            hex_hsla(0x131b27, 0.85)
        })
        .border_1()
        .border_color(if active {
            accent.opacity(0.75)
        } else {
            hex_hsla(0x94a3b8, 0.22)
        })
        .text_size(px(11.5))
        .font_weight(gpui::FontWeight::EXTRA_BOLD)
        .text_color(if active {
            hex_hsla(0xf8fafc, 1.0)
        } else {
            hex_hsla(0x94a3b8, 1.0)
        })
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                this.menu_tab = tab;
                cx.notify();
            }),
        )
        .child(label.to_string())
}

// =========================================================================
// TAB 1: OYNA (Mode, Map, Room Rules, Drop Timer, Quick Play & Local Host)
// =========================================================================
fn render_play_tab(app: &IronAngleApp, cx: &mut Context<IronAngleApp>) -> impl IntoElement {
    let spec = app.selected_tank_model.spec();

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        // Row 1: Player Name + Selected Tank Quick Banner + Mode
        .child(
            div()
                .w_full()
                .bg(hex_hsla(0x0d121a, 0.92))
                .border_1()
                .border_color(hex_hsla(0x94a3b8, 0.18))
                .rounded(px(12.0))
                .p(px(12.0))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_end()
                        .gap(px(12.0))
                        .child(div().w(px(210.0)).child(text_field_box(
                            "OYUNCU ADI",
                            &app.player_name,
                            "Komutan",
                            app.active_field == Some(ActiveTextField::PlayerName),
                            app.field_select_all
                                && app.active_field == Some(ActiveTextField::PlayerName),
                            ActiveTextField::PlayerName,
                            false,
                            cx,
                        )))
                        .child(
                            div()
                                .flex_1()
                                .flex()
                                .flex_col()
                                .gap(px(5.0))
                                .child(field_label("OYUN MODU"))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .gap(px(6.0))
                                        .child(mode_tab(
                                            "1v1 Düello",
                                            GameMode::OneVsOne,
                                            app.selected_mode,
                                            cx,
                                        ))
                                        .child(mode_tab(
                                            "2v2 Takım",
                                            GameMode::TwoVsTwo,
                                            app.selected_mode,
                                            cx,
                                        ))
                                        .child(mode_tab(
                                            "Herkes Tek",
                                            GameMode::FreeForAll,
                                            app.selected_mode,
                                            cx,
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .px(px(10.0))
                                .py(px(7.0))
                                .rounded(px(8.0))
                                .cursor_pointer()
                                .bg(hex_hsla(0x22d3ee, 0.12))
                                .border_1()
                                .border_color(hex_hsla(0x22d3ee, 0.45))
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        this.menu_tab = MenuTab::Garage;
                                        cx.notify();
                                    }),
                                )
                                .child(
                                    div()
                                        .text_size(px(9.0))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(rgb(0x94a3b8))
                                        .child("SEÇİLİ TANK (DEĞİŞTİR →)"),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .font_weight(gpui::FontWeight::BLACK)
                                        .text_color(rgb(0x67e8f9))
                                        .child(format!(
                                            "{} T{} · {}",
                                            spec.nation.code(),
                                            spec.tier,
                                            spec.name
                                        )),
                                ),
                        ),
                )
                // Row 2: Map Cards + Room Settings (with manual Drop Interval input!)
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_stretch()
                        .gap(px(12.0))
                        .child(
                            div()
                                .flex_1()
                                .bg(hex_hsla(0x111722, 0.85))
                                .border_1()
                                .border_color(hex_hsla(0x94a3b8, 0.16))
                                .rounded(px(10.0))
                                .p(px(10.0))
                                .flex()
                                .flex_col()
                                .gap(px(6.0))
                                .child(field_label("HARİTA SEÇİMİ"))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(6.0))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .gap(px(6.0))
                                                .child(map_card(
                                                    MapId::SteelArena,
                                                    app.selected_map == MapId::SteelArena,
                                                    None,
                                                    true,
                                                    cx,
                                                ))
                                                .child(map_card(
                                                    MapId::TripleBridges,
                                                    app.selected_map == MapId::TripleBridges,
                                                    None,
                                                    true,
                                                    cx,
                                                )),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .gap(px(6.0))
                                                .child(map_card(
                                                    MapId::CitySquare,
                                                    app.selected_map == MapId::CitySquare,
                                                    None,
                                                    true,
                                                    cx,
                                                ))
                                                .child(map_card(
                                                    MapId::DesertDunes,
                                                    app.selected_map == MapId::DesertDunes,
                                                    None,
                                                    true,
                                                    cx,
                                                )),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .w(px(330.0))
                                .bg(hex_hsla(0x111722, 0.85))
                                .border_1()
                                .border_color(hex_hsla(0x94a3b8, 0.16))
                                .rounded(px(10.0))
                                .p(px(10.0))
                                .flex()
                                .flex_col()
                                .gap(px(8.0))
                                .child(field_label("ODA AYARLARI"))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(5.0))
                                        .child(diff_btn(
                                            "Kolay",
                                            Difficulty::Easy,
                                            app.selected_difficulty,
                                            cx,
                                        ))
                                        .child(diff_btn(
                                            "Orta",
                                            Difficulty::Medium,
                                            app.selected_difficulty,
                                            cx,
                                        ))
                                        .child(diff_btn(
                                            "Zor",
                                            Difficulty::Hard,
                                            app.selected_difficulty,
                                            cx,
                                        )),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(6.0))
                                        .child(
                                            rule_toggle_btn(
                                                if app.bot_fill {
                                                    "Oto Bot: AÇIK"
                                                } else {
                                                    "Oto Bot: KAPALI"
                                                },
                                                app.bot_fill,
                                                hex_hsla(0x22c55e, 1.0),
                                                true,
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
                                            rule_toggle_btn(
                                                if app.friendly_fire {
                                                    "Dost Ateşi: AÇIK"
                                                } else {
                                                    "Dost Ateşi: KAPALI"
                                                },
                                                app.friendly_fire,
                                                hex_hsla(0xf59e0b, 1.0),
                                                true,
                                            )
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, _, _, cx| {
                                                    this.friendly_fire = !this.friendly_fire;
                                                    cx.notify();
                                                }),
                                            ),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_end()
                                        .gap(px(8.0))
                                        .child(
                                            rule_toggle_btn(
                                                if app.drops_enabled {
                                                    "Drop: AÇIK"
                                                } else {
                                                    "Drop: KAPALI"
                                                },
                                                app.drops_enabled,
                                                hex_hsla(0x22d3ee, 1.0),
                                                true,
                                            )
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, _, _, cx| {
                                                    this.drops_enabled = !this.drops_enabled;
                                                    cx.notify();
                                                }),
                                            ),
                                        )
                                        .when(app.drops_enabled, |this| {
                                            this.child(div().flex_1().child(text_field_box(
                                                "DROP SÜRESİ (SN)",
                                                &app.drop_interval_input,
                                                "25",
                                                app.active_field
                                                    == Some(ActiveTextField::DropInterval),
                                                app.field_select_all
                                                    && app.active_field
                                                        == Some(ActiveTextField::DropInterval),
                                                ActiveTextField::DropInterval,
                                                false,
                                                cx,
                                            )))
                                        }),
                                ),
                        ),
                ),
        )
        // Row 3: Two spacious launch cards (Solo vs Online)
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .gap(px(12.0))
                .child(
                    action_card("TEK OYUNCU (BOTLARA KARŞI)", "Anında savaşa başla")
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(rgb(0x94a3b8))
                                .child(if app.custom_bots.is_empty() {
                                    format!(
                                        "{} · {} · {} botlar · Drop {}s",
                                        app.selected_mode.label_tr(),
                                        app.selected_map.label_tr(),
                                        app.selected_difficulty.label_tr(),
                                        app.effective_drop_interval_secs()
                                    )
                                } else {
                                    format!(
                                        "{} · {} · {} Özel Bot · Drop {}s",
                                        app.selected_mode.label_tr(),
                                        app.selected_map.label_tr(),
                                        app.custom_bots.len(),
                                        app.effective_drop_interval_secs()
                                    )
                                }),
                        )
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(rgb(0x4ade80))
                                .cursor_pointer()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        this.menu_tab = MenuTab::Bots;
                                        cx.notify();
                                    }),
                                )
                                .child("⚙ Botları (tank, zorluk, takım) özelleştir →"),
                        )
                        .child(div().flex_1())
                        .child(
                            primary_btn("HEMEN BAŞLA", rgb(0x22d3ee), rgb(0x082f49)).on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.start_singleplayer();
                                    cx.notify();
                                }),
                            ),
                        ),
                )
                .child(
                    action_card("ONLİNE OYNA (ARKADAŞLARLA)", "İnternet sunucusu veya yerel oda")
                        .child(
                            div()
                                .text_size(px(11.5))
                                .text_color(rgb(0x94a3b8))
                                .child("Farklı internetlerden oynamak için SUNUCULAR sekmesini kullan; yerel ağ için aşağıdan port aç."),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_end()
                                .gap(px(8.0))
                                .child(div().w(px(110.0)).child(text_field_box(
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
                                    div().flex_1().child(
                                        primary_btn(
                                            "YEREL ODA KUR",
                                            rgb(0x38bdf8),
                                            rgb(0x082f49),
                                        )
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _, _, cx| {
                                                this.host_online_room();
                                                cx.notify();
                                            }),
                                        ),
                                    ),
                                ),
                        )
                        .child(
                            primary_btn(
                                "🌐 ONLINE SUNUCULARA GİT →",
                                rgb(0xf59e0b),
                                rgb(0x1c1205),
                            )
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.menu_tab = MenuTab::Servers;
                                    cx.notify();
                                }),
                            ),
                        ),
                ),
        )
}

// =========================================================================
// TAB 2: TANKLAR (Full-width uncluttered 5 Nations × 6 Tiers Hangar)
// =========================================================================
fn render_garage_tab(app: &IronAngleApp, cx: &mut Context<IronAngleApp>) -> impl IntoElement {
    div()
        .w_full()
        .bg(hex_hsla(0x0d121a, 0.94))
        .border_1()
        .border_color(hex_hsla(0x94a3b8, 0.18))
        .rounded(px(12.0))
        .p(px(14.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(render_tank_selector(
            app,
            app.selected_tank_model,
            false,
            cx,
        ))
        .child(
            div()
                .flex()
                .flex_row()
                .justify_end()
                .child(
                    div().w(px(220.0)).child(
                        primary_btn("OYNA SEKMESİNE DÖN →", rgb(0x22d3ee), rgb(0x082f49))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.menu_tab = MenuTab::Play;
                                    cx.notify();
                                }),
                            ),
                    ),
                ),
        )
}

// =========================================================================
// TAB 3: BOTLAR (Custom Bot Roster: Count, Tank, Difficulty, Team!)
// =========================================================================
fn render_bots_tab(app: &IronAngleApp, cx: &mut Context<IronAngleApp>) -> impl IntoElement {
    div()
        .w_full()
        .bg(hex_hsla(0x0d121a, 0.94))
        .border_1()
        .border_color(hex_hsla(0x4ade80, 0.28))
        .rounded(px(12.0))
        .p(px(14.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(field_label("ÖZEL BOT AYARLARI (EN FAZLA 5 BOT)"))
                        .child(
                            div()
                                .text_size(px(11.0))
                                .text_color(rgb(0x94a3b8))
                                .child("Her botun takımını, zorluğunu, ülkesini ve tank seviyesini ayrı ayrı ayarla."),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            rule_toggle_btn(
                                if app.bot_fill {
                                    "Boş Yerleri Oto Doldur: AÇIK"
                                } else {
                                    "Boş Yerleri Oto Doldur: KAPALI"
                                },
                                app.bot_fill,
                                hex_hsla(0x22c55e, 1.0),
                                true,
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
                            div()
                                .px(px(12.0))
                                .py(px(6.0))
                                .rounded(px(7.0))
                                .cursor_pointer()
                                .bg(hex_hsla(0x22c55e, 0.22))
                                .border_1()
                                .border_color(hex_hsla(0x22c55e, 0.65))
                                .text_size(px(11.0))
                                .font_weight(gpui::FontWeight::EXTRA_BOLD)
                                .text_color(rgb(0x86efac))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _, _, cx| {
                                        this.add_custom_bot();
                                        cx.notify();
                                    }),
                                )
                                .child("+ Bot Ekle"),
                        ),
                ),
        )
        .child(if app.custom_bots.is_empty() {
            div()
                .w_full()
                .py(px(20.0))
                .px(px(14.0))
                .rounded(px(9.0))
                .bg(hex_hsla(0x111722, 0.85))
                .border_1()
                .border_color(hex_hsla(0x94a3b8, 0.16))
                .text_size(px(12.0))
                .text_color(rgb(0x64748b))
                .child("Henüz özel bot eklenmedi. '+ Bot Ekle' ile kendi bot kadronu kurabilir veya 'Oto Bot' açık bırakarak otomatik eşit seviye botlarla oynayabilirsin.")
                .into_any_element()
        } else {
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .children(app.custom_bots.iter().enumerate().map(|(idx, bot)| {
                    let spec = bot.tank_model.spec();
                    let team_accent = match bot.team {
                        Team::Blue => hex_hsla(0x38bdf8, 1.0),
                        Team::Red => hex_hsla(0xf87171, 1.0),
                        Team::Free(_) => hex_hsla(0xfbbf24, 1.0),
                    };
                    let team_lbl = if app.selected_mode.is_team_mode() {
                        match bot.team {
                            Team::Blue => "Mavi Takım",
                            _ => "Kırmızı Takım",
                        }
                    } else {
                        "Serbest (FFA)"
                    };
                    div()
                        .w_full()
                        .px(px(10.0))
                        .py(px(7.5))
                        .rounded(px(8.0))
                        .bg(hex_hsla(0x111722, 0.92))
                        .border_1()
                        .border_color(hex_hsla(0x94a3b8, 0.22))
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
                                .child(
                                    div()
                                        .w(px(62.0))
                                        .text_size(px(12.0))
                                        .font_weight(gpui::FontWeight::EXTRA_BOLD)
                                        .text_color(rgb(0xf8fafc))
                                        .child(bot.name.clone()),
                                )
                                .child(
                                    rule_toggle_btn(team_lbl, true, team_accent, app.selected_mode.is_team_mode())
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
                                    rule_toggle_btn(
                                        &format!("Zorluk: {}", bot.difficulty.label_tr()),
                                        true,
                                        hex_hsla(0xf59e0b, 1.0),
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
                                    rule_toggle_btn(
                                        &format!("Ülke: {}", spec.nation.code()),
                                        true,
                                        nation_accent(spec.nation),
                                        true,
                                    )
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _, _, cx| {
                                            this.cycle_bot_nation(idx);
                                            cx.notify();
                                        }),
                                    ),
                                )
                                .child(
                                    rule_toggle_btn(
                                        &format!("T{} · {}", spec.tier, spec.name),
                                        true,
                                        hex_hsla(0x22d3ee, 1.0),
                                        true,
                                    )
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _, _, cx| {
                                            this.cycle_bot_tier(idx);
                                            cx.notify();
                                        }),
                                    ),
                                ),
                        )
                        .child(
                            div()
                                .px(px(9.0))
                                .py(px(4.5))
                                .rounded(px(6.0))
                                .cursor_pointer()
                                .bg(hex_hsla(0xef4444, 0.18))
                                .border_1()
                                .border_color(hex_hsla(0xef4444, 0.5))
                                .text_size(px(11.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(rgb(0xfca5a5))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _, _, cx| {
                                        this.remove_custom_bot(idx);
                                        cx.notify();
                                    }),
                                )
                                .child("Sil"),
                        )
                }))
                .into_any_element()
        })
}

// =========================================================================
// TAB 4: SUNUCULAR (Dedicated Online Server Browser + Code Join)
// =========================================================================
fn render_servers_tab(app: &IronAngleApp, cx: &mut Context<IronAngleApp>) -> impl IntoElement {
    div()
        .w_full()
        .bg(hex_hsla(0x0d121a, 0.94))
        .border_1()
        .border_color(hex_hsla(0x38bdf8, 0.30))
        .rounded(px(12.0))
        .p(px(14.0))
        .flex()
        .flex_col()
        .gap(px(11.0))
        // Top Server Address + Protocol + Actions
        .child(
            div()
                .flex()
                .flex_row()
                .items_end()
                .gap(px(10.0))
                .child(div().flex_1().child(text_field_box(
                    "DIŞ SUNUCU ADRESİ (IP:PORT — OTOMATİK KAYDEDİLİR)",
                    &app.join_addr_input,
                    "örn. sunucu-ip:7777",
                    app.active_field == Some(ActiveTextField::JoinAddr),
                    app.field_select_all && app.active_field == Some(ActiveTextField::JoinAddr),
                    ActiveTextField::JoinAddr,
                    true,
                    cx,
                )))
                .child(
                    div()
                        .px(px(10.0))
                        .py(px(8.0))
                        .rounded(px(7.0))
                        .cursor_pointer()
                        .bg(hex_hsla(0x1e293b, 0.9))
                        .border_1()
                        .border_color(hex_hsla(0x22d3ee, 0.5))
                        .text_size(px(11.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(0x67e8f9))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.join_protocol = match this.join_protocol {
                                    TransportProtocol::Tcp => TransportProtocol::Udp,
                                    TransportProtocol::Udp => TransportProtocol::Tcp,
                                };
                                cx.notify();
                            }),
                        )
                        .child(match app.join_protocol {
                            TransportProtocol::Tcp => "TCP (Önerilen)",
                            TransportProtocol::Udp => "UDP",
                        }),
                )
                .child(
                    div()
                        .px(px(12.0))
                        .py(px(8.0))
                        .rounded(px(7.0))
                        .cursor_pointer()
                        .bg(hex_hsla(0x38bdf8, 0.22))
                        .border_1()
                        .border_color(hex_hsla(0x38bdf8, 0.6))
                        .text_size(px(11.0))
                        .font_weight(gpui::FontWeight::EXTRA_BOLD)
                        .text_color(rgb(0xbae6fd))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.refresh_room_list();
                                cx.notify();
                            }),
                        )
                        .child(if app.fetching_rooms {
                            "Yenileniyor..."
                        } else {
                            "Listeyi Yenile"
                        }),
                )
                .child(
                    div()
                        .px(px(12.0))
                        .py(px(8.0))
                        .rounded(px(7.0))
                        .cursor_pointer()
                        .bg(hex_hsla(0x22c55e, 0.22))
                        .border_1()
                        .border_color(hex_hsla(0x22c55e, 0.65))
                        .text_size(px(11.0))
                        .font_weight(gpui::FontWeight::EXTRA_BOLD)
                        .text_color(rgb(0x86efac))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.create_remote_room();
                                cx.notify();
                            }),
                        )
                        .child("+ Sunucuda Oda Kur"),
                ),
        )
        // Live Room List
        .child(if app.server_rooms.is_empty() {
            div()
                .w_full()
                .py(px(22.0))
                .px(px(14.0))
                .rounded(px(9.0))
                .bg(hex_hsla(0x0b1017, 0.88))
                .border_1()
                .border_color(hex_hsla(0x94a3b8, 0.16))
                .flex()
                .flex_col()
                .gap(px(5.0))
                .child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(rgb(0x94a3b8))
                        .child("Açık oda bulunamadı veya liste henüz yenilenmedi."),
                )
                .child(
                    div()
                        .text_size(px(11.0))
                        .text_color(rgb(0x64748b))
                        .child("Not: Dış sunucuda güncel 'iron-angle-server.exe' çalışıyor olmalı. '+ Sunucuda Oda Kur' ile açılan odalar burada anında görünür (TCP/UDP otomatik yedekli)."),
                )
                .into_any_element()
        } else {
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .children(app.server_rooms.iter().take(8).cloned().map(|room| {
                    let joinable = !room.in_match && room.player_count < room.max_players;
                    let room_for_click = room.clone();
                    div()
                        .w_full()
                        .px(px(12.0))
                        .py(px(8.0))
                        .rounded(px(8.0))
                        .bg(hex_hsla(0x0b1017, 0.94))
                        .border_1()
                        .border_color(if joinable {
                            hex_hsla(0x38bdf8, 0.42)
                        } else {
                            hex_hsla(0x94a3b8, 0.18)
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
                                .child(pill_badge(&room.room_code, hex_hsla(0x22d3ee, 1.0)))
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .font_weight(gpui::FontWeight::EXTRA_BOLD)
                                        .text_color(rgb(0xf8fafc))
                                        .child(format!("{}'in Odası", room.host_name)),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.0))
                                        .text_color(rgb(0x94a3b8))
                                        .child(format!(
                                            "{} · {} · {}/{}",
                                            room.mode.label_tr(),
                                            room.map.label_tr(),
                                            room.player_count,
                                            room.max_players,
                                        )),
                                ),
                        )
                        .child(if joinable {
                            div()
                                .px(px(12.0))
                                .py(px(5.0))
                                .rounded(px(6.0))
                                .cursor_pointer()
                                .bg(hex_hsla(0xf59e0b, 0.24))
                                .border_1()
                                .border_color(hex_hsla(0xf59e0b, 0.7))
                                .text_size(px(11.0))
                                .font_weight(gpui::FontWeight::BLACK)
                                .text_color(rgb(0xfde68a))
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
                            div()
                                .px(px(9.0))
                                .py(px(4.0))
                                .rounded(px(6.0))
                                .bg(hex_hsla(0x475569, 0.25))
                                .text_size(px(10.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(rgb(0x94a3b8))
                                .child(if room.in_match { "MAÇTA" } else { "DOLU" })
                                .into_any_element()
                        })
                }))
                .into_any_element()
        })
        // Bottom Row: Direct Room Code Join
        .child(
            div()
                .flex()
                .flex_row()
                .items_end()
                .gap(px(10.0))
                .child(div().w(px(220.0)).child(text_field_box(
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
                    div().w(px(180.0)).child(
                        primary_btn("KODLA KATIL", rgb(0xf59e0b), rgb(0x1c1205)).on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                this.join_online_room();
                                cx.notify();
                            }),
                        ),
                    ),
                ),
        )
}
