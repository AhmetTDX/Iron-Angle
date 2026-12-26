use game_core::protocol::{ClientMessage, Difficulty, GameMode, LobbyState, Team};
use gpui::prelude::*;
use gpui::{div, px, rgb, Context, Hsla, IntoElement, MouseButton};

use crate::canvas_25d::{hex_hsla, team_accent_color};
use crate::net_client::TransportProtocol;
use crate::{ActiveTextField, CopiedTarget, IronAngleApp};

pub fn render_main_menu(
    app: &IronAngleApp,
    is_fullscreen: bool,
    cx: &mut Context<IronAngleApp>,
) -> impl IntoElement {
    div()
        .size_full()
        .bg(rgb(0x0b0f14))
        .flex()
        .items_center()
        .justify_center()
        .p(px(16.0))
        .child(
            div()
                .w(px(840.0))
                .bg(hex_hsla(0x111720, 0.98))
                .border_1()
                .border_color(hex_hsla(0x94a3b8, 0.26))
                .rounded(px(16.0))
                .p(px(20.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                // Header with Fullscreen button
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .items_start()
                        .justify_between()
                        .child(div().w(px(116.0)))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap(px(5.0))
                                .child(pill_badge(
                                    "2.5D TAKTİKSEL ZIRH & SEKTİRME ARENASI",
                                    hex_hsla(0x22d3ee, 1.0),
                                ))
                                .child(
                                    div()
                                        .text_size(px(28.0))
                                        .font_weight(gpui::FontWeight::BLACK)
                                        .text_color(rgb(0xf8fafc))
                                        .child("IRON ANGLE"),
                                ),
                        )
                        .child(fullscreen_toggle_btn(is_fullscreen, cx)),
                )
                .child(
                    div()
                        .w_full()
                        .text_center()
                        .text_size(px(12.5))
                        .text_color(rgb(0x94a3b8))
                        .child("Gövdeni 35°–42° elmas açısına çevir, düşman AP mermilerini sektir, arkadaşlarınla online kapış!"),
                )
                // Tactical 3-card strip
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .gap(px(10.0))
                        .child(tip_box(
                            "ELMAS AÇI (35°–42°)",
                            "105mm ön zırhı ~140mm efektif kalınlığa çıkarıp mermi sektirir.",
                            hex_hsla(0x22d3ee, 1.0),
                        ))
                        .child(tip_box(
                            "OTO-SEKTİRME (64°+)",
                            "64° üzeri açılar efektif kalınlıktan bağımsız kesin sektirir.",
                            hex_hsla(0xf59e0b, 1.0),
                        ))
                        .child(tip_box(
                            "ARKA KRİTİK (1.25x)",
                            "32mm arka motor kapağına isabetler 300 kritik hasar vurur!",
                            hex_hsla(0xf87171, 1.0),
                        )),
                )
                // Player Name + Mode + Difficulty Config Row
                .child(
                    div()
                        .w_full()
                        .bg(hex_hsla(0x0d121a, 0.9))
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
                                .gap(px(14.0))
                                .child(
                                    div().w(px(230.0)).child(text_field_box(
                                        "OYUNCU ADI",
                                        &app.player_name,
                                        "Komutan",
                                        app.active_field == Some(ActiveTextField::PlayerName),
                                        app.field_select_all && app.active_field == Some(ActiveTextField::PlayerName),
                                        ActiveTextField::PlayerName,
                                        false,
                                        cx,
                                    )),
                                )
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
                                                .gap(px(8.0))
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
                                                    "Herkes Tek (FFA)",
                                                    GameMode::FreeForAll,
                                                    app.selected_mode,
                                                    cx,
                                                )),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(12.0))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(field_label("BOT ZORLUĞU:"))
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
                                        .px(px(10.0))
                                        .py(px(6.0))
                                        .rounded(px(7.0))
                                        .cursor_pointer()
                                        .bg(if app.bot_fill {
                                            hex_hsla(0x22c55e, 0.18)
                                        } else {
                                            hex_hsla(0x1e293b, 0.85)
                                        })
                                        .border_1()
                                        .border_color(if app.bot_fill {
                                            hex_hsla(0x22c55e, 0.5)
                                        } else {
                                            hex_hsla(0x94a3b8, 0.25)
                                        })
                                        .text_size(px(11.5))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(if app.bot_fill {
                                            rgb(0x4ade80)
                                        } else {
                                            rgb(0x94a3b8)
                                        })
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _, _, cx| {
                                                this.bot_fill = !this.bot_fill;
                                                cx.notify();
                                            }),
                                        )
                                        .child(if app.bot_fill {
                                            "Boş Slotları Botla Doldur: AÇIK"
                                        } else {
                                            "Boş Slotları Botla Doldur: KAPALI"
                                        }),
                                ),
                        ),
                )
                // 3 Action Columns: Quick Solo | Host Room | Join Room
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .gap(px(12.0))
                        // 1. Singleplayer
                        .child(
                            action_card("HIZLI TEK OYUNCU", "Anında botlara karşı savaş")
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .text_color(rgb(0x94a3b8))
                                        .child(format!(
                                            "Seçili mod ({}) ve {} botlarla hemen başla.",
                                            app.selected_mode.label_tr(),
                                            app.selected_difficulty.label_tr()
                                        )),
                                )
                                .child(div().flex_1())
                                .child(
                                    primary_btn("HEMEN BAŞLA", rgb(0x22d3ee), rgb(0x082f49))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _, _, cx| {
                                                this.start_singleplayer();
                                                cx.notify();
                                            }),
                                        ),
                                ),
                        )
                        // 2. Host Online Room
                        .child(
                            action_card("ODA KUR (ONLİNE)", "UDP & TCP sunucu aç, playit.gg ile paylaş")
                                .child(text_field_box(
                                    "PORT (UDP & TCP)",
                                    &app.host_port_input,
                                    "7777",
                                    app.active_field == Some(ActiveTextField::HostPort),
                                    app.field_select_all && app.active_field == Some(ActiveTextField::HostPort),
                                    ActiveTextField::HostPort,
                                    false,
                                    cx,
                                ))
                                .child(
                                    div()
                                        .text_size(px(10.5))
                                        .text_color(rgb(0x64748b))
                                        .child(format!(
                                            "playit.gg UDP tüneli → 127.0.0.1:{}",
                                            if app.host_port_input.trim().is_empty() {
                                                "7777"
                                            } else {
                                                app.host_port_input.trim()
                                            }
                                        )),
                                )
                                .child(div().flex_1())
                                .child(
                                    primary_btn("ODA KUR", rgb(0x38bdf8), rgb(0x082f49))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _, _, cx| {
                                                this.host_online_room();
                                                cx.notify();
                                            }),
                                        ),
                                ),
                        )
                        // 3. Join Online Room
                        .child(
                            action_card("ODAYA KATIL", "playit.gg / LAN adresi ve oda koduyla gir")
                                .child(text_field_box(
                                    "SUNUCU ADRESİ (IP:PORT)",
                                    &app.join_addr_input,
                                    "örn. xxx.ply.gg:12345",
                                    app.active_field == Some(ActiveTextField::JoinAddr),
                                    app.field_select_all && app.active_field == Some(ActiveTextField::JoinAddr),
                                    ActiveTextField::JoinAddr,
                                    true,
                                    cx,
                                ))
                                .child(text_field_box(
                                    "ODA KODU",
                                    &app.join_code_input,
                                    "IRON42",
                                    app.active_field == Some(ActiveTextField::JoinCode),
                                    app.field_select_all && app.active_field == Some(ActiveTextField::JoinCode),
                                    ActiveTextField::JoinCode,
                                    true,
                                    cx,
                                ))
                                .child(
                                    div()
                                        .w_full()
                                        .px(px(10.0))
                                        .py(px(6.0))
                                        .rounded(px(7.0))
                                        .cursor_pointer()
                                        .text_center()
                                        .bg(if app.join_protocol == TransportProtocol::Udp {
                                            hex_hsla(0x22d3ee, 0.16)
                                        } else {
                                            hex_hsla(0x1e293b, 0.85)
                                        })
                                        .border_1()
                                        .border_color(if app.join_protocol == TransportProtocol::Udp {
                                            hex_hsla(0x22d3ee, 0.5)
                                        } else {
                                            hex_hsla(0x94a3b8, 0.3)
                                        })
                                        .text_size(px(11.0))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(if app.join_protocol == TransportProtocol::Udp {
                                            rgb(0x67e8f9)
                                        } else {
                                            rgb(0xcbd5e1)
                                        })
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _, _, cx| {
                                                this.join_protocol = match this.join_protocol {
                                                    TransportProtocol::Udp => TransportProtocol::Tcp,
                                                    TransportProtocol::Tcp => TransportProtocol::Udp,
                                                };
                                                cx.notify();
                                            }),
                                        )
                                        .child(match app.join_protocol {
                                            TransportProtocol::Udp => "Protokol: UDP (playit.gg)",
                                            TransportProtocol::Tcp => "Protokol: TCP (WS)",
                                        }),
                                )
                                .child(
                                    primary_btn("ODAYA KATIL", rgb(0xf59e0b), rgb(0x1c1205))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _, _, cx| {
                                                this.join_online_room();
                                                cx.notify();
                                            }),
                                        ),
                                ),
                        ),
                )
                // Status / Error Banner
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
                            .text_size(px(12.5))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(if app.status_is_error {
                                rgb(0xfca5a5)
                            } else {
                                rgb(0xbae6fd)
                            })
                            .child(msg),
                    )
                }),
        )
}

