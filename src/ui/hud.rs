use crate::models::WELCOME_VIBES;
use crate::ui::icons::{
    paint_chevron, paint_close, paint_dock_icon, paint_eco_leaf, paint_eye, paint_fullscreen,
    paint_menu, paint_pin, paint_play_pause, paint_vinyl_disc,
};
use crate::ui::popovers::format_clock;
use crate::ui::scenes::BUILTIN_CANVAS_SCENES;
use crate::ui::theme::{
    body, card_frame, elevated_glass_frame, glass_frame, mono, paint_top_specular, semibold,
    ACCENT_AMBER, ACCENT_AMBER_BG, ACCENT_AMBER_BORDER, ACCENT_AMBER_LIGHT, ACCENT_ROSE,
    BORDER_SUBTLE, GLASS_CARD, GLASS_CARD_HOVER, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::ui::widgets::{
    action_btn, circular_timer_ring, glass_circle_btn, icon_small_btn, pill_toggle, section_label,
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
                if ui
                    .add_sized(
                        [ui.available_width(), 26.0],
                        egui::Button::new(body("Welcome Vibe Picker", 11.5, TEXT_PRIMARY))
                            .fill(GLASS_CARD_HOVER)
                            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                            .corner_radius(CornerRadius::same(7)),
                    )
                    .clicked()
                {
                    app.menu_open = false;
                    app.open_welcome_picker();
                }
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

pub fn show_welcome_vibe_picker(ctx: &egui::Context, app: &mut KissaApp) {
    app.ensure_room_thumbnails(ctx);

    let screen = ctx.screen_rect();
    ctx.layer_painter(egui::LayerId::new(
        Order::Middle,
        egui::Id::new("kissa_welcome_scrim"),
    ))
    .rect_filled(
        screen,
        CornerRadius::ZERO,
        Color32::from_rgba_unmultiplied(10, 8, 15, 118),
    );

    let modal_w = (screen.width() - 48.0).clamp(480.0, 616.0);

    egui::Area::new(egui::Id::new("kissa_welcome_modal"))
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .order(Order::Foreground)
        .show(ctx, |ui| {
            let frame_resp = elevated_glass_frame(18, Margin::same(18)).show(ui, |ui| {
                ui.set_width(modal_w);

                // Header
                ui.horizontal(|ui| {
                    let (disc_r, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                    paint_vinyl_disc(
                        ui.painter(),
                        disc_r,
                        ACCENT_AMBER,
                        app.vinyl_angle,
                        true,
                    );
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(semibold("Welcome to Kissa", 18.5, TEXT_PRIMARY));
                        ui.label(body(
                            "Pick a cozy starting room & soundtrack — 100% offline, customize anything anytime.",
                            11.5,
                            TEXT_SECONDARY,
                        ));
                    });
                    ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
                        if icon_small_btn(ui, 26.0, false, "Skip (Esc)", paint_close).clicked() {
                            app.dismiss_welcome_picker();
                        }
                    });
                });

                ui.add_space(10.0);

                // 2x2 starter vibe grid
                for (chunk_idx, chunk) in WELCOME_VIBES.chunks(2).enumerate() {
                    ui.columns(2, |cols| {
                        for (col_idx, vibe) in chunk.iter().enumerate() {
                            let idx = chunk_idx * 2 + col_idx;
                            let selected = app.welcome_selected_idx == idx;
                            let thumb_opt = if !app.config.prefer_vector_rooms {
                                app.room_thumbs.get(vibe.room_id)
                            } else {
                                None
                            };
                            let accent = Color32::from_rgb(
                                vibe.accent_rgb[0],
                                vibe.accent_rgb[1],
                                vibe.accent_rgb[2],
                            );

                            let resp = card_frame(selected)
                                .show(&mut cols[col_idx], |ui| {
                                    let thumb_h = 66.0_f32;
                                    let (bar_r, _) = ui.allocate_exact_size(
                                        Vec2::new(ui.available_width(), thumb_h),
                                        Sense::hover(),
                                    );
                                    if let Some(tex) = thumb_opt {
                                        ui.painter().image(
                                            tex.id(),
                                            bar_r,
                                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                            Color32::WHITE,
                                        );
                                        ui.painter().rect_stroke(
                                            bar_r,
                                            CornerRadius::same(6),
                                            Stroke::new(
                                                1.0_f32,
                                                if selected {
                                                    ACCENT_AMBER_BORDER
                                                } else {
                                                    BORDER_SUBTLE
                                                },
                                            ),
                                            egui::StrokeKind::Inside,
                                        );
                                    } else {
                                        let swatch = BUILTIN_CANVAS_SCENES
                                            .iter()
                                            .find(|s| s.id == vibe.room_id)
                                            .map(|s| s.swatch)
                                            .unwrap_or([accent, ACCENT_ROSE]);
                                        paint_welcome_swatch(
                                            ui.painter(),
                                            bar_r,
                                            swatch[0],
                                            swatch[1],
                                        );
                                    }

                                    ui.add_space(5.0);
                                    ui.horizontal(|ui| {
                                        ui.label(semibold(vibe.mood, 9.8, accent));
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                ui.label(mono(
                                                    vibe.ambience_label,
                                                    10.0,
                                                    if selected {
                                                        ACCENT_AMBER_LIGHT
                                                    } else {
                                                        TEXT_MUTED
                                                    },
                                                ));
                                            },
                                        );
                                    });
                                    ui.label(semibold(vibe.title, 12.8, TEXT_PRIMARY));
                                    ui.label(body(vibe.subtitle, 10.6, TEXT_SECONDARY));
                                })
                                .response
                                .interact(Sense::click())
                                .on_hover_text("Click to live-preview · Double-click to start");

                            if resp.double_clicked() {
                                app.apply_welcome_vibe_and_start(idx);
                            } else if resp.clicked() {
                                app.preview_welcome_vibe(idx);
                            }
                        }
                    });
                    ui.add_space(6.0);
                }

                ui.add_space(2.0);

                // Compact quick preferences strip
                Frame::new()
                    .fill(GLASS_CARD)
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::symmetric(12, 7))
                    .show(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 12.0;

                            let mut keep_amb = app.config.keep_ambience_when_paused;
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                if pill_toggle(ui, &mut keep_amb).changed() {
                                    app.set_keep_ambience_when_paused(keep_amb);
                                }
                                ui.label(body("Ambience when paused", 11.2, TEXT_SECONDARY));
                            });

                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                if pill_toggle(ui, &mut app.config.clock_24h).changed() {
                                    app.save_config();
                                }
                                ui.label(body("24h Clock", 11.2, TEXT_SECONDARY));
                            });

                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                if pill_toggle(ui, &mut app.config.visual_fx.low_power_mode)
                                    .changed()
                                {
                                    app.save_config();
                                }
                                ui.label(body("Low-Power", 11.2, TEXT_SECONDARY));
                            });
                        });
                    });

                ui.add_space(10.0);

                // Footer CTA row
                ui.horizontal(|ui| {
                    if action_btn(ui, "Skip for now", false).clicked() {
                        app.dismiss_welcome_picker();
                    }
                    ui.label(mono(
                        "1-4 preview · Enter start · Esc skip",
                        10.0,
                        TEXT_MUTED,
                    ));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.scope(|ui| {
                            ui.spacing_mut().button_padding = Vec2::new(16.0, 7.0);
                            if action_btn(ui, "Start Listening", true).clicked() {
                                app.apply_welcome_vibe_and_start(app.welcome_selected_idx);
                            }
                        });
                    });
                });
            });
            paint_top_specular(ui.painter(), frame_resp.response.rect, 18.0);
        });
}

fn paint_welcome_swatch(painter: &egui::Painter, rect: Rect, left: Color32, right: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), left);
    mesh.colored_vertex(rect.right_top(), right);
    mesh.colored_vertex(rect.left_bottom(), left);
    mesh.colored_vertex(rect.right_bottom(), right);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    painter.add(egui::Shape::mesh(mesh));
    painter.rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0_f32, BORDER_SUBTLE),
        egui::StrokeKind::Inside,
    );
}
