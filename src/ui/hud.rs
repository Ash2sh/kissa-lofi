use crate::ui::icons::{
    paint_chevron, paint_close, paint_dock_icon, paint_eco_leaf, paint_eye, paint_fullscreen,
    paint_menu, paint_pin, paint_play_pause, paint_vinyl_disc,
};
use crate::ui::popovers::format_clock;
use crate::ui::theme::{
    body, elevated_glass_frame, glass_frame, mono, paint_top_specular, semibold, ACCENT_AMBER,
    ACCENT_AMBER_BG, ACCENT_AMBER_BORDER, ACCENT_AMBER_LIGHT, ACCENT_ROSE, BORDER_SUBTLE,
    GLASS_CARD, GLASS_CARD_HOVER, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::ui::widgets::{
    circular_timer_ring, glass_circle_btn, icon_small_btn, pill_toggle, section_label,
};
use crate::ui::{ActivePanel, KissaApp};
use chrono::Local;
use egui::{
    Align, Align2, Color32, CornerRadius, Frame, Layout, Margin, Order, Pos2, Rect, RichText,
    ScrollArea, Sense, Stroke, Ui, Vec2, ViewportCommand,
};

pub fn show_top_hud(ctx: &egui::Context, app: &mut KissaApp) {
    let alpha = app.hud_alpha;

    // 1. Top-Left Ambient Clock, Quick Room Switcher, & Active Timers
    egui::Area::new(egui::Id::new("kissa_top_left"))
        .anchor(Align2::LEFT_TOP, Vec2::new(20.0, 16.0))
        .order(Order::Foreground)
        .show(ctx, |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;

                    if app.config.show_clock {
                        let now = Local::now();
                        let time_str = if app.config.clock_24h {
                            now.format("%H:%M").to_string()
                        } else {
                            now.format("%l:%M %p").to_string().trim().to_string()
                        };
                        ui.scope(|ui| {
                            ui.multiply_opacity(alpha.max(0.58));
                            let resp = ui
                                .add(
                                    egui::Label::new(mono(&time_str, 15.0, TEXT_PRIMARY))
                                        .sense(Sense::click()),
                                )
                                .on_hover_text("Click to toggle 12h / 24h clock");
                            if resp.clicked() {
                                app.config.clock_24h = !app.config.clock_24h;
                                app.save_config();
                            }
                        });
                    }

                    // Quiet hoverable room quick-cycler (V shortcut)
                    ui.scope(|ui| {
                        ui.multiply_opacity(alpha);
                        Frame::new()
                            .fill(Color32::from_rgba_unmultiplied(18, 15, 24, 155))
                            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                            .corner_radius(CornerRadius::same(99))
                            .inner_margin(Margin::symmetric(8, 3))
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                let (prev_r, prev_resp) =
                                    ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
                                paint_chevron(
                                    ui.painter(),
                                    prev_r.center(),
                                    false,
                                    if prev_resp.hovered() {
                                        ACCENT_AMBER_LIGHT
                                    } else {
                                        TEXT_SECONDARY
                                    },
                                );
                                if prev_resp.on_hover_text("Previous Visual").clicked() {
                                    app.cycle_visual(-1);
                                }

                                let lbl_resp = ui
                                    .add(
                                        egui::Label::new(body(
                                            &app.config.visual.label,
                                            11.5,
                                            TEXT_SECONDARY,
                                        ))
                                        .sense(Sense::click()),
                                    )
                                    .on_hover_text("Open Visuals (3)");
                                if lbl_resp.clicked() {
                                    app.toggle_dock_by_id("visuals");
                                }

                                let (next_r, next_resp) =
                                    ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
                                paint_chevron(
                                    ui.painter(),
                                    next_r.center(),
                                    true,
                                    if next_resp.hovered() {
                                        ACCENT_AMBER_LIGHT
                                    } else {
                                        TEXT_SECONDARY
                                    },
                                );
                                if next_resp.on_hover_text("Next Visual (V)").clicked() {
                                    app.cycle_visual(1);
                                }
                            });
                    });
                });

                // Live timer pills stay legible even when dock fades softly
                if app.focus_running || app.sleep_running {
                    ui.scope(|ui| {
                        ui.multiply_opacity(alpha.max(0.75));
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if app.focus_running {
                                let total = if app.focus_is_break {
                                    app.config.break_minutes.max(1) * 60
                                } else {
                                    app.config.focus_minutes.max(1) * 60
                                };
                                let prog = 1.0
                                    - (app.focus_remaining_sec as f32 / total as f32)
                                        .clamp(0.0, 1.0);
                                let phase = if app.focus_is_break { "Break" } else { "Focus" };
                                if timer_badge_pill(
                                    ui,
                                    &format!("{phase} {}", format_clock(app.focus_remaining_sec)),
                                    prog,
                                    ACCENT_AMBER,
                                ) {
                                    app.toggle_dock_by_id("focus");
                                }
                            }
                            if app.sleep_running {
                                let total = app.sleep_total_sec.max(1);
                                let prog = 1.0
                                    - (app.sleep_remaining_sec as f32 / total as f32)
                                        .clamp(0.0, 1.0);
                                if timer_badge_pill(
                                    ui,
                                    &format!("Sleep {}", format_clock(app.sleep_remaining_sec)),
                                    prog,
                                    ACCENT_ROSE,
                                ) {
                                    app.toggle_dock_by_id("sleep");
                                }
                            }
                        });
                    });
                }
            });
        });

    // 2. Top-Right Utility Trio + Overflow Menu
    egui::Area::new(egui::Id::new("kissa_top_right"))
        .anchor(Align2::RIGHT_TOP, Vec2::new(-20.0, 16.0))
        .order(Order::Foreground)
        .show(ctx, |ui| {
            ui.multiply_opacity(alpha);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if glass_circle_btn(
                    ui,
                    32.0,
                    app.config.visual_fx.low_power_mode,
                    "Low-Power Mode (L)",
                    paint_eco_leaf,
                )
                .clicked()
                {
                    app.toggle_low_power();
                }
                if glass_circle_btn(ui, 32.0, false, "Cinema / Hide HUD (H)", paint_eye).clicked() {
                    app.toggle_hud();
                }
                let is_fs = app.fullscreen;
                if glass_circle_btn(ui, 32.0, is_fs, "Fullscreen (F)", |p, c, col| {
                    paint_fullscreen(p, c, is_fs, col);
                })
                .clicked()
                {
                    app.fullscreen = !app.fullscreen;
                    ctx.send_viewport_cmd(ViewportCommand::Fullscreen(app.fullscreen));
                }
                if glass_circle_btn(ui, 32.0, app.menu_open, "Menu & Preferences", paint_menu)
                    .clicked()
                {
                    app.menu_open = !app.menu_open;
                    if app.menu_open {
                        app.more_tray_open = false;
                    }
                }
            });
        });

    if app.menu_open {
        show_overflow_menu(ctx, app);
    }
}

