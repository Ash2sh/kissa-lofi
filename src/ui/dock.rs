use crate::models::{DockModuleSpec, DockTier};
use crate::ui::icons::{
    paint_dock_icon, paint_more_dots, paint_next, paint_play_pause, paint_prev, paint_speaker,
};
use crate::ui::popovers::format_clock;
use crate::ui::theme::{
    body, elevated_glass_frame, glass_frame, paint_top_specular, semibold, ACCENT_AMBER,
    ACCENT_AMBER_BG, ACCENT_AMBER_BORDER, ACCENT_AMBER_LIGHT, ACCENT_ROSE, BORDER_SUBTLE,
    GLASS_CARD, GLASS_CARD_HOVER, TEXT_DARK, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::ui::widgets::volume_eq_slider;
use egui::{
    Align, Align2, Color32, CornerRadius, Layout, Margin, Order, Pos2, Rect, Sense, Stroke, Ui,
    Vec2,
};

pub struct DockViewState<'a> {
    pub playing: bool,
    pub volume: f32,
    pub muted: bool,
    pub modules: &'a [DockModuleSpec],
    pub active_module_id: Option<&'a str>,
    pub active_sounds_count: usize,
    pub focus_active: bool,
    pub sleep_active: bool,
    pub hud_alpha: f32,
    pub meter_bands: [f32; 8],
    pub show_visualizer: bool,
    pub compact_dock: bool,
    pub more_tray_open: bool,
    pub local_progress: Option<(f32, f32)>,
}

#[derive(Default)]
pub struct DockEvents {
    pub toggle_play: bool,
    pub prev_clicked: bool,
    pub next_clicked: bool,
    pub toggle_mute: bool,
    pub new_volume: Option<f32>,
    pub seek_secs: Option<f32>,
    pub clicked_module: Option<DockModuleSpec>,
    pub toggle_more_tray: bool,
    pub open_plugin_manager: bool,
    pub open_audio_menu: bool,
}

