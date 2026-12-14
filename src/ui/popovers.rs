use crate::audio::dsp::{approx_band_curve, EQ_BAND_LABELS};
use crate::models::{
    builtin_eq_presets, eq_preset_description, scene_paired_sounds, EqPreset, PluginKind,
    PluginWidget, AMBIENT_CHANNELS, AMBIENT_MIX_PRESETS, BUILTIN_STATIONS,
};
use crate::packs::{DOWNLOADABLE_PACKS, DOWNLOADABLE_VISUAL_PACKS};
use crate::storage::now_unix;
use crate::ui::icons::{
    paint_ambient_icon, paint_close, paint_dock_icon, paint_next, paint_pin, paint_prev,
    paint_repeat, paint_shuffle, paint_trash,
};
use crate::ui::scenes::BUILTIN_CANVAS_SCENES;
use crate::ui::theme::{
    body, card_frame, elevated_glass_frame, mono, paint_top_specular, semibold, ACCENT_AMBER,
    ACCENT_AMBER_BG, ACCENT_AMBER_BORDER, ACCENT_AMBER_LIGHT, ACCENT_ROSE, BORDER_SUBTLE,
    GLASS_CARD, GLASS_CARD_HOVER, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use crate::ui::widgets::{
    action_btn, circular_timer_ring, icon_small_btn, kbd_badge, pill_toggle, section_label,
    segmented_tabs, sleek_slider,
};
use crate::ui::{ActivePanel, KissaApp};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use egui::{
    Align, Align2, Color32, CornerRadius, Layout, Margin, Order, Pos2, Rect, ScrollArea, Sense,
    Shape, Stroke, Ui, Vec2,
};

pub fn format_clock(total_sec: u32) -> String {
    let m = total_sec / 60;
    let s = total_sec % 60;
    format!("{m:02}:{s:02}")
}

fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 * 1024 {
        format!("{} KB", (bytes / 1024).max(1))
    } else {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

fn format_relative_time(ts_unix: u64) -> String {
    let now = now_unix();
    let diff = now.saturating_sub(ts_unix);
    if diff < 60 {
        "Just now".to_string()
    } else if diff < 3600 {
        format!("{}m ago", diff / 60)
    } else if diff < 86400 {
        format!("{}h ago", diff / 3600)
    } else {
        format!("{}d ago", diff / 86400)
    }
}

pub fn show_active_popover(ctx: &egui::Context, app: &mut KissaApp) {
    let Some(target) = app.active_panel.clone() else {
        return;
    };

    let target_w: f32 = match &target {
        ActivePanel::Builtin(id) if id == "sleep" => 368.0,
        ActivePanel::Builtin(id)
            if matches!(id.as_str(), "focus" | "history" | "share" | "keys") =>
        {
            404.0
        }
        ActivePanel::ExternalPlugin { .. } => 404.0,
        _ => 456.0,
    };
    let panel_w = (ctx.screen_rect().width() - 32.0).clamp(320.0, target_w);
    let mut close_requested = false;

    egui::Area::new(egui::Id::new("kissa_popover"))
        .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -88.0))
        .order(Order::Foreground)
        .show(ctx, |ui| {
            let resp = elevated_glass_frame(16, Margin::same(16)).show(ui, |ui| {
                ui.set_width(panel_w);
                ui.set_max_height(430.0);

                match target {
                    ActivePanel::PluginManager => {
                        if panel_header(
                            ui,
                            "plugins",
                            "Plugin Manager",
                            &format!(
                                "{} active dock buttons via unified Rust LofiPlugin trait",
                                app.plugin_snap.dock_modules.len()
                            ),
                        ) {
                            close_requested = true;
                        }
                        ScrollArea::vertical().max_height(355.0).show(ui, |ui| {
                            render_plugin_manager(ui, app);
                        });
                    }
                    ActivePanel::ExternalPlugin { plugin_id, .. } => {
                        let (title, sub, icon) = app
                            .active_plugin_panel
                            .as_ref()
                            .map(|p| (p.title.clone(), p.subtitle.clone(), p.icon.clone()))
                            .unwrap_or_else(|| {
                                (
                                    "Wasm Plugin".to_string(),
                                    "".to_string(),
                                    "plugins".to_string(),
                                )
                            });
                        if panel_header(ui, &icon, &title, &sub) {
                            close_requested = true;
                        }
                        ScrollArea::vertical().max_height(355.0).show(ui, |ui| {
                            render_external_plugin(ui, app, &plugin_id);
                        });
                    }
                    ActivePanel::Builtin(id) => {
                        let (title, sub) = builtin_panel_meta(&id);
                        if panel_header(ui, &id, title, sub) {
                            close_requested = true;
                        }
                        // Quick 1-click cross-navigation between related Audio or Room panels
                        if matches!(id.as_str(), "music" | "sounds" | "eq") {
                            cross_nav_bar(
                                ui,
                                app,
                                &id,
                                &[
                                    ("music", "Music"),
                                    ("sounds", "Ambience"),
                                    ("eq", "EQ & Tone"),
                                ],
                            );
                        } else if matches!(id.as_str(), "visuals" | "scenes") {
                            cross_nav_bar(
                                ui,
                                app,
                                &id,
                                &[("visuals", "Rooms & FX"), ("scenes", "Saved Scenes")],
                            );
                        }
                        ScrollArea::vertical()
                            .max_height(340.0)
                            .show(ui, |ui| match id.as_str() {
                                "eq" => render_eq(ui, app),
                                "music" => render_music(ui, app),
                                "visuals" => render_visuals(ui, app),
                                "sounds" => render_sounds(ui, app),
                                "scenes" => render_scenes(ui, app),
                                "history" => render_history(ui, app),
                                "share" => render_share(ui, app),
                                "keys" => render_keys(ui, app),
                                "focus" => render_focus(ui, app),
                                "sleep" => render_sleep(ui, app),
                                _ => {}
                            });
                    }
                }
            });
            paint_top_specular(ui.painter(), resp.response.rect, 16.0);
        });

    if close_requested {
        app.close_panel();
    }
}

fn cross_nav_bar(ui: &mut Ui, app: &mut KissaApp, active_id: &str, items: &[(&str, &str)]) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for &(id, label) in items {
            let active = active_id == id;
            let btn = egui::Button::new(if active {
                semibold(label, 11.0, ACCENT_AMBER_LIGHT)
            } else {
                body(label, 11.0, TEXT_MUTED)
            })
            .fill(if active {
                ACCENT_AMBER_BG
            } else {
                Color32::TRANSPARENT
            })
            .stroke(Stroke::new(
                1.0_f32,
                if active {
                    ACCENT_AMBER_BORDER
                } else {
                    BORDER_SUBTLE
                },
            ))
            .corner_radius(CornerRadius::same(99));
            if ui.add(btn).clicked() && !active {
                app.switch_to_builtin(id);
            }
        }
    });
    ui.add_space(6.0);
}

fn builtin_panel_meta(id: &str) -> (&'static str, &'static str) {
    match id {
        "eq" => (
            "Equalizer & Tone",
            "Shape the room's warmth, curve, and analog tape character",
        ),
        "music" => (
            "Stations & Library",
            "Procedural lofi grooves and private local audio",
        ),
        "visuals" => (
            "Visuals & Atmosphere",
            "Pick the room, weather overlays, and power profile",
        ),
        "sounds" => (
            "Ambient Soundscapes",
            "Layer room textures without burying the music",
        ),
        "scenes" => (
            "Saved Atmospheres",
            "One-click snapshots combining room, tone, and sound",
        ),
        "history" => (
            "Listening History",
            "Recently played stations, tracks, and scenes on disk",
        ),
        "share" => (
            "Share & Import",
            "Portable offline atmosphere codes and JSON presets",
        ),
        "keys" => (
            "Keyboard Shortcuts",
            "Quiet controls that pause automatically while typing",
        ),
        "focus" => (
            "Focus Timer",
            "Calm Pomodoro rhythm, gentle chimes, and session goals",
        ),
        "sleep" => (
            "Sleep Timer",
            "Fade the room down softly; canceling restores volume",
        ),
        _ => ("Module", ""),
    }
}