fn show_overflow_menu(ctx: &egui::Context, app: &mut KissaApp) {
    egui::Area::new(egui::Id::new("kissa_menu_dropdown"))
        .anchor(Align2::RIGHT_TOP, Vec2::new(-20.0, 56.0))
        .order(Order::Foreground)
        .show(ctx, |ui| {
            let resp = elevated_glass_frame(14, Margin::same(12)).show(ui, |ui| {
                ui.set_width(248.0);
                ui.spacing_mut().item_spacing.y = 6.0;

                // Plugin Manager entry (keeps Core Invariant #4 separate from Scenes)
                let plug_count = app.plugin_snap.dock_modules.len();
                let pm_active = app.active_panel == Some(ActivePanel::PluginManager);
                let pm_resp = Frame::new()
                    .fill(if pm_active {
                        ACCENT_AMBER_BG
                    } else {
                        GLASS_CARD
                    })
                    .stroke(Stroke::new(
                        1.0_f32,
                        if pm_active {
                            ACCENT_AMBER_BORDER
                        } else {
                            BORDER_SUBTLE
                        },
                    ))
                    .corner_radius(CornerRadius::same(9))
                    .inner_margin(Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                            paint_dock_icon(ui.painter(), ir.center(), "plugins", ACCENT_AMBER);
                            ui.label(semibold("Plugin Manager", 12.5, TEXT_PRIMARY));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(mono(
                                    format!("{plug_count} · G"),
                                    10.5,
                                    ACCENT_AMBER_LIGHT,
                                ));
                            });
                        });
                    })
                    .response
                    .interact(Sense::click());
                if pm_resp.clicked() {
                    app.menu_open = false;
                    app.toggle_plugin_manager();
                }

                ui.separator();
                section_label(ui, "Player Preferences");

                let mut changed = false;
                changed |=
                    menu_toggle_row(ui, "Idle Auto-Fade HUD", &mut app.config.idle_auto_hide);
                changed |= menu_toggle_row(ui, "Ambient Clock", &mut app.config.show_clock);
                if app.config.show_clock {
                    changed |= menu_toggle_row(ui, "24-Hour Clock", &mut app.config.clock_24h);
                }
                changed |= menu_toggle_row(ui, "Audio Visualizer", &mut app.config.show_visualizer);
                changed |=
                    menu_toggle_row(ui, "Compact Capsule Dock", &mut app.config.compact_dock);
                let mut xfade_on = app.config.crossfade_secs > 0.05;
                if menu_toggle_row(ui, "Smooth Crossfade", &mut xfade_on) {
                    app.set_crossfade_secs(if xfade_on { 1.4 } else { 0.0 });
                }
                if changed {
                    app.save_config();
                }

                ui.separator();
                let dev_hdr = ui
                    .horizontal(|ui| {
                        ui.label(body("Audio Output", 12.0, TEXT_PRIMARY));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let cur_label = if app.config.audio_output_device.is_none() {
                                "Auto"
                            } else {
                                app.audio.active_device_label()
                            };
                            ui.add(
                                egui::Label::new(mono(cur_label, 10.2, ACCENT_AMBER_LIGHT))
                                    .truncate(),
                            );
                        });
                    })
                    .response
                    .interact(Sense::click())
                    .on_hover_text("Click to choose audio output device");
                if dev_hdr.clicked() {
                    app.device_picker_open = !app.device_picker_open;
                    if app.device_picker_open {
                        app.refresh_audio_devices();
                    }
                }

                if app.device_picker_open {
                    Frame::new()
                        .fill(GLASS_CARD)
                        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                        .corner_radius(CornerRadius::same(9))
                        .inner_margin(Margin::same(6))
                        .show(ui, |ui| {
                            ScrollArea::vertical().max_height(130.0).show(ui, |ui| {
                                let is_auto = app.config.audio_output_device.is_none();
                                let auto_btn = egui::Button::new(if is_auto {
                                    semibold("System Default", 11.2, ACCENT_AMBER_LIGHT)
                                } else {
                                    body("System Default", 11.2, TEXT_SECONDARY)
                                })
                                .fill(if is_auto {
                                    ACCENT_AMBER_BG
                                } else {
                                    Color32::TRANSPARENT
                                })
                                .corner_radius(CornerRadius::same(6));
                                if ui
                                    .add_sized([ui.available_width(), 22.0], auto_btn)
                                    .clicked()
                                    && !is_auto
                                {
                                    app.select_audio_device(None);
                                }

                                let devices = app.audio_devices.clone();
                                for dev in devices {
                                    let selected = app.config.audio_output_device.as_deref()
                                        == Some(dev.as_str());
                                    let btn = egui::Button::new(if selected {
                                        semibold(&dev, 11.2, ACCENT_AMBER_LIGHT)
                                    } else {
                                        body(&dev, 11.2, TEXT_SECONDARY)
                                    })
                                    .fill(if selected {
                                        ACCENT_AMBER_BG
                                    } else {
                                        Color32::TRANSPARENT
                                    })
                                    .corner_radius(CornerRadius::same(6));
                                    if ui.add_sized([ui.available_width(), 22.0], btn).clicked()
                                        && !selected
                                    {
                                        app.select_audio_device(Some(dev));
                                    }
                                }
                            });
                            ui.add_space(4.0);
                            if ui
                                .add(
                                    egui::Button::new(body("Refresh Devices", 10.8, TEXT_MUTED))
                                        .fill(GLASS_CARD_HOVER)
                                        .corner_radius(CornerRadius::same(6)),
                                )
                                .clicked()
                            {
                                app.refresh_audio_devices();
                            }
                        });
                }

                ui.separator();
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(body("Shortcuts (?)", 11.5, TEXT_SECONDARY))
                                .fill(GLASS_CARD_HOVER)
                                .corner_radius(CornerRadius::same(7)),
                        )
                        .clicked()
                    {
                        app.menu_open = false;
                        app.toggle_dock_by_id("keys");
                    }
                    if ui
                        .add(
                            egui::Button::new(body("Share Scene", 11.5, TEXT_SECONDARY))
                                .fill(GLASS_CARD_HOVER)
                                .corner_radius(CornerRadius::same(7)),
                        )
                        .clicked()
                    {
                        app.menu_open = false;
                        app.toggle_dock_by_id("share");
                    }
                });
            });
            paint_top_specular(ui.painter(), resp.response.rect, 14.0);
        });
}