pub fn render_lobby_waiting_room(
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
        .bg(rgb(0x0b0f14))
        .flex()
        .items_center()
        .justify_center()
        .p(px(20.0))
        .child(
            div()
                .w(px(800.0))
                .bg(hex_hsla(0x111720, 0.98))
                .border_1()
                .border_color(hex_hsla(0x94a3b8, 0.28))
                .rounded(px(18.0))
                .p(px(24.0))
                .flex()
                .flex_col()
                .gap(px(15.0))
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
                                                            "playit.gg UDP tüneli → 127.0.0.1:{port}"
                                                        )),
                                                )
                                            }),
                                    )
                                }),
                        ),
                )
                // Room Settings Bar (Host editable / Guest read-only)
                .child(
                    div()
                        .bg(hex_hsla(0x0d121a, 0.92))
                        .border_1()
                        .border_color(hex_hsla(0x94a3b8, 0.2))
                        .rounded(px(10.0))
                        .p(px(12.0))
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
                                .child(lobby_diff_btn("Kolay", Difficulty::Easy, lobby, is_host, cx))
                                .child(lobby_diff_btn("Orta", Difficulty::Medium, lobby, is_host, cx))
                                .child(lobby_diff_btn("Zor", Difficulty::Hard, lobby, is_host, cx))
                                .child({
                                    let mut next_cfg = lobby.config.clone();
                                    next_cfg.bot_fill = !next_cfg.bot_fill;
                                    let btn = div()
                                        .px(px(9.0))
                                        .py(px(5.0))
                                        .rounded(px(6.0))
                                        .bg(if lobby.config.bot_fill {
                                            hex_hsla(0x22c55e, 0.18)
                                        } else {
                                            hex_hsla(0x1e293b, 0.85)
                                        })
                                        .border_1()
                                        .border_color(if lobby.config.bot_fill {
                                            hex_hsla(0x22c55e, 0.5)
                                        } else {
                                            hex_hsla(0x94a3b8, 0.25)
                                        })
                                        .text_size(px(11.0))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(if lobby.config.bot_fill {
                                            rgb(0x4ade80)
                                        } else {
                                            rgb(0x94a3b8)
                                        })
                                        .child(if lobby.config.bot_fill {
                                            "Bot Doldur: AÇIK"
                                        } else {
                                            "Bot Doldur: KAPALI"
                                        });
                                    if is_host {
                                        btn.cursor_pointer().on_mouse_down(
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
                                }),
                        ),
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

fn tip_box(title: &str, body: &str, accent: Hsla) -> gpui::Div {
    div()
        .flex_1()
        .min_w_0()
        .bg(accent.opacity(0.08))
        .border_1()
        .border_color(accent.opacity(0.35))
        .rounded(px(9.0))
        .p(px(10.0))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .text_size(px(11.0))
                .font_weight(gpui::FontWeight::EXTRA_BOLD)
                .text_color(accent)
                .child(title.to_string()),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(rgb(0xcbd5e1))
                .child(body.to_string()),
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