fn panel_header(ui: &mut Ui, icon: &str, title: &str, subtitle: &str) -> bool {
    let mut closed = false;
    ui.horizontal(|ui| {
        let (badge_r, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
        ui.painter()
            .rect_filled(badge_r, CornerRadius::same(9), ACCENT_AMBER_BG);
        ui.painter().rect_stroke(
            badge_r,
            CornerRadius::same(9),
            Stroke::new(1.0_f32, ACCENT_AMBER_BORDER),
            egui::StrokeKind::Inside,
        );
        paint_dock_icon(ui.painter(), badge_r.center(), icon, ACCENT_AMBER_LIGHT);

        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(semibold(title, 14.5, TEXT_PRIMARY));
            ui.label(body(subtitle, 11.2, TEXT_SECONDARY));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icon_small_btn(ui, 26.0, false, "Close (Esc)", paint_close).clicked() {
                closed = true;
            }
        });
    });
    ui.add_space(6.0);
    ui.separator();
    ui.add_space(6.0);
    closed
}

// --- Dedicated Plugin Manager ---
fn render_plugin_manager(ui: &mut Ui, app: &mut KissaApp) {
    let builtin_cnt = app
        .plugin_snap
        .plugins
        .iter()
        .filter(|p| p.kind == PluginKind::Builtin)
        .count();
    let wasm_cnt = app
        .plugin_snap
        .plugins
        .iter()
        .filter(|p| p.kind == PluginKind::Wasm)
        .count();
    let b_lbl = format!("Built-in Modules ({builtin_cnt})");
    let w_lbl = format!("External Wasm ({wasm_cnt})");
    segmented_tabs(ui, &mut app.plugin_mgr_tab, &[&b_lbl, &w_lbl]);
    ui.add_space(8.0);

    let plugins = app.plugin_snap.plugins.clone();
    if app.plugin_mgr_tab == 0 {
        ui.label(body(
            "Every dock module implements the unified Rust LofiPlugin trait. Toggle any module on or off.",
            11.2,
            TEXT_SECONDARY,
        ));
        ui.add_space(6.0);
        for p in plugins
            .into_iter()
            .filter(|p| p.kind == PluginKind::Builtin)
        {
            card_frame(false).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(semibold(&p.name, 12.5, TEXT_PRIMARY));
                            if let Some(dm) = &p.dock_module {
                                if let Some(k) = &dm.shortcut {
                                    kbd_badge(ui, k);
                                }
                            }
                        });
                        ui.label(body(&p.description, 11.0, TEXT_SECONDARY));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let mut enabled = p.enabled;
                        if pill_toggle(ui, &mut enabled).changed() {
                            app.toggle_plugin(&p.id, enabled);
                        }
                    });
                });
            });
            ui.add_space(4.0);
        }
    } else {
        ui.horizontal_wrapped(|ui| {
            if action_btn(ui, "+ Install .wasm / .wat", true).clicked() {
                app.pick_and_install_wasm_plugin();
            }
            if action_btn(ui, "Add Plugin Folder", false).clicked() {
                app.pick_and_add_directory("plugins");
            }
            if action_btn(ui, "Reload", false).clicked() {
                app.reload_plugins();
            }
        });
        ui.add_space(4.0);
        ui.label(mono(
            format!("Dir: {}", app.library.directories.default_plugins_dir),
            10.2,
            TEXT_MUTED,
        ));
        ui.add_space(6.0);

        for p in plugins.into_iter().filter(|p| p.kind == PluginKind::Wasm) {
            card_frame(p.enabled).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.label(semibold(&p.name, 12.5, TEXT_PRIMARY));
                            ui.label(mono(format!("v{}", p.version), 10.5, ACCENT_ROSE));
                        });
                        ui.label(body(&p.description, 11.0, TEXT_SECONDARY));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let mut enabled = p.enabled;
                        if pill_toggle(ui, &mut enabled).changed() {
                            app.toggle_plugin(&p.id, enabled);
                        }
                        if p.enabled {
                            if let Some(dm) = &p.dock_module {
                                if action_btn(ui, "Open", false).clicked() {
                                    app.open_external_plugin(&p.id, &dm.id);
                                }
                            }
                        }
                    });
                });
            });
            ui.add_space(4.0);
        }
    }
}

// --- Dynamic Declarative External Wasm Plugin Panel ---
fn render_external_plugin(ui: &mut Ui, app: &mut KissaApp, plugin_id: &str) {
    let Some(panel) = app.active_plugin_panel.clone() else {
        ui.label(body(
            "No panel view exposed by this plugin.",
            12.0,
            TEXT_SECONDARY,
        ));
        return;
    };

    for widget in panel.widgets {
        match widget {
            PluginWidget::Text { label, value } => {
                card_frame(false).show(ui, |ui| {
                    section_label(ui, &label);
                    ui.label(body(value, 12.0, TEXT_PRIMARY));
                });
                ui.add_space(6.0);
            }
            PluginWidget::Metrics { items } => {
                ui.columns(items.len().max(1), |cols| {
                    for (idx, item) in items.iter().enumerate() {
                        card_frame(false).show(&mut cols[idx], |ui| {
                            ui.label(body(&item.label, 10.5, TEXT_MUTED));
                            ui.label(semibold(&item.value, 13.0, ACCENT_AMBER_LIGHT));
                        });
                    }
                });
                ui.add_space(6.0);
            }
            PluginWidget::Slider {
                id,
                label,
                min,
                max,
                mut value,
                unit,
                ..
            } => {
                card_frame(false).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(body(&label, 12.0, TEXT_PRIMARY));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(mono(format!("{value:.1}{unit}"), 11.0, ACCENT_AMBER_LIGHT));
                        });
                    });
                    if sleek_slider(ui, &mut value, min..=max, ui.available_width()).changed() {
                        app.invoke_plugin_action(plugin_id, &id, value);
                    }
                });
                ui.add_space(6.0);
            }
            PluginWidget::Actions { title, buttons } => {
                if let Some(t) = title {
                    section_label(ui, &t);
                    ui.add_space(4.0);
                }
                ui.horizontal_wrapped(|ui| {
                    for b in buttons {
                        let primary = b.style == "accent";
                        if action_btn(ui, &b.label, primary).clicked() {
                            app.invoke_plugin_action(plugin_id, &b.id, 0.0);
                        }
                    }
                });
            }
        }
    }
}