fn menu_toggle_row(ui: &mut Ui, label: &str, value: &mut bool) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(body(label, 12.0, TEXT_SECONDARY));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            changed = pill_toggle(ui, value).changed();
        });
    });
    changed
}

fn timer_badge_pill(ui: &mut Ui, text: &str, progress: f32, accent: Color32) -> bool {
    let resp = Frame::new()
        .fill(Color32::from_rgba_unmultiplied(22, 19, 27, 210))
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(99))
        .inner_margin(Margin::symmetric(9, 4))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let (ring_r, _) = ui.allocate_exact_size(Vec2::splat(13.0), Sense::hover());
            circular_timer_ring(
                ui.painter(),
                ring_r.center(),
                5.0,
                2.0_f32,
                progress,
                accent,
            );
            ui.label(mono(text, 11.5, TEXT_PRIMARY));
        })
        .response
        .interact(Sense::click());
    resp.clicked()
}

pub fn show_now_playing_overlay(ctx: &egui::Context, app: &mut KissaApp) {
    // Only show beside the centered bottom capsule when viewport width avoids overlap
    if ctx.screen_rect().width() < 960.0 {
        return;
    }

    let (mood, title, _sub) = app.current_track_display();
    let status = app.status_line();
    let [r, g, b] = app.active_accent_rgb();
    let vinyl_accent = Color32::from_rgb(r, g, b);
    let playing = app.audio.is_playing();

    egui::Area::new(egui::Id::new("kissa_now_playing"))
        .anchor(Align2::LEFT_BOTTOM, Vec2::new(22.0, -20.0))
        .order(Order::Foreground)
        .show(ctx, |ui| {
            ui.multiply_opacity(app.hud_alpha.max(0.48));
            let resp = ui
                .horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    let (disc_rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::click());
                    paint_vinyl_disc(
                        ui.painter(),
                        disc_rect,
                        vinyl_accent,
                        app.vinyl_angle,
                        playing,
                    );

                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.set_max_width(210.0);
                        ui.add(egui::Label::new(semibold(&title, 13.0, TEXT_PRIMARY)).truncate());
                        ui.add(
                            egui::Label::new(body(
                                format!("{mood} · {status}"),
                                11.0,
                                TEXT_SECONDARY,
                            ))
                            .truncate(),
                        );
                    });
                })
                .response
                .interact(Sense::click())
                .on_hover_text("Open Music & Stations (2)");

            if resp.clicked() {
                app.toggle_dock_by_id("music");
            }
        });
}