pub fn show_dock(ctx: &egui::Context, state: &DockViewState<'_>) -> DockEvents {
    let mut events = DockEvents::default();

    let mut primary_mods: Vec<&DockModuleSpec> = Vec::new();
    let mut overflow_mods: Vec<&DockModuleSpec> = Vec::new();
    let mut wasm_inline_count = 0usize;

    for m in state.modules {
        if !state.compact_dock {
            primary_mods.push(m);
        } else if m.panel_kind == "plugin" {
            if wasm_inline_count < 2 {
                wasm_inline_count += 1;
                primary_mods.push(m);
            } else {
                overflow_mods.push(m);
            }
        } else if m.tier == DockTier::Primary {
            primary_mods.push(m);
        } else {
            overflow_mods.push(m);
        }
    }

    let overflow_has_active = overflow_mods
        .iter()
        .any(|m| state.active_module_id == Some(m.id.as_str()));
    let overflow_has_sleep = state.sleep_active && overflow_mods.iter().any(|m| m.id == "sleep");

    // Optional horizontal "More Tools" flyout tray above the dock capsule
    if state.more_tray_open && !overflow_mods.is_empty() {
        egui::Area::new(egui::Id::new("kissa_more_tray"))
            .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -84.0))
            .order(Order::Foreground)
            .show(ctx, |ui| {
                let tray_resp = elevated_glass_frame(14, Margin::symmetric(10, 7)).show(ui, |ui| {
                    ui.horizontal_centered(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        for m in &overflow_mods {
                            let is_active = state.active_module_id == Some(m.id.as_str());
                            let btn_resp = egui::Frame::new()
                                .fill(if is_active {
                                    ACCENT_AMBER_BG
                                } else {
                                    GLASS_CARD
                                })
                                .stroke(Stroke::new(
                                    1.0_f32,
                                    if is_active {
                                        ACCENT_AMBER_BORDER
                                    } else {
                                        Color32::TRANSPARENT
                                    },
                                ))
                                .corner_radius(CornerRadius::same(9))
                                .inner_margin(Margin::symmetric(9, 5))
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing.x = 5.0;
                                    let (ir, _) =
                                        ui.allocate_exact_size(Vec2::splat(15.0), Sense::hover());
                                    let fg = if is_active {
                                        ACCENT_AMBER_LIGHT
                                    } else {
                                        TEXT_PRIMARY
                                    };
                                    paint_dock_icon(ui.painter(), ir.center(), &m.icon, fg);
                                    ui.label(if is_active {
                                        semibold(&m.label, 11.5, ACCENT_AMBER_LIGHT)
                                    } else {
                                        body(&m.label, 11.5, TEXT_PRIMARY)
                                    });
                                    if m.id == "sleep" && state.sleep_active {
                                        let (dr, _) = ui
                                            .allocate_exact_size(Vec2::splat(6.0), Sense::hover());
                                        ui.painter().circle_filled(
                                            dr.center(),
                                            2.8_f32,
                                            ACCENT_ROSE,
                                        );
                                    }
                                })
                                .response
                                .interact(Sense::click());
                            let tip = match &m.shortcut {
                                Some(k) => format!("{} ({})", m.label, k),
                                None => format!("{} (Wasm Plugin)", m.label),
                            };
                            if btn_resp.on_hover_text(tip).clicked() {
                                events.clicked_module = Some((*m).clone());
                            }
                        }

                        // Subtle divider + Plugin Manager (G)
                        let (div_r, _) =
                            ui.allocate_exact_size(Vec2::new(1.0, 20.0), Sense::hover());
                        ui.painter().rect_filled(div_r, 0.0, BORDER_SUBTLE);

                        let pm_resp = egui::Frame::new()
                            .fill(GLASS_CARD_HOVER)
                            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                            .corner_radius(CornerRadius::same(9))
                            .inner_margin(Margin::symmetric(9, 5))
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.x = 5.0;
                                let (ir, _) =
                                    ui.allocate_exact_size(Vec2::splat(15.0), Sense::hover());
                                paint_dock_icon(ui.painter(), ir.center(), "plugins", ACCENT_AMBER);
                                ui.label(body("Plugins", 11.5, TEXT_SECONDARY));
                            })
                            .response
                            .interact(Sense::click())
                            .on_hover_text("Open Plugin Manager (G)");
                        if pm_resp.clicked() {
                            events.open_plugin_manager = true;
                        }
                    });
                });
                paint_top_specular(ui.painter(), tray_resp.response.rect, 14.0);
            });
    }

    // Main Bottom-Center Floating Capsule Dock
    egui::Area::new(egui::Id::new("kissa_bottom_dock"))
        .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -18.0))
        .order(Order::Foreground)
        .show(ctx, |ui| {
            ui.multiply_opacity(state.hud_alpha);
            let frame_resp = glass_frame(22, Margin::symmetric(14, 8)).show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;

                    // Optional subtle local track scrub hairline along top edge of capsule
                    if let Some((cur, dur)) = state.local_progress {
                        if dur > 0.5 {
                            let scrub_w = ui.available_width().max(240.0);
                            let (scrub_r, scrub_resp) = ui.allocate_exact_size(
                                Vec2::new(scrub_w, 6.0),
                                Sense::click_and_drag(),
                            );
                            let frac = (cur / dur).clamp(0.0, 1.0);
                            let line_h = if scrub_resp.hovered() || scrub_resp.dragged() {
                                4.0_f32
                            } else {
                                2.2_f32
                            };
                            let bar = Rect::from_center_size(
                                scrub_r.center(),
                                Vec2::new(scrub_r.width(), line_h),
                            );
                            ui.painter().rect_filled(
                                bar,
                                CornerRadius::same(2),
                                Color32::from_rgba_unmultiplied(255, 246, 234, 24),
                            );
                            ui.painter().rect_filled(
                                Rect::from_min_size(
                                    bar.left_top(),
                                    Vec2::new(bar.width() * frac, line_h),
                                ),
                                CornerRadius::same(2),
                                ACCENT_AMBER,
                            );
                            if (scrub_resp.clicked() || scrub_resp.dragged()) && bar.width() > 1.0 {
                                if let Some(pos) = scrub_resp.interact_pointer_pos() {
                                    let t = ((pos.x - bar.left()) / bar.width()).clamp(0.0, 1.0);
                                    events.seek_secs = Some(t * dur);
                                }
                            }
                            scrub_resp.on_hover_text(format!(
                                "Seek · {} / {}",
                                format_clock(cur as u32),
                                format_clock(dur as u32)
                            ));
                        }
                    }

                    ui.horizontal_centered(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;

                        // 1. Transport Cluster: Prev · Play/Pause (1.35x) · Next
                        if transport_icon_btn(ui, 28.0, "Previous (P / Left)", paint_prev).clicked()
                        {
                            events.prev_clicked = true;
                        }

                        let (play_rect, play_resp) =
                            ui.allocate_exact_size(Vec2::splat(38.0), Sense::click());
                        if state.playing {
                            ui.painter().circle_stroke(
                                play_rect.center(),
                                20.5_f32,
                                Stroke::new(
                                    1.2_f32,
                                    Color32::from_rgba_unmultiplied(244, 169, 80, 95),
                                ),
                            );
                        }
                        let play_bg = if play_resp.hovered() {
                            ACCENT_AMBER_LIGHT
                        } else {
                            TEXT_PRIMARY
                        };
                        ui.painter()
                            .circle_filled(play_rect.center(), 18.5_f32, play_bg);
                        paint_play_pause(
                            ui.painter(),
                            play_rect.center(),
                            state.playing,
                            TEXT_DARK,
                        );
                        if play_resp
                            .on_hover_text(if state.playing {
                                "Pause (Space)"
                            } else {
                                "Play (Space)"
                            })
                            .clicked()
                        {
                            events.toggle_play = true;
                        }

                        if transport_icon_btn(ui, 28.0, "Next (N / Right)", paint_next).clicked() {
                            events.next_clicked = true;
                        }

                        // 2. Mute All + Volume Slider Fused with Live Spectrum
                        ui.add_space(2.0);
                        let is_muted = state.muted || state.volume <= 0.01;
                        let (mute_rect, mute_resp) =
                            ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                        let mute_fg = if is_muted {
                            ACCENT_ROSE
                        } else if mute_resp.hovered() {
                            TEXT_PRIMARY
                        } else {
                            TEXT_SECONDARY
                        };
                        paint_speaker(ui.painter(), mute_rect, is_muted, mute_fg);
                        let mute_resp =
                            mute_resp.on_hover_text("Mute All (M) · Right-click for Output Device");
                        if mute_resp.clicked() {
                            events.toggle_mute = true;
                        }
                        if mute_resp.secondary_clicked() {
                            events.open_audio_menu = true;
                        }

                        let mut vol = state.volume;
                        if volume_eq_slider(
                            ui,
                            &mut vol,
                            state.muted,
                            state.playing,
                            &state.meter_bands,
                            state.show_visualizer,
                        )
                        .changed()
                        {
                            events.new_volume = Some(vol);
                        }

                        // Subtle vertical divider
                        ui.add_space(2.0);
                        let (div_rect, _) =
                            ui.allocate_exact_size(Vec2::new(1.0, 26.0), Sense::hover());
                        ui.painter().rect_filled(div_rect, 0.0, BORDER_SUBTLE);
                        ui.add_space(2.0);

                        // 3. Dynamic Unified Dock Plugin Buttons (from PluginRegistrySnapshot)
                        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            for module in &primary_mods {
                                let is_active = state.active_module_id == Some(module.id.as_str());
                                let (btn_rect, resp) =
                                    ui.allocate_exact_size(Vec2::splat(38.0), Sense::click());

                                let bg = if is_active {
                                    ACCENT_AMBER_BG
                                } else if resp.hovered() {
                                    GLASS_CARD_HOVER
                                } else {
                                    Color32::TRANSPARENT
                                };
                                if bg != Color32::TRANSPARENT {
                                    ui.painter()
                                        .rect_filled(btn_rect, CornerRadius::same(11), bg);
                                }
                                if is_active {
                                    ui.painter().rect_stroke(
                                        btn_rect,
                                        CornerRadius::same(11),
                                        Stroke::new(1.0_f32, ACCENT_AMBER_BORDER),
                                        egui::StrokeKind::Inside,
                                    );
                                }

                                let fg = if is_active {
                                    ACCENT_AMBER_LIGHT
                                } else if resp.hovered() {
                                    TEXT_PRIMARY
                                } else {
                                    TEXT_SECONDARY
                                };
                                paint_dock_icon(ui.painter(), btn_rect.center(), &module.icon, fg);

                                // Consistent Warm Jazz Kissa active indicators
                                if module.id == "sounds" && state.active_sounds_count > 0 {
                                    let badge_c =
                                        Pos2::new(btn_rect.right() - 7.0, btn_rect.top() + 7.5);
                                    ui.painter().circle_filled(badge_c, 6.2_f32, ACCENT_AMBER);
                                    ui.painter().text(
                                        badge_c,
                                        Align2::CENTER_CENTER,
                                        state.active_sounds_count.to_string(),
                                        egui::FontId::monospace(8.5),
                                        TEXT_DARK,
                                    );
                                } else if module.panel_kind == "plugin" {
                                    ui.painter().circle_filled(
                                        Pos2::new(btn_rect.right() - 7.0, btn_rect.top() + 7.0),
                                        2.8_f32,
                                        ACCENT_ROSE,
                                    );
                                } else if (module.id == "focus" && state.focus_active)
                                    || (module.id == "sleep" && state.sleep_active)
                                {
                                    ui.painter().circle_filled(
                                        Pos2::new(btn_rect.right() - 7.0, btn_rect.top() + 7.0),
                                        2.8_f32,
                                        ACCENT_AMBER,
                                    );
                                }

                                let tip = match &module.shortcut {
                                    Some(k) => format!("{} ({})", module.label, k),
                                    None => format!("{} (Wasm Plugin)", module.label),
                                };
                                if resp.on_hover_text(tip).clicked() {
                                    events.clicked_module = Some((*module).clone());
                                }
                            }

                            if !overflow_mods.is_empty() {
                                let active = state.more_tray_open || overflow_has_active;
                                let (more_rect, more_resp) =
                                    ui.allocate_exact_size(Vec2::splat(38.0), Sense::click());
                                let bg = if active {
                                    ACCENT_AMBER_BG
                                } else if more_resp.hovered() {
                                    GLASS_CARD_HOVER
                                } else {
                                    Color32::TRANSPARENT
                                };
                                if bg != Color32::TRANSPARENT {
                                    ui.painter()
                                        .rect_filled(more_rect, CornerRadius::same(11), bg);
                                }
                                if active {
                                    ui.painter().rect_stroke(
                                        more_rect,
                                        CornerRadius::same(11),
                                        Stroke::new(1.0_f32, ACCENT_AMBER_BORDER),
                                        egui::StrokeKind::Inside,
                                    );
                                }
                                let fg = if active {
                                    ACCENT_AMBER_LIGHT
                                } else if more_resp.hovered() {
                                    TEXT_PRIMARY
                                } else {
                                    TEXT_SECONDARY
                                };
                                paint_more_dots(ui.painter(), more_rect.center(), fg);
                                if overflow_has_sleep {
                                    ui.painter().circle_filled(
                                        Pos2::new(more_rect.right() - 7.0, more_rect.top() + 7.0),
                                        2.8_f32,
                                        ACCENT_ROSE,
                                    );
                                }
                                if more_resp
                                    .on_hover_text("More Tools (EQ, Sleep, History, Share, Keys)")
                                    .clicked()
                                {
                                    events.toggle_more_tray = true;
                                }
                            }
                        });
                    });
                });
            });
            paint_top_specular(ui.painter(), frame_resp.response.rect, 22.0);
        });

    events
}

fn transport_icon_btn<F>(ui: &mut Ui, size: f32, tip: &str, paint_fn: F) -> egui::Response
where
    F: FnOnce(&egui::Painter, Pos2, Color32),
{
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    if resp.hovered() {
        ui.painter()
            .circle_filled(rect.center(), size * 0.48, GLASS_CARD_HOVER);
    }
    let fg = if resp.hovered() {
        TEXT_PRIMARY
    } else {
        TEXT_SECONDARY
    };
    paint_fn(ui.painter(), rect.center(), fg);
    resp.on_hover_text(tip)
}