// --- 1. EQ ---
fn render_eq(ui: &mut Ui, app: &mut KissaApp) {
    ui.horizontal(|ui| {
        let mut on = app.config.eq_enabled;
        if pill_toggle(ui, &mut on).changed() {
            app.toggle_eq_enabled(on);
        }
        ui.label(semibold(
            if app.config.eq_enabled {
                "EQ Active"
            } else {
                "EQ Bypassed"
            },
            12.5,
            TEXT_PRIMARY,
        ));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if action_btn(ui, "Reset Flat", false).clicked() {
                app.reset_eq();
            }
        });
    });
    ui.add_space(8.0);

    // Live Frequency Response Curve
    card_frame(false).show(ui, |ui| {
        let curve = approx_band_curve(
            app.config.eq_bands,
            app.config.tape_cutoff_hz,
            app.config.eq_enabled,
            48,
        );
        let (graph_r, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 54.0), Sense::hover());
        let mid_y = graph_r.center().y;
        ui.painter().line_segment(
            [
                Pos2::new(graph_r.left(), mid_y),
                Pos2::new(graph_r.right(), mid_y),
            ],
            Stroke::new(1.0_f32, BORDER_SUBTLE),
        );
        let mut pts = Vec::with_capacity(curve.len());
        for (i, db) in curve.iter().enumerate() {
            let t = i as f32 / (curve.len() - 1) as f32;
            let x = graph_r.left() + t * graph_r.width();
            let norm = (db / 12.5).clamp(-1.0, 1.0);
            let y = mid_y - norm * (graph_r.height() * 0.42);
            pts.push(Pos2::new(x, y));
        }
        let col = if app.config.eq_enabled {
            ACCENT_AMBER
        } else {
            TEXT_MUTED
        };
        ui.painter()
            .add(Shape::line(pts, Stroke::new(2.0_f32, col)));
    });
    ui.add_space(8.0);

    // 2-Column Semantic Presets
    let mut all_presets: Vec<EqPreset> = builtin_eq_presets();
    all_presets.extend(app.plugin_snap.eq_presets.clone());
    all_presets.extend(app.config.custom_eq_presets.clone());

    for chunk in all_presets.chunks(2) {
        ui.columns(2, |cols| {
            for (i, preset) in chunk.iter().enumerate() {
                let active = app.config.eq_preset_id == preset.id;
                let resp = card_frame(active)
                    .show(&mut cols[i], |ui| {
                        ui.label(semibold(&preset.name, 12.0, TEXT_PRIMARY));
                        ui.label(body(
                            eq_preset_description(&preset.id),
                            10.5,
                            TEXT_SECONDARY,
                        ));
                    })
                    .response
                    .interact(Sense::click());
                if resp.clicked() {
                    app.apply_eq_preset(preset.clone());
                }
            }
        });
        ui.add_space(4.0);
    }

    ui.add_space(6.0);
    card_frame(false).show(ui, |ui| {
        ui.columns(5, |cols| {
            for i in 0..5 {
                cols[i].vertical_centered(|ui| {
                    ui.label(mono(
                        format!("{:+.1}dB", app.config.eq_bands[i]),
                        10.5,
                        ACCENT_AMBER_LIGHT,
                    ));
                    let mut val = app.config.eq_bands[i];
                    if ui
                        .add(
                            egui::Slider::new(&mut val, -12.0..=12.0)
                                .vertical()
                                .show_value(false),
                        )
                        .changed()
                    {
                        app.config.eq_bands[i] = (val * 2.0).round() / 2.0;
                        app.config.eq_preset_id = "custom".to_string();
                        app.audio.set_eq(app.config.eq_bands);
                        app.save_config();
                    }
                    ui.label(body(EQ_BAND_LABELS[i], 10.5, TEXT_MUTED));
                });
            }
        });
    });

    ui.add_space(8.0);
    card_frame(false).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(body("Tape Low-Pass", 12.0, TEXT_PRIMARY));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(mono(
                    format!("{} Hz", app.config.tape_cutoff_hz.round() as i32),
                    11.0,
                    ACCENT_AMBER_LIGHT,
                ));
            });
        });
        let mut hz = app.config.tape_cutoff_hz;
        if sleek_slider(ui, &mut hz, 1600.0..=20000.0, ui.available_width()).changed() {
            app.config.tape_cutoff_hz = hz;
            app.audio.set_tape_cutoff(hz);
            app.save_config();
        }
    });

    let dsp_plugins: Vec<_> = app
        .plugin_snap
        .plugins
        .iter()
        .filter(|p| p.enabled && p.capabilities.iter().any(|c| c == "eq-dsp"))
        .cloned()
        .collect();
    if !dsp_plugins.is_empty() {
        ui.add_space(6.0);
        section_label(ui, "Wasm DSP Transforms");
        ui.horizontal_wrapped(|ui| {
            for p in dsp_plugins {
                if action_btn(ui, &format!("Apply {}", p.name), false).clicked() {
                    app.run_wasm_eq_transform(&p.id, 0.75);
                }
            }
        });
    }

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut app.new_eq_name)
                .desired_width(230.0)
                .hint_text("Save custom preset name..."),
        );
        if action_btn(ui, "Save Preset", true).clicked() && !app.new_eq_name.trim().is_empty() {
            let name = app.new_eq_name.trim().to_string();
            app.new_eq_name.clear();
            app.save_custom_eq_preset(name);
        }
    });
}