pub fn show_pinned_focus_widget(ctx: &egui::Context, app: &mut KissaApp) {
    if !app.config.focus_widget_pinned || app.hud_hidden {
        return;
    }

    let screen = ctx.screen_rect();
    let safe_rect = Rect::from_min_max(
        Pos2::new(screen.left() + 14.0, screen.top() + 62.0),
        Pos2::new(
            (screen.right() - 14.0).max(screen.left() + 260.0),
            (screen.bottom() - 96.0).max(screen.top() + 180.0),
        ),
    );

    let total_sec = if app.focus_is_break {
        app.config.break_minutes.max(1) * 60
    } else {
        app.config.focus_minutes.max(1) * 60
    };
    let progress = 1.0 - (app.focus_remaining_sec as f32 / total_sec as f32).clamp(0.0, 1.0);
    let phase = if app.focus_is_break { "Break" } else { "Focus" };
    let next_task = app
        .config
        .focus_tasks
        .iter()
        .find(|t| !t.done)
        .map(|t| t.text.clone());

    egui::Window::new("kissa_focus_mini")
        .title_bar(false)
        .resizable(false)
        .collapsible(false)
        .fixed_size(Vec2::new(236.0, 96.0))
        .default_pos(Pos2::new(20.0, 92.0))
        .constrain_to(safe_rect)
        .frame(glass_frame(14, Margin::same(11)))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let (ring_rect, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                circular_timer_ring(
                    ui.painter(),
                    ring_rect.center(),
                    14.0,
                    3.0_f32,
                    progress,
                    if app.focus_is_break {
                        ACCENT_ROSE
                    } else {
                        ACCENT_AMBER
                    },
                );
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.label(mono(
                        format_clock(app.focus_remaining_sec),
                        16.5,
                        TEXT_PRIMARY,
                    ));
                    ui.label(body(phase, 10.5, ACCENT_AMBER_LIGHT));
                });

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_small_btn(ui, 24.0, false, "Unpin Mini-Widget", paint_close).clicked() {
                        app.config.focus_widget_pinned = false;
                        app.save_config();
                    }
                    if icon_small_btn(ui, 24.0, false, "Open Focus Panel (9)", |p, c, col| {
                        paint_pin(p, c, true, col);
                    })
                    .clicked()
                    {
                        app.toggle_dock_by_id("focus");
                    }
                    let running = app.focus_running;
                    if icon_small_btn(
                        ui,
                        24.0,
                        running,
                        if running { "Pause" } else { "Start" },
                        |p, c, col| paint_play_pause(p, c, running, col),
                    )
                    .clicked()
                    {
                        app.focus_running = !app.focus_running;
                    }
                });
            });

            if let Some(task) = next_task {
                ui.add_space(6.0);
                ui.add(
                    egui::Label::new(body(format!("Next: {task}"), 11.0, TEXT_SECONDARY))
                        .truncate(),
                );
            } else {
                ui.add_space(6.0);
                ui.label(body("All session tasks complete", 11.0, TEXT_MUTED));
            }
        });
}

pub fn show_drop_overlay(ctx: &egui::Context) {
    let hovering = ctx.input(|i| !i.raw.hovered_files.is_empty());
    if !hovering {
        return;
    }

    egui::Area::new(egui::Id::new("kissa_drop_overlay"))
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .order(Order::Tooltip)
        .show(ctx, |ui| {
            elevated_glass_frame(18, Margin::symmetric(28, 20)).show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(semibold("Drop to Add to Kissa", 16.0, ACCENT_AMBER_LIGHT));
                    ui.add_space(4.0);
                    ui.label(RichText::new(
                        "Audio (.mp3/.flac/.wav/.ogg), Photos/Videos, or .wasm/.wat plugins — stays 100% local",
                    )
                    .size(12.0)
                    .color(TEXT_SECONDARY));
                });
            });
        });
}