// --- 2. Music ---
fn render_music(ui: &mut Ui, app: &mut KissaApp) {
    let lib_lbl = format!("Local Library ({})", app.library.music.len());
    segmented_tabs(
        ui,
        &mut app.music_tab,
        &["Lofi Stations", &lib_lbl, "Music Packs"],
    );
    ui.add_space(8.0);

    if app.music_tab == 0 {
        // Mood filter pills + Offline Synth Mode toggle
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            for &(key, label) in &[
                (None, "All Moods"),
                (Some("CHILLING"), "Chilling"),
                (Some("FOCUSING"), "Focusing"),
                (Some("DRIFTING"), "Drifting"),
                (Some("UNWINDING"), "Unwinding"),
            ] {
                let on = app.music_mood_filter == key;
                let btn = egui::Button::new(if on {
                    semibold(label, 11.0, ACCENT_AMBER_LIGHT)
                } else {
                    body(label, 11.0, TEXT_SECONDARY)
                })
                .fill(if on { ACCENT_AMBER_BG } else { GLASS_CARD })
                .stroke(Stroke::new(
                    1.0_f32,
                    if on {
                        ACCENT_AMBER_BORDER
                    } else {
                        BORDER_SUBTLE
                    },
                ))
                .corner_radius(CornerRadius::same(99));
                if ui.add(btn).clicked() {
                    app.music_mood_filter = key;
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let mut synth_on = app.config.prefer_synth_stations;
                if pill_toggle(ui, &mut synth_on)
                    .on_hover_text(
                        "Use built-in procedural offline synth instead of curated CC0 music tracks",
                    )
                    .changed()
                {
                    app.set_prefer_synth_stations(synth_on);
                }
                ui.label(body("Synth Mode", 11.0, TEXT_SECONDARY));
            });
        });
        ui.add_space(8.0);

        let filtered: Vec<_> = BUILTIN_STATIONS
            .iter()
            .filter(|st| app.music_mood_filter.map(|m| st.mood == m).unwrap_or(true))
            .collect();

        for chunk in filtered.chunks(2) {
            ui.columns(2, |cols| {
                for (i, st) in chunk.iter().enumerate() {
                    let active = app.config.audio_source.kind == "station"
                        && app.config.audio_source.id == st.id;
                    let curated = app.curated_tracks_for_station(st.id);
                    let curated_count = curated.len();
                    let using_curated = !app.config.prefer_synth_stations && curated_count > 0;
                    let now_caption = if active {
                        app.active_curated_track
                            .as_ref()
                            .filter(|tr| tr.station_id == st.id)
                            .map(|tr| format!("Now: {} — {}", tr.title, tr.artist))
                    } else {
                        None
                    };

                    let resp = card_frame(active)
                        .show(&mut cols[i], |ui| {
                            ui.horizontal(|ui| {
                                let col = Color32::from_rgb(
                                    st.accent_rgb[0],
                                    st.accent_rgb[1],
                                    st.accent_rgb[2],
                                );
                                ui.label(semibold(st.mood, 10.0, col));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let badge = if using_curated {
                                        if curated_count == 1 {
                                            "1 CC0".to_string()
                                        } else {
                                            format!("{curated_count} CC0")
                                        }
                                    } else {
                                        format!("{} BPM · Synth", st.bpm as i32)
                                    };
                                    ui.label(mono(
                                        badge,
                                        10.5,
                                        if active {
                                            ACCENT_AMBER_LIGHT
                                        } else {
                                            TEXT_MUTED
                                        },
                                    ));
                                });
                            });
                            ui.label(semibold(st.display_name, 12.5, TEXT_PRIMARY));
                            if let Some(caption) = now_caption {
                                ui.label(semibold(caption, 10.6, ACCENT_AMBER_LIGHT));
                            } else {
                                ui.label(body(st.description, 10.8, TEXT_SECONDARY));
                            }
                        })
                        .response
                        .interact(Sense::click());
                    if resp.clicked() {
                        app.select_station(st.id, true);
                    }
                }
            });
            ui.add_space(6.0);
        }
    } else if app.music_tab == 1 {
        if app.config.audio_source.kind == "local" {
            let (cur, dur) = app.audio.local_progress();
            card_frame(false).show(ui, |ui| {
                ui.horizontal(|ui| {
                    if icon_small_btn(ui, 26.0, false, "Previous Track", paint_prev).clicked() {
                        app.step_track(-1);
                    }
                    if icon_small_btn(ui, 26.0, false, "Next Track", paint_next).clicked() {
                        app.step_track(1);
                    }
                    if icon_small_btn(ui, 26.0, app.config.shuffle, "Shuffle", paint_shuffle)
                        .clicked()
                    {
                        app.config.shuffle = !app.config.shuffle;
                        app.save_config();
                    }
                    let rep_mode = app.config.repeat_mode.clone();
                    if icon_small_btn(
                        ui,
                        26.0,
                        rep_mode != "off",
                        &format!("Repeat: {rep_mode}"),
                        |p, c, col| paint_repeat(p, c, &rep_mode, col),
                    )
                    .clicked()
                    {
                        app.cycle_repeat();
                    }
                    ui.label(mono(format_clock(cur as u32), 11.0, TEXT_PRIMARY));
                    let mut pos = cur;
                    let w = (ui.available_width() - 48.0).max(60.0);
                    if sleek_slider(ui, &mut pos, 0.0..=dur.max(1.0), w).changed() {
                        app.audio.seek_local(pos);
                    }
                    ui.label(mono(format_clock(dur as u32), 11.0, TEXT_MUTED));
                });
            });
            ui.add_space(6.0);
        }

        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut app.music_search)
                    .desired_width(180.0)
                    .hint_text("Search local music..."),
            );
            if action_btn(ui, "+ Files", true).clicked() {
                app.pick_local_files("music");
            }
            if action_btn(ui, "+ Folder", false).clicked() {
                app.pick_and_add_directory("music");
            }
            if action_btn(ui, "Rescan", false).clicked() {
                app.rescan_library();
            }
        });
        ui.add_space(4.0);
        ui.label(mono(
            format!("Dir: {}", app.library.directories.default_music_dir),
            10.2,
            TEXT_MUTED,
        ));
        ui.add_space(6.0);

        let q = app.music_search.to_lowercase();
        let tracks: Vec<_> = app
            .library
            .music
            .iter()
            .filter(|m| m.title.to_lowercase().contains(&q))
            .cloned()
            .collect();

        if tracks.is_empty() {
            card_frame(false).show(ui, |ui| {
                ui.label(body(
                    "No local tracks indexed yet. Drop .mp3 / .flac / .wav / .ogg files onto Kissa or click + Files / + Folder.",
                    11.5,
                    TEXT_SECONDARY,
                ));
            });
        } else {
            for t in tracks {
                let active =
                    app.config.audio_source.kind == "local" && app.config.audio_source.id == t.id;
                let resp = card_frame(active)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(semibold(&t.title, 12.2, TEXT_PRIMARY));
                                ui.label(body(
                                    format!(
                                        "{} · .{} · {}",
                                        t.subtitle,
                                        t.extension,
                                        format_bytes(t.size_bytes)
                                    ),
                                    10.8,
                                    TEXT_SECONDARY,
                                ));
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(mono(
                                    if active { "PLAYING" } else { "PLAY" },
                                    10.5,
                                    if active {
                                        ACCENT_AMBER_LIGHT
                                    } else {
                                        TEXT_MUTED
                                    },
                                ));
                            });
                        });
                    })
                    .response
                    .interact(Sense::click());
                if resp.clicked() {
                    app.play_local_track(&t, true);
                }
                ui.add_space(4.0);
            }
        }
    } else {
        // Music Packs tab (installed CC0 starter/expansion packs + 1-click CC0 downloads)
        let active_curated_id = app.active_curated_track.as_ref().map(|t| t.id.clone());
        let packs_snapshot = app.packs.clone();

        section_label(ui, &format!("Installed Packs ({})", packs_snapshot.len()));
        ui.add_space(4.0);

        if packs_snapshot.is_empty() {
            card_frame(false).show(ui, |ui| {
                ui.label(body(
                    "No curated music packs found — Kissa stations are running on the built-in offline synth fallback.",
                    11.2,
                    TEXT_SECONDARY,
                ));
            });
            ui.add_space(6.0);
        } else {
            for pack in &packs_snapshot {
                card_frame(false).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(semibold(&pack.name, 12.5, TEXT_PRIMARY))
                            .on_hover_text(pack.dir.display().to_string());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if !pack.bundled && action_btn(ui, "Remove", false).clicked() {
                                app.delete_user_pack(&pack.id);
                            }
                            ui.label(mono(
                                if pack.bundled {
                                    format!("Built-in · {}", pack.license)
                                } else {
                                    format!("Installed · {}", pack.license)
                                },
                                10.2,
                                ACCENT_AMBER_LIGHT,
                            ));
                        });
                    });
                    ui.label(body(&pack.description, 10.8, TEXT_SECONDARY));
                    ui.add_space(4.0);
                    for tr in &pack.tracks {
                        let is_playing = active_curated_id.as_deref() == Some(tr.id.as_str());
                        let row_resp = card_frame(is_playing)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(mono(&tr.mood, 9.8, ACCENT_AMBER));
                                    ui.label(semibold(&tr.title, 11.6, TEXT_PRIMARY));
                                    ui.label(body(
                                        format!(
                                            "— {} · ~{} BPM · {}",
                                            tr.artist,
                                            tr.bpm_hint,
                                            format_clock(tr.duration_secs.max(0.0) as u32)
                                        ),
                                        10.6,
                                        TEXT_SECONDARY,
                                    ));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.hyperlink_to(
                                            mono("CC0 ↗", 9.8, TEXT_MUTED),
                                            &tr.source_url,
                                        )
                                        .on_hover_text(&tr.source_url);
                                        ui.label(mono(
                                            if is_playing { "PLAYING" } else { "PLAY" },
                                            10.0,
                                            if is_playing {
                                                ACCENT_AMBER_LIGHT
                                            } else {
                                                TEXT_MUTED
                                            },
                                        ));
                                    });
                                });
                            })
                            .response
                            .interact(Sense::click())
                            .on_hover_text(format!(
                                "Source ({}): {}\nClick to play immediately",
                                tr.license, tr.source_url
                            ));
                        if row_resp.clicked() {
                            app.play_curated_track(tr, true);
                        }
                        ui.add_space(3.0);
                    }
                });
                ui.add_space(6.0);
            }
        }

        ui.add_space(4.0);
        section_label(ui, "Downloadable CC0 Expansion Packs");
        ui.add_space(4.0);

        let dl = app.pack_downloader.progress();
        for spec in DOWNLOADABLE_PACKS {
            let is_installed = packs_snapshot.iter().any(|p| p.id == spec.id);
            let is_downloading = dl.active_pack_id.as_deref() == Some(spec.id);

            card_frame(is_installed).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(semibold(spec.name, 12.2, TEXT_PRIMARY));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(mono(
                            format!(
                                "{} tracks · {} · {}",
                                spec.tracks.len(),
                                spec.approx_mb,
                                spec.license
                            ),
                            10.2,
                            TEXT_MUTED,
                        ));
                    });
                });
                ui.label(body(spec.description, 10.8, TEXT_SECONDARY));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if is_downloading {
                        ui.label(body(
                            format!(
                                "{} ({}/{})",
                                dl.status_label, dl.track_index, dl.total_tracks
                            ),
                            10.8,
                            ACCENT_AMBER_LIGHT,
                        ));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if action_btn(ui, "Cancel", false).clicked() {
                                app.cancel_pack_download();
                            }
                        });
                    } else if is_installed {
                        ui.label(mono("Installed in local packs", 10.5, ACCENT_AMBER_LIGHT));
                    } else {
                        ui.add_enabled_ui(dl.active_pack_id.is_none(), |ui| {
                            if action_btn(ui, "Download Pack", true).clicked() {
                                app.start_pack_download(spec.id);
                            }
                        });
                    }
                });
            });
            ui.add_space(6.0);
        }

        ui.horizontal(|ui| {
            ui.label(body(
                "All curated packs are verified CC0 1.0 Public Domain (see CREDITS.md).",
                10.5,
                TEXT_MUTED,
            ));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if action_btn(ui, "Rescan Packs", false).clicked() {
                    app.reload_packs();
                    app.toast(format!("Loaded {} curated packs", app.packs.len()));
                }
            });
        });
    }
}

// --- 3. Visuals ---
fn render_visuals(ui: &mut Ui, app: &mut KissaApp) {
    let local_lbl = format!("Local ({})", app.library.visuals.len());
    segmented_tabs(
        ui,
        &mut app.visuals_tab,
        &["Rooms", "Scene Packs", &local_lbl, "FX & Power"],
    );
    ui.add_space(8.0);

    if app.visuals_tab == 0 {
        app.ensure_room_thumbnails(ui.ctx());

        ui.horizontal(|ui| {
            ui.label(body(
                "Illustrated warm kissa rooms with living overlays",
                11.0,
                TEXT_SECONDARY,
            ));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let mut vector_on = app.config.prefer_vector_rooms;
                if pill_toggle(ui, &mut vector_on)
                    .on_hover_text(
                        "Switch between illustrated .webp rooms and procedural GPU vector rooms",
                    )
                    .changed()
                {
                    app.set_prefer_vector_rooms(vector_on);
                }
                ui.label(body("Vector Mode", 11.0, TEXT_SECONDARY));
            });
        });
        ui.add_space(6.0);

        for chunk in BUILTIN_CANVAS_SCENES.chunks(2) {
            ui.columns(2, |cols| {
                for (i, sc) in chunk.iter().enumerate() {
                    let active =
                        app.config.visual.kind == "canvas" && app.config.visual.id == sc.id;
                    let paired = scene_paired_sounds(sc.id);
                    let thumb_opt = if !app.config.prefer_vector_rooms {
                        app.room_thumbs.get(sc.id)
                    } else {
                        None
                    };
                    let resp = card_frame(active)
                        .show(&mut cols[i], |ui| {
                            let preview_h = if thumb_opt.is_some() { 64.0 } else { 26.0 };
                            let (bar_r, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width(), preview_h),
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
                                        if active {
                                            ACCENT_AMBER_BORDER
                                        } else {
                                            BORDER_SUBTLE
                                        },
                                    ),
                                    egui::StrokeKind::Inside,
                                );
                            } else {
                                paint_two_stop_swatch(
                                    ui.painter(),
                                    bar_r,
                                    sc.swatch[0],
                                    sc.swatch[1],
                                );
                            }
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(semibold(sc.name, 12.2, TEXT_PRIMARY));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    for &ch_id in paired.iter().rev() {
                                        let (ir, _) = ui
                                            .allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                                        paint_ambient_icon(
                                            ui.painter(),
                                            ir.center(),
                                            ch_id,
                                            if active {
                                                ACCENT_AMBER_LIGHT
                                            } else {
                                                TEXT_MUTED
                                            },
                                        );
                                    }
                                });
                            });
                            ui.label(body(sc.subtitle, 10.8, TEXT_SECONDARY));
                        })
                        .response
                        .interact(Sense::click());
                    if resp.clicked() {
                        app.select_canvas_scene(sc.id, sc.name);
                    }
                }
            });
            ui.add_space(6.0);
        }
    } else if app.visuals_tab == 1 {
        if !app.has_ffmpeg {
            card_frame(false).show(ui, |ui| {
                ui.label(body(
                    "FFmpeg was not detected on PATH — illustrated .webp rooms and photos work without it, while looping .webm / .ogv / .mp4 video packs require FFmpeg.",
                    11.0,
                    ACCENT_AMBER_LIGHT,
                ));
            });
            ui.add_space(6.0);
        }

        let vpacks = app.visual_packs.clone();
        section_label(
            ui,
            &format!("Installed Video Scene Packs ({})", vpacks.len()),
        );
        ui.add_space(4.0);

        if vpacks.is_empty() {
            card_frame(false).show(ui, |ui| {
                ui.label(body(
                    "No downloadable video packs installed yet. Pick a curated looping pack below or switch to Rooms.",
                    11.2,
                    TEXT_SECONDARY,
                ));
            });
            ui.add_space(6.0);
        } else {
            for pack in &vpacks {
                card_frame(false).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(semibold(&pack.name, 12.4, TEXT_PRIMARY))
                            .on_hover_text(pack.dir.display().to_string());
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if action_btn(ui, "Remove", false).clicked() {
                                app.delete_visual_pack(&pack.id);
                            }
                            ui.label(mono(
                                format!("Installed · {}", pack.license),
                                10.2,
                                ACCENT_AMBER_LIGHT,
                            ));
                        });
                    });
                    ui.label(body(&pack.description, 10.8, TEXT_SECONDARY));
                    ui.add_space(4.0);
                    for item in &pack.items {
                        let is_playing = app.config.visual.kind == "video"
                            && app.config.visual.id == item.file_path.to_string_lossy();
                        let row_resp = card_frame(is_playing)
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(semibold(&item.title, 11.6, TEXT_PRIMARY));
                                    ui.label(body(
                                        format!("— {} · {}", item.author, item.license),
                                        10.5,
                                        TEXT_SECONDARY,
                                    ));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.hyperlink_to(
                                            mono("Source ↗", 9.8, TEXT_MUTED),
                                            &item.source_url,
                                        )
                                        .on_hover_text(&item.source_url);
                                        ui.label(mono(
                                            if is_playing { "ACTIVE" } else { "SET" },
                                            10.0,
                                            if is_playing {
                                                ACCENT_AMBER_LIGHT
                                            } else {
                                                TEXT_MUTED
                                            },
                                        ));
                                    });
                                });
                            })
                            .response
                            .interact(Sense::click())
                            .on_hover_text(format!(
                                "Pack: {} · ID: {} · Paired room: {}\nSource ({}): {}",
                                item.pack_id,
                                item.id,
                                item.paired_room_id,
                                item.license,
                                item.source_url
                            ));
                        if row_resp.clicked() {
                            app.select_curated_visual(item);
                        }
                        ui.add_space(3.0);
                    }
                });
                ui.add_space(6.0);
            }
        }

        ui.add_space(4.0);
        section_label(ui, "Downloadable CC0 / CC-BY Video Scene Packs");
        ui.add_space(4.0);

        let dl = app.pack_downloader.progress();
        for spec in DOWNLOADABLE_VISUAL_PACKS {
            let is_installed = vpacks.iter().any(|p| p.id == spec.id);
            let is_downloading = dl.active_pack_id.as_deref() == Some(spec.id);

            card_frame(is_installed).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(semibold(spec.name, 12.2, TEXT_PRIMARY));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(mono(
                            format!(
                                "{} scenes · {} · {}",
                                spec.items.len(),
                                spec.approx_mb,
                                spec.license
                            ),
                            10.2,
                            TEXT_MUTED,
                        ));
                    });
                });
                ui.label(body(spec.description, 10.8, TEXT_SECONDARY));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if is_downloading {
                        ui.label(body(
                            format!(
                                "{} ({}/{})",
                                dl.status_label, dl.track_index, dl.total_tracks
                            ),
                            10.8,
                            ACCENT_AMBER_LIGHT,
                        ));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if action_btn(ui, "Cancel", false).clicked() {
                                app.cancel_pack_download();
                            }
                        });
                    } else if is_installed {
                        ui.label(mono("Installed locally", 10.5, ACCENT_AMBER_LIGHT));
                    } else {
                        ui.add_enabled_ui(dl.active_pack_id.is_none(), |ui| {
                            if action_btn(ui, "Download Pack", true).clicked() {
                                app.start_visual_pack_download(spec.id);
                            }
                        });
                    }
                });
            });
            ui.add_space(6.0);
        }

        ui.horizontal(|ui| {
            ui.label(body(
                "Wikimedia Commons video attributions listed in CREDITS.md.",
                10.5,
                TEXT_MUTED,
            ));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if action_btn(ui, "Rescan Packs", false).clicked() {
                    app.reload_visual_packs();
                    app.toast(format!(
                        "Loaded {} video scene packs",
                        app.visual_packs.len()
                    ));
                }
            });
        });
    } else if app.visuals_tab == 2 {
        ui.horizontal_wrapped(|ui| {
            if action_btn(ui, "+ Photo / Video", true).clicked() {
                app.pick_local_files("visuals");
            }
            if action_btn(ui, "+ Folder", false).clicked() {
                app.pick_and_add_directory("visuals");
            }
            if action_btn(ui, "Rescan", false).clicked() {
                app.rescan_library();
            }
        });
        ui.add_space(4.0);
        ui.label(mono(
            format!("Dir: {}", app.library.directories.default_visuals_dir),
            10.2,
            TEXT_MUTED,
        ));
        ui.add_space(6.0);

        let items = app.library.visuals.clone();
        if items.is_empty() {
            card_frame(false).show(ui, |ui| {
                ui.label(body(
                    "Drop .mp4, .webm, .jpg, .png, or .webp files onto Kissa — everything stays local.",
                    11.5,
                    TEXT_SECONDARY,
                ));
            });
        } else {
            for item in items {
                let active = app.config.visual.id == item.file_path;
                let resp = card_frame(active)
                    .show(ui, |ui| {
                        ui.label(semibold(&item.title, 12.2, TEXT_PRIMARY));
                        ui.label(body(
                            format!(
                                "{:?} · .{} · {}",
                                item.kind,
                                item.extension,
                                format_bytes(item.size_bytes)
                            ),
                            10.8,
                            TEXT_SECONDARY,
                        ));
                    })
                    .response
                    .interact(Sense::click());
                if resp.clicked() {
                    app.select_local_visual(&item);
                }
                ui.add_space(4.0);
            }
        }
    } else {
        let mut changed = false;
        card_frame(false).show(ui, |ui| {
            changed |= fx_slider_row(
                ui,
                "Rain Overlay",
                &mut app.config.visual_fx.rain_overlay,
                0.0..=1.0,
            );
            changed |= fx_slider_row(
                ui,
                "Falling Snow",
                &mut app.config.visual_fx.snow_overlay,
                0.0..=1.0,
            );
            changed |= fx_slider_row(
                ui,
                "CRT Scanlines",
                &mut app.config.visual_fx.crt_scanlines,
                0.0..=1.0,
            );
            changed |= fx_slider_row(
                ui,
                "Vignette",
                &mut app.config.visual_fx.vignette,
                0.0..=1.0,
            );
            changed |= fx_slider_row(ui, "Dimmer", &mut app.config.visual_fx.dim, 0.0..=0.75);
            changed |= fx_slider_row(
                ui,
                "Warm Tint",
                &mut app.config.visual_fx.warm_tint,
                0.0..=1.0,
            );
        });

        ui.add_space(6.0);
        card_frame(false).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(body(
                    "Low-Power Mode (L) — pauses particles",
                    11.8,
                    TEXT_PRIMARY,
                ));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    changed |= pill_toggle(ui, &mut app.config.visual_fx.low_power_mode).changed();
                });
            });
            ui.horizontal(|ui| {
                ui.label(body("Pause Animation When Minimized", 11.8, TEXT_PRIMARY));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    changed |=
                        pill_toggle(ui, &mut app.config.visual_fx.pause_when_hidden).changed();
                });
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(body("Render FPS Cap", 11.8, TEXT_SECONDARY));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let mut fps_idx = match app.config.visual_fx.fps_cap {
                        15 => 0,
                        60 => 2,
                        _ => 1,
                    };
                    if segmented_tabs(ui, &mut fps_idx, &["15 FPS", "30 FPS", "60 FPS"]) {
                        app.config.visual_fx.fps_cap = match fps_idx {
                            0 => 15,
                            2 => 60,
                            _ => 30,
                        };
                        changed = true;
                    }
                });
            });
        });

        if changed {
            app.save_config();
        }
    }
}

fn fx_slider_row(
    ui: &mut Ui,
    label: &str,
    val: &mut f32,
    range: std::ops::RangeInclusive<f32>,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.set_min_width(110.0);
        ui.label(body(label, 11.8, TEXT_PRIMARY));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(mono(
                format!("{}%", (*val * 100.0).round() as i32),
                10.5,
                ACCENT_AMBER_LIGHT,
            ));
            let w = (ui.available_width() - 12.0).clamp(110.0, 210.0);
            changed = sleek_slider(ui, val, range, w).changed();
        });
    });
    changed
}

// --- 4. Sounds ---
fn render_sounds(ui: &mut Ui, app: &mut KissaApp) {
    let any_active = app.config.ambience.values().any(|&v| v > 0.01)
        || app.config.custom_ambience.values().any(|&v| v > 0.01);

    ui.horizontal(|ui| {
        let mut keep = app.config.keep_ambience_when_paused;
        if pill_toggle(ui, &mut keep).changed() {
            app.set_keep_ambience_when_paused(keep);
        }
        ui.label(body(
            "Keep playing when music is paused",
            11.5,
            TEXT_PRIMARY,
        ));
        if any_active {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if action_btn(ui, "Clear All", false).clicked() {
                    app.clear_ambience();
                }
            });
        }
    });
    ui.add_space(6.0);

    section_label(ui, "Quick Mix Presets");
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        for preset in AMBIENT_MIX_PRESETS {
            let btn = egui::Button::new(body(preset.name, 11.2, TEXT_PRIMARY))
                .fill(GLASS_CARD)
                .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                .corner_radius(CornerRadius::same(99));
            if ui.add(btn).clicked() {
                app.apply_ambient_mix_preset(preset.name, preset.channels);
            }
        }
    });
    ui.add_space(8.0);

    let paired_ids = scene_paired_sounds(&app.config.visual.id);
    let scene_channels: Vec<_> = AMBIENT_CHANNELS
        .iter()
        .filter(|c| paired_ids.contains(&c.id))
        .collect();
    let other_channels: Vec<_> = AMBIENT_CHANNELS
        .iter()
        .filter(|c| !paired_ids.contains(&c.id))
        .collect();

    if !scene_channels.is_empty() {
        section_label(ui, "Scene Sounds");
        ui.add_space(4.0);
        render_ambient_grid(ui, app, &scene_channels);
        ui.add_space(6.0);
    }

    if !other_channels.is_empty() {
        section_label(ui, "All Room Textures");
        ui.add_space(4.0);
        render_ambient_grid(ui, app, &other_channels);
    }

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        section_label(
            ui,
            &format!("Local Ambient Loops ({})", app.library.ambient_sounds.len()),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if action_btn(ui, "Rescan", false).clicked() {
                app.rescan_library();
            }
            if action_btn(ui, "+ Folder", false).clicked() {
                app.pick_and_add_directory("sounds");
            }
            if action_btn(ui, "+ Files", true).clicked() {
                app.pick_local_files("sounds");
            }
        });
    });
    ui.add_space(4.0);

    let local_sounds = app.library.ambient_sounds.clone();
    if local_sounds.is_empty() {
        card_frame(false).show(ui, |ui| {
            ui.label(body(
                "Drop .mp3 / .wav / .ogg / .flac loops into your sounds folder or click + Files to layer custom ambiences.",
                11.0,
                TEXT_SECONDARY,
            ));
        });
    } else {
        for chunk in local_sounds.chunks(2) {
            ui.columns(2, |cols| {
                for (i, item) in chunk.iter().enumerate() {
                    let mut level = app
                        .config
                        .custom_ambience
                        .get(&item.id)
                        .copied()
                        .unwrap_or(0.0);
                    let active = level > 0.01;
                    card_frame(active).show(&mut cols[i], |ui| {
                        ui.horizontal(|ui| {
                            let (ir, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                            paint_ambient_icon(
                                ui.painter(),
                                ir.center(),
                                "vinyl",
                                if active {
                                    ACCENT_AMBER_LIGHT
                                } else {
                                    TEXT_SECONDARY
                                },
                            );
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 0.0;
                                ui.set_max_width(105.0);
                                ui.add(
                                    egui::Label::new(semibold(&item.title, 11.8, TEXT_PRIMARY))
                                        .truncate(),
                                );
                                ui.label(body(
                                    format!("{} · .{}", item.subtitle, item.extension),
                                    10.0,
                                    TEXT_SECONDARY,
                                ));
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let txt = if active {
                                    format!("{}%", (level * 100.0).round() as i32)
                                } else {
                                    "Off".to_string()
                                };
                                let pill = egui::Button::new(mono(
                                    txt,
                                    10.5,
                                    if active {
                                        ACCENT_AMBER_LIGHT
                                    } else {
                                        TEXT_MUTED
                                    },
                                ))
                                .fill(if active {
                                    ACCENT_AMBER_BG
                                } else {
                                    GLASS_CARD_HOVER
                                })
                                .corner_radius(CornerRadius::same(6));
                                if ui.add(pill).clicked() {
                                    app.set_custom_ambience_level(
                                        item,
                                        if active { 0.0 } else { 0.45 },
                                    );
                                }
                            });
                        });
                        ui.add_space(4.0);
                        if sleek_slider(ui, &mut level, 0.0..=1.0, ui.available_width()).changed() {
                            app.set_custom_ambience_level(item, level);
                        }
                    });
                }
            });
            ui.add_space(5.0);
        }
    }
}

fn render_ambient_grid(
    ui: &mut Ui,
    app: &mut KissaApp,
    channels: &[&crate::models::AmbientChannelDef],
) {
    for chunk in channels.chunks(2) {
        ui.columns(2, |cols| {
            for (i, ch) in chunk.iter().enumerate() {
                let mut level = app.config.ambience.get(ch.id).copied().unwrap_or(0.0);
                let active = level > 0.01;
                card_frame(active).show(&mut cols[i], |ui| {
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::hover());
                        paint_ambient_icon(
                            ui.painter(),
                            ir.center(),
                            ch.id,
                            if active {
                                ACCENT_AMBER_LIGHT
                            } else {
                                TEXT_SECONDARY
                            },
                        );
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.label(semibold(ch.name, 12.0, TEXT_PRIMARY));
                            ui.label(body(ch.description, 10.2, TEXT_SECONDARY));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let txt = if active {
                                format!("{}%", (level * 100.0).round() as i32)
                            } else {
                                "Off".to_string()
                            };
                            let pill = egui::Button::new(mono(
                                txt,
                                10.5,
                                if active {
                                    ACCENT_AMBER_LIGHT
                                } else {
                                    TEXT_MUTED
                                },
                            ))
                            .fill(if active {
                                ACCENT_AMBER_BG
                            } else {
                                GLASS_CARD_HOVER
                            })
                            .corner_radius(CornerRadius::same(6));
                            if ui.add(pill).clicked() {
                                app.set_ambience_level(ch.id, if active { 0.0 } else { 0.45 });
                            }
                        });
                    });
                    ui.add_space(4.0);
                    if sleek_slider(ui, &mut level, 0.0..=1.0, ui.available_width()).changed() {
                        app.set_ambience_level(ch.id, level);
                    }
                });
            }
        });
        ui.add_space(5.0);
    }
}

// --- 5. Scenes ---
fn render_scenes(ui: &mut Ui, app: &mut KissaApp) {
    let scenes = app.scenes.clone();
    for chunk in scenes.chunks(2) {
        ui.columns(2, |cols| {
            for (i, sc) in chunk.iter().enumerate() {
                let active = app.config.active_scene_id == sc.id;
                let resp = card_frame(active)
                    .show(&mut cols[i], |ui| {
                        let col =
                            Color32::from_rgb(sc.accent_rgb[0], sc.accent_rgb[1], sc.accent_rgb[2]);
                        let (bar_r, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 5.0),
                            Sense::hover(),
                        );
                        ui.painter().rect_filled(bar_r, CornerRadius::same(3), col);
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(semibold(&sc.mood, 10.0, col));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if !sc.builtin {
                                    if icon_small_btn(ui, 20.0, false, "Delete Scene", paint_trash)
                                        .clicked()
                                    {
                                        app.delete_scene(&sc.id);
                                    }
                                } else {
                                    for ch_id in sc.ambience.keys().take(3) {
                                        let (ir, _) = ui
                                            .allocate_exact_size(Vec2::splat(13.0), Sense::hover());
                                        paint_ambient_icon(
                                            ui.painter(),
                                            ir.center(),
                                            ch_id,
                                            if active {
                                                ACCENT_AMBER_LIGHT
                                            } else {
                                                TEXT_MUTED
                                            },
                                        );
                                    }
                                }
                            });
                        });
                        ui.label(semibold(&sc.name, 12.5, TEXT_PRIMARY));
                        ui.label(body(&sc.description, 10.8, TEXT_SECONDARY));
                    })
                    .response
                    .interact(Sense::click());
                if resp.clicked() {
                    app.apply_scene(sc.clone());
                }
            }
        });
        ui.add_space(6.0);
    }

    ui.add_space(6.0);
    section_label(ui, "Save Current Atmosphere");
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut app.new_scene_name)
                .desired_width(210.0)
                .hint_text("Scene name..."),
        );
        ui.add(
            egui::TextEdit::singleline(&mut app.new_scene_mood)
                .desired_width(90.0)
                .hint_text("MOOD"),
        );
        if action_btn(ui, "Save", true).clicked() && !app.new_scene_name.trim().is_empty() {
            let name = app.new_scene_name.trim().to_string();
            let mood = app.new_scene_mood.trim().to_uppercase();
            app.new_scene_name.clear();
            app.save_current_scene(
                name,
                if mood.is_empty() {
                    "CUSTOM".into()
                } else {
                    mood
                },
            );
        }
    });
}

// --- 6. History ---
fn render_history(ui: &mut Ui, app: &mut KissaApp) {
    if app.history.is_empty() {
        card_frame(false).show(ui, |ui| {
            ui.label(body(
                "Your recent stations, local tracks, and scenes will appear here locally.",
                11.8,
                TEXT_SECONDARY,
            ));
        });
        return;
    }
    ui.horizontal(|ui| {
        section_label(ui, &format!("{} Recent Entries", app.history.len()));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if action_btn(ui, "Clear History", false).clicked() {
                app.clear_history();
            }
        });
    });
    ui.add_space(6.0);

    let entries = app.history.clone();
    for h in entries {
        let resp = card_frame(false)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(semibold(&h.title, 12.2, TEXT_PRIMARY));
                        ui.label(body(
                            format!("{} · {}", h.kind.to_uppercase(), h.subtitle),
                            10.8,
                            TEXT_SECONDARY,
                        ));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(mono(
                            format_relative_time(h.timestamp_unix),
                            10.5,
                            TEXT_MUTED,
                        ));
                    });
                });
            })
            .response
            .interact(Sense::click());
        if resp.clicked() {
            app.replay_history(&h);
        }
        ui.add_space(4.0);
    }
}

// --- 7. Share ---
fn render_share(ui: &mut Ui, app: &mut KissaApp) {
    let json = serde_json::json!({
        "v": 1,
        "visual": if app.config.visual.kind == "canvas" { Some(&app.config.visual) } else { None },
        "visualFx": &app.config.visual_fx,
        "eqPresetId": &app.config.eq_preset_id,
        "eqBands": &app.config.eq_bands,
        "tapeCutoffHz": app.config.tape_cutoff_hz,
        "ambience": &app.config.ambience,
        "audioSource": if app.config.audio_source.kind == "station" { Some(&app.config.audio_source) } else { None },
    })
    .to_string();
    let code = format!("lofi-scene-v1:{}", B64.encode(json.as_bytes()));

    section_label(ui, "Export Current Atmosphere");
    ui.add_space(4.0);
    let mut ro = code.clone();
    ui.add(
        egui::TextEdit::multiline(&mut ro)
            .desired_rows(3)
            .desired_width(f32::INFINITY)
            .font(egui::TextStyle::Monospace),
    );
    ui.add_space(4.0);
    if action_btn(ui, "Copy Scene Code", true).clicked() {
        if let Ok(mut cb) = arboard::Clipboard::new() {
            let _ = cb.set_text(code);
            app.toast("Scene code copied to clipboard");
        }
    }

    ui.add_space(10.0);
    section_label(ui, "Import Shared Code or JSON");
    ui.add_space(4.0);
    ui.add(
        egui::TextEdit::multiline(&mut app.share_import_text)
            .hint_text("Paste lofi-scene-v1:... or JSON here")
            .desired_rows(3)
            .desired_width(f32::INFINITY)
            .font(egui::TextStyle::Monospace),
    );
    ui.add_space(4.0);
    if action_btn(ui, "Apply Imported Scene", false).clicked() {
        let raw = app.share_import_text.trim().to_string();
        if !raw.is_empty() {
            app.import_share_code(&raw);
        }
    }
}

// --- 8. Keys ---
fn render_keys(ui: &mut Ui, app: &mut KissaApp) {
    let rows = [
        ("Space", "Play / Pause"),
        ("Left / Right", "Prev / Next Station or Track"),
        ("N / P", "Next / Previous Track"),
        ("Up / Down", "Volume Up / Down"),
        ("M", "Mute / Unmute All"),
        ("V", "Cycle Visual Room"),
        ("L", "Low-Power Mode"),
        ("H", "Hide / Show HUD (Cinema)"),
        ("F", "Toggle Fullscreen"),
        ("G", "Open Plugin Manager"),
        ("1 - 9, 0", "Toggle Dock Modules"),
        ("? / Esc", "Shortcuts / Close Panel"),
    ];
    for chunk in rows.chunks(2) {
        ui.columns(2, |cols| {
            for (i, &(k, desc)) in chunk.iter().enumerate() {
                card_frame(false).show(&mut cols[i], |ui| {
                    ui.horizontal(|ui| {
                        ui.label(body(desc, 11.2, TEXT_PRIMARY));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            kbd_badge(ui, k);
                        });
                    });
                });
            }
        });
        ui.add_space(4.0);
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if action_btn(ui, "Plugin Manager (G)", false).clicked() {
            app.toggle_plugin_manager();
        }
        if action_btn(ui, "Cinema Mode (H)", false).clicked() {
            app.toggle_hud();
        }
    });
}

// --- 9. Focus ---
fn render_focus(ui: &mut Ui, app: &mut KissaApp) {
    let total_sec = if app.focus_is_break {
        app.config.break_minutes.max(1) * 60
    } else {
        app.config.focus_minutes.max(1) * 60
    };
    let progress = 1.0 - (app.focus_remaining_sec as f32 / total_sec as f32).clamp(0.0, 1.0);

    card_frame(false).show(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.horizontal_wrapped(|ui| {
                for &(lbl, is_break, mins) in &[
                    ("Focus 25m", false, 25_u32),
                    ("Deep 50m", false, 50),
                    ("Break 5m", true, 5),
                    ("Long 15m", true, 15),
                ] {
                    if action_btn(ui, lbl, false).clicked() {
                        app.focus_running = false;
                        app.focus_is_break = is_break;
                        app.focus_remaining_sec = mins * 60;
                    }
                }
            });
            ui.add_space(8.0);

            let (ring_rect, _) = ui.allocate_exact_size(Vec2::splat(106.0), Sense::hover());
            let accent = if app.focus_is_break {
                ACCENT_ROSE
            } else {
                ACCENT_AMBER
            };
            circular_timer_ring(
                ui.painter(),
                ring_rect.center(),
                46.0,
                4.5_f32,
                progress,
                accent,
            );
            ui.painter().text(
                ring_rect.center() + Vec2::new(0.0, -4.0),
                Align2::CENTER_CENTER,
                format_clock(app.focus_remaining_sec),
                egui::FontId::monospace(21.0),
                TEXT_PRIMARY,
            );
            ui.painter().text(
                ring_rect.center() + Vec2::new(0.0, 15.0),
                Align2::CENTER_CENTER,
                if app.focus_is_break { "BREAK" } else { "FOCUS" },
                egui::FontId::proportional(9.5),
                ACCENT_AMBER_LIGHT,
            );

            ui.label(body(
                format!(
                    "Completed sessions: {}",
                    app.config.completed_focus_sessions
                ),
                11.0,
                TEXT_SECONDARY,
            ));
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                if action_btn(
                    ui,
                    if app.focus_running {
                        "Pause"
                    } else {
                        "Start Focus"
                    },
                    true,
                )
                .clicked()
                {
                    app.focus_running = !app.focus_running;
                }
                if action_btn(ui, "Reset", false).clicked() {
                    app.focus_running = false;
                    let mins = if app.focus_is_break {
                        app.config.break_minutes
                    } else {
                        app.config.focus_minutes
                    };
                    app.focus_remaining_sec = mins.max(1) * 60;
                }
                if action_btn(ui, "Skip", false).clicked() {
                    app.skip_focus_phase();
                }
                let pinned = app.config.focus_widget_pinned;
                if icon_small_btn(ui, 26.0, pinned, "Pin Mini-Widget", |p, c, col| {
                    paint_pin(p, c, pinned, col);
                })
                .clicked()
                {
                    app.toggle_focus_pin();
                }
            });
        });
    });

    ui.add_space(6.0);
    card_frame(false).show(ui, |ui| {
        let mut focus_m = app.config.focus_minutes as f32;
        let mut break_m = app.config.break_minutes as f32;
        ui.horizontal(|ui| {
            ui.label(body("Focus", 11.5, TEXT_SECONDARY));
            if sleek_slider(ui, &mut focus_m, 10.0..=90.0, 95.0).changed() {
                app.config.focus_minutes = focus_m.round() as u32;
                if !app.focus_running && !app.focus_is_break {
                    app.focus_remaining_sec = app.config.focus_minutes * 60;
                }
                app.save_config();
            }
            ui.label(mono(
                format!("{}m", app.config.focus_minutes),
                11.0,
                ACCENT_AMBER_LIGHT,
            ));
            ui.add_space(8.0);
            ui.label(body("Break", 11.5, TEXT_SECONDARY));
            if sleek_slider(ui, &mut break_m, 1.0..=30.0, 75.0).changed() {
                app.config.break_minutes = break_m.round() as u32;
                if !app.focus_running && app.focus_is_break {
                    app.focus_remaining_sec = app.config.break_minutes * 60;
                }
                app.save_config();
            }
            ui.label(mono(
                format!("{}m", app.config.break_minutes),
                11.0,
                ACCENT_AMBER_LIGHT,
            ));
        });

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(body("Chime Tone", 11.5, TEXT_SECONDARY));
            for &(id, lbl) in &[
                ("bell", "Bell"),
                ("bowl", "Singing Bowl"),
                ("rhodes", "Soft Rhodes"),
            ] {
                let on = app.config.focus_chime == id;
                let btn = egui::Button::new(if on {
                    semibold(lbl, 11.0, ACCENT_AMBER_LIGHT)
                } else {
                    body(lbl, 11.0, TEXT_SECONDARY)
                })
                .fill(if on {
                    ACCENT_AMBER_BG
                } else {
                    GLASS_CARD_HOVER
                })
                .corner_radius(CornerRadius::same(7));
                if ui.add(btn).clicked() {
                    app.set_focus_chime(id);
                }
            }
        });
    });

    ui.add_space(8.0);
    section_label(ui, "Session Goals");
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let resp = ui.add(
            egui::TextEdit::singleline(&mut app.new_task_text)
                .desired_width(270.0)
                .hint_text("Add a focus task..."),
        );
        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if (action_btn(ui, "Add", true).clicked() || enter) && !app.new_task_text.trim().is_empty()
        {
            let text = app.new_task_text.trim().to_string();
            app.new_task_text.clear();
            app.add_focus_task(text);
        }
    });
    ui.add_space(4.0);
    let tasks = app.config.focus_tasks.clone();
    for task in tasks {
        ui.horizontal(|ui| {
            let mut done = task.done;
            if ui.checkbox(&mut done, &task.text).changed() {
                app.toggle_focus_task(&task.id);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icon_small_btn(ui, 20.0, false, "Remove Task", paint_trash).clicked() {
                    app.delete_focus_task(&task.id);
                }
            });
        });
    }
}

// --- 10. Sleep ---
fn render_sleep(ui: &mut Ui, app: &mut KissaApp) {
    let progress = if app.sleep_running {
        1.0 - (app.sleep_remaining_sec as f32 / app.sleep_total_sec.max(1) as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };

    card_frame(false).show(ui, |ui| {
        ui.vertical_centered(|ui| {
            let (ring_r, _) = ui.allocate_exact_size(Vec2::splat(106.0), Sense::hover());
            circular_timer_ring(
                ui.painter(),
                ring_r.center(),
                46.0,
                4.5_f32,
                progress,
                ACCENT_ROSE,
            );
            let txt = if app.sleep_running {
                format_clock(app.sleep_remaining_sec)
            } else {
                "Off".to_string()
            };
            ui.painter().text(
                ring_r.center(),
                Align2::CENTER_CENTER,
                txt,
                egui::FontId::monospace(21.0),
                TEXT_PRIMARY,
            );
            ui.add_space(4.0);
            ui.label(body(
                "Music & ambience fade gently over the final 30s. Canceling restores volume.",
                11.0,
                TEXT_SECONDARY,
            ));
            ui.add_space(8.0);

            ui.horizontal_wrapped(|ui| {
                for &(lbl, mins) in &[
                    ("Nap 15m", 15_u32),
                    ("Drift 30m", 30),
                    ("Settle 45m", 45),
                    ("Sleep 60m", 60),
                    ("Cycle 90m", 90),
                ] {
                    if action_btn(ui, lbl, false).clicked() {
                        app.start_sleep(mins);
                    }
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let mut custom_m = app.custom_sleep_minutes as f32;
                ui.label(body("Custom", 11.5, TEXT_SECONDARY));
                if sleek_slider(ui, &mut custom_m, 5.0..=180.0, 130.0).changed() {
                    app.custom_sleep_minutes = custom_m.round() as u32;
                }
                ui.label(mono(
                    format!("{}m", app.custom_sleep_minutes),
                    11.0,
                    ACCENT_AMBER_LIGHT,
                ));
                if action_btn(ui, "Start", true).clicked() {
                    app.start_sleep(app.custom_sleep_minutes);
                }
                if app.sleep_running && action_btn(ui, "Cancel", false).clicked() {
                    app.cancel_sleep();
                }
            });
        });
    });
}

fn paint_two_stop_swatch(painter: &egui::Painter, rect: Rect, left: Color32, right: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), left);
    mesh.colored_vertex(rect.right_top(), right);
    mesh.colored_vertex(rect.left_bottom(), left);
    mesh.colored_vertex(rect.right_bottom(), right);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 3, 2);
    painter.add(Shape::mesh(mesh));
    painter.rect_stroke(
        rect,
        CornerRadius::same(6),
        Stroke::new(1.0_f32, BORDER_SUBTLE),
        egui::StrokeKind::Inside,
    );
}
