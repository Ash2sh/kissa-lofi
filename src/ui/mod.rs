pub mod dock;
pub mod hud;
pub mod icons;
pub mod popovers;
pub mod scenes;
pub mod theme;
pub mod widgets;

use crate::audio::AudioEngine;
use crate::models::{
    builtin_eq_presets, AppConfig, AudioSourceRef, DockModuleSpec, EqPreset, FocusTask,
    HistoryEntry, LibrarySnapshot, LofiStation, MediaItem, MediaKind, PluginHostCommand,
    PluginPanelView, PluginRegistrySnapshot, ScenePreset, VisualSource, AMBIENT_CHANNELS,
    BUILTIN_STATIONS, WELCOME_VIBES,
};
use crate::packs::{
    discover_packs, discover_visual_packs, ffmpeg_available, remove_user_pack, remove_visual_pack,
    resolve_illustrated_room, tracks_for_station, CuratedTrack, CuratedVisual, LoadedPack,
    LoadedVisualPack, PackDownloader,
};
use crate::plugins::{PluginEvent, PluginManager};
use crate::storage::{classify_media_path, now_unix, strip_windows_verbatim_prefix, LocalStorage};
use crate::ui::dock::{show_dock, DockViewState};
use crate::ui::hud::{
    show_drop_overlay, show_now_playing_overlay, show_pinned_focus_widget, show_top_hud,
    show_welcome_vibe_picker,
};
use crate::ui::popovers::show_active_popover;
use crate::ui::scenes::{SceneRenderer, BUILTIN_CANVAS_SCENES};
use crate::ui::theme::{
    apply_kissa_theme, body, elevated_glass_frame, BORDER_SUBTLE, GLASS_SURFACE, TEXT_PRIMARY,
    TEXT_SECONDARY,
};
use crate::video::BackgroundMedia;
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use egui::{
    Align2, Color32, CornerRadius, Frame, Key, Margin, RichText, Stroke, Vec2, ViewportCommand,
};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

fn next_shuffled_index(cur: usize, len: usize) -> usize {
    if len <= 1 {
        return 0;
    }
    let step = 1 + (now_unix() as usize % (len - 1));
    (cur + step) % len
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActivePanel {
    Builtin(String),
    ExternalPlugin {
        plugin_id: String,
        module_id: String,
    },
    PluginManager,
}

pub struct StartupOverrides {
    pub video_path: Option<PathBuf>,
    pub audio_path: Option<PathBuf>,
    pub auto_play: bool,
    pub rain_level: Option<f32>,
    pub apply_wasm_tape: bool,
    pub screenshot_path: Option<PathBuf>,
    pub show_welcome: bool,
}

pub struct KissaApp {
    pub storage: LocalStorage,
    pub config: AppConfig,
    pub library: LibrarySnapshot,
    pub packs: Vec<LoadedPack>,
    pub visual_packs: Vec<LoadedVisualPack>,
    pub room_thumbs: HashMap<String, egui::TextureHandle>,
    pub has_ffmpeg: bool,
    pub active_curated_track: Option<CuratedTrack>,
    pub station_track_idx: HashMap<String, usize>,
    pub pack_downloader: PackDownloader,
    pub scenes: Vec<ScenePreset>,
    pub history: Vec<HistoryEntry>,
    pub plugin_mgr: PluginManager,
    pub plugin_snap: PluginRegistrySnapshot,
    pub audio: AudioEngine,
    pub media: BackgroundMedia,
    pub renderer: SceneRenderer,

    pub active_panel: Option<ActivePanel>,
    pub active_plugin_panel: Option<PluginPanelView>,
    pub hud_hidden: bool,
    pub fullscreen: bool,
    pub menu_open: bool,
    pub more_tray_open: bool,
    pub device_picker_open: bool,
    pub welcome_open: bool,
    pub welcome_selected_idx: usize,
    pub audio_devices: Vec<String>,

    // UI transient inputs & sub-tabs
    pub music_tab: usize,
    pub visuals_tab: usize,
    pub plugin_mgr_tab: usize,
    pub music_mood_filter: Option<&'static str>,
    pub custom_sleep_minutes: u32,
    pub music_search: String,
    pub new_eq_name: String,
    pub new_scene_name: String,
    pub new_scene_mood: String,
    pub new_task_text: String,
    pub share_import_text: String,

    // Timers & Animation state
    pub focus_running: bool,
    pub focus_is_break: bool,
    pub focus_remaining_sec: u32,
    pub sleep_running: bool,
    pub sleep_remaining_sec: u32,
    pub sleep_total_sec: u32,
    pub hud_alpha: f32,
    pub vinyl_angle: f32,
    pub smoothed_bands: [f32; 8],
    last_pointer_activity: Instant,
    last_sec_tick: Instant,
    last_frame: Instant,

    // Toast
    toast_msg: Option<(String, Instant)>,
    pending_visual_init: bool,
    startup_overrides: Option<StartupOverrides>,
    screenshot_target: Option<PathBuf>,
    screenshot_requested: bool,
    frame_count: u32,
}

impl KissaApp {
    pub fn new(cc: &eframe::CreationContext<'_>, overrides: StartupOverrides) -> Self {
        apply_kissa_theme(&cc.egui_ctx);

        let storage = LocalStorage::new(LocalStorage::default_app_dir())
            .expect("Failed initializing Kissa local data directory");
        let config = storage.load_config();
        let scenes = storage.load_scenes();
        let history = storage.load_history();
        let library = storage.scan_library(&config);
        let packs = discover_packs(&storage.packs_dir);
        let visual_packs = discover_visual_packs(&storage.visual_packs_dir);
        let has_ffmpeg = ffmpeg_available();
        let mut active_curated_track = None;

        let _ = PluginManager::ensure_starter_wasm_plugins(&storage.plugins_dir);
        let mut plugin_mgr = PluginManager::new(&config.disabled_plugins);
        let mut plugin_dirs = vec![storage.plugins_dir.clone()];
        plugin_dirs.extend(config.custom_plugin_dirs.iter().map(PathBuf::from));
        plugin_mgr.reload(&plugin_dirs);
        let plugin_snap = plugin_mgr.snapshot();

        let mut audio = AudioEngine::new(config.audio_output_device.as_deref());
        audio.set_volume(config.volume);
        audio.set_muted(config.muted);
        audio.set_eq(config.eq_bands);
        audio.set_eq_enabled(config.eq_enabled);
        audio.set_tape_cutoff(config.tape_cutoff_hz);
        audio.set_ambience(&config.ambience);
        audio.set_keep_ambience_when_paused(config.keep_ambience_when_paused);
        audio.set_crossfade_secs(config.crossfade_secs);
        for item in &library.ambient_sounds {
            if let Some(&lvl) = config.custom_ambience.get(&item.id) {
                if lvl > 0.01 {
                    let _ =
                        audio.set_custom_ambience(&item.id, PathBuf::from(&item.file_path), lvl);
                }
            }
        }
        let audio_devices = AudioEngine::list_output_devices();

        // Prepare initial audio source
        if config.audio_source.kind == "local" {
            if let Some(track) = library
                .music
                .iter()
                .find(|m| m.id == config.audio_source.id)
            {
                let _ = audio.play_local_file(PathBuf::from(&track.file_path), false);
            } else if !config.prefer_synth_stations {
                let curated = tracks_for_station(&packs, BUILTIN_STATIONS[0].id);
                if let Some(tr) = curated.first() {
                    if audio.play_local_file(tr.file_path.clone(), false).is_ok() {
                        active_curated_track = Some(tr.clone());
                    } else {
                        audio.select_station(BUILTIN_STATIONS[0].id, false);
                    }
                } else {
                    audio.select_station(BUILTIN_STATIONS[0].id, false);
                }
            } else {
                audio.select_station(BUILTIN_STATIONS[0].id, false);
            }
        } else if !config.prefer_synth_stations {
            let curated = tracks_for_station(&packs, &config.audio_source.id);
            if let Some(tr) = curated.first() {
                if audio.play_local_file(tr.file_path.clone(), false).is_ok() {
                    active_curated_track = Some(tr.clone());
                } else {
                    audio.select_station(&config.audio_source.id, false);
                }
            } else {
                audio.select_station(&config.audio_source.id, false);
            }
        } else {
            audio.select_station(&config.audio_source.id, false);
        }

        let focus_remaining_sec = config.focus_minutes.max(1) * 60;
        let welcome_open = overrides.show_welcome
            || (!config.onboarding_completed && overrides.screenshot_path.is_none());
        let welcome_selected_idx = WELCOME_VIBES
            .iter()
            .position(|v| v.room_id == config.visual.id)
            .unwrap_or(0);

        Self {
            storage,
            config,
            library,
            packs,
            visual_packs,
            room_thumbs: HashMap::new(),
            has_ffmpeg,
            active_curated_track,
            station_track_idx: HashMap::new(),
            pack_downloader: PackDownloader::new(),
            scenes,
            history,
            plugin_mgr,
            plugin_snap,
            audio,
            media: BackgroundMedia::new(),
            renderer: SceneRenderer::new(),
            active_panel: None,
            active_plugin_panel: None,
            hud_hidden: false,
            fullscreen: false,
            menu_open: false,
            more_tray_open: false,
            device_picker_open: false,
            welcome_open,
            welcome_selected_idx,
            audio_devices,
            music_tab: 0,
            visuals_tab: 0,
            plugin_mgr_tab: 0,
            music_mood_filter: None,
            custom_sleep_minutes: 30,
            music_search: String::new(),
            new_eq_name: String::new(),
            new_scene_name: String::new(),
            new_scene_mood: "CUSTOM".to_string(),
            new_task_text: String::new(),
            share_import_text: String::new(),
            focus_running: false,
            focus_is_break: false,
            focus_remaining_sec,
            sleep_running: false,
            sleep_remaining_sec: 0,
            sleep_total_sec: 0,
            hud_alpha: 1.0,
            vinyl_angle: 0.0,
            smoothed_bands: [0.0; 8],
            last_pointer_activity: Instant::now(),
            last_sec_tick: Instant::now(),
            last_frame: Instant::now(),
            toast_msg: None,
            pending_visual_init: true,
            screenshot_target: overrides.screenshot_path.clone(),
            screenshot_requested: false,
            frame_count: 0,
            startup_overrides: Some(overrides),
        }
    }

    pub fn toast(&mut self, msg: impl Into<String>) {
        self.toast_msg = Some((msg.into(), Instant::now()));
    }

    pub fn save_config(&self) {
        let _ = self.storage.save_config(&self.config);
    }

    pub fn close_panel(&mut self) {
        self.active_panel = None;
        self.active_plugin_panel = None;
        self.menu_open = false;
        self.more_tray_open = false;
        self.device_picker_open = false;
    }

    pub fn toggle_hud(&mut self) {
        self.hud_hidden = !self.hud_hidden;
        if self.hud_hidden {
            self.close_panel();
        }
    }

    pub fn toggle_plugin_manager(&mut self) {
        self.menu_open = false;
        self.more_tray_open = false;
        if self.active_panel == Some(ActivePanel::PluginManager) {
            self.close_panel();
        } else {
            self.hud_hidden = false;
            self.active_panel = Some(ActivePanel::PluginManager);
            self.active_plugin_panel = None;
        }
    }

    pub fn open_external_plugin(&mut self, plugin_id: &str, module_id: &str) {
        self.hud_hidden = false;
        self.menu_open = false;
        self.more_tray_open = false;
        self.active_plugin_panel = self
            .plugin_mgr
            .render_plugin_panel(plugin_id)
            .ok()
            .flatten();
        self.active_panel = Some(ActivePanel::ExternalPlugin {
            plugin_id: plugin_id.to_string(),
            module_id: module_id.to_string(),
        });
    }

    pub fn switch_to_builtin(&mut self, id: &str) {
        self.hud_hidden = false;
        self.menu_open = false;
        self.more_tray_open = false;
        self.active_plugin_panel = None;
        self.active_panel = Some(ActivePanel::Builtin(id.to_string()));
    }

    pub fn toggle_dock_by_id(&mut self, id: &str) {
        if let Some(m) = self
            .plugin_snap
            .dock_modules
            .iter()
            .find(|m| m.id == id)
            .cloned()
        {
            self.toggle_dock_module(&m);
        } else if self.active_panel == Some(ActivePanel::Builtin(id.to_string())) {
            self.close_panel();
        } else {
            self.switch_to_builtin(id);
        }
    }

    fn toggle_dock_module(&mut self, module: &DockModuleSpec) {
        let same = match &self.active_panel {
            Some(ActivePanel::Builtin(id)) => id == &module.id,
            Some(ActivePanel::ExternalPlugin { module_id, .. }) => module_id == &module.id,
            _ => false,
        };
        if same {
            self.close_panel();
            return;
        }
        self.hud_hidden = false;
        self.menu_open = false;
        self.more_tray_open = false;
        if module.panel_kind == "builtin" {
            self.active_plugin_panel = None;
            self.active_panel = Some(ActivePanel::Builtin(module.id.clone()));
        } else {
            self.open_external_plugin(&module.plugin_id, &module.id);
        }
    }

    pub fn toggle_eq_enabled(&mut self, enabled: bool) {
        self.config.eq_enabled = enabled;
        self.audio.set_eq_enabled(enabled);
        self.save_config();
    }

    pub fn apply_eq_preset(&mut self, preset: EqPreset) {
        self.config.eq_enabled = true;
        self.config.eq_preset_id = preset.id;
        self.config.eq_bands = preset.bands;
        self.config.tape_cutoff_hz = preset.tape_cutoff_hz;
        self.audio.set_eq_enabled(true);
        self.audio.set_eq(self.config.eq_bands);
        self.audio.set_tape_cutoff(self.config.tape_cutoff_hz);
        self.save_config();
        self.toast(format!("EQ preset: {}", preset.name));
    }

    pub fn reset_eq(&mut self) {
        self.config.eq_preset_id = "flat".to_string();
        self.config.eq_bands = [0.0; 5];
        self.config.tape_cutoff_hz = 18500.0;
        self.audio.set_eq([0.0; 5]);
        self.audio.set_tape_cutoff(18500.0);
        self.save_config();
    }

    pub fn save_custom_eq_preset(&mut self, name: String) {
        let preset = EqPreset {
            id: format!("custom-{}", now_unix()),
            name: name.clone(),
            bands: self.config.eq_bands,
            tape_cutoff_hz: self.config.tape_cutoff_hz,
            source: "user".to_string(),
        };
        self.config.eq_preset_id = preset.id.clone();
        self.config.custom_eq_presets.push(preset);
        self.save_config();
        self.toast(format!("Saved EQ preset \"{name}\""));
    }

    pub fn run_wasm_eq_transform(&mut self, plugin_id: &str, intensity: f32) {
        match self
            .plugin_mgr
            .apply_eq_transform(plugin_id, self.config.eq_bands, intensity)
        {
            Ok(res) => {
                self.config.eq_bands = res.output_bands;
                self.config.tape_cutoff_hz = res.suggested_tape_cutoff_hz;
                self.config.eq_preset_id = format!("dsp:{plugin_id}");
                self.audio.set_eq(self.config.eq_bands);
                self.audio.set_tape_cutoff(self.config.tape_cutoff_hz);
                self.save_config();
                self.toast(format!("{}: {}", res.plugin_name, res.note));
            }
            Err(e) => self.toast(e.to_string()),
        }
    }

    pub fn invoke_plugin_action(&mut self, plugin_id: &str, action_id: &str, value: f32) {
        match self.plugin_mgr.invoke_plugin_action(
            plugin_id,
            action_id,
            value,
            self.config.eq_bands,
        ) {
            Ok(res) => {
                if let Some(panel) = res.panel {
                    self.active_plugin_panel = Some(panel);
                }
                for cmd in res.commands {
                    match cmd {
                        PluginHostCommand::SetEq {
                            bands,
                            tape_cutoff_hz,
                            label,
                        } => {
                            self.config.eq_bands = bands;
                            self.config.tape_cutoff_hz = tape_cutoff_hz;
                            self.config.eq_preset_id = if label == "Flat EQ" {
                                "flat".to_string()
                            } else {
                                format!("dsp:{plugin_id}")
                            };
                            self.audio.set_eq(bands);
                            self.audio.set_tape_cutoff(tape_cutoff_hz);
                            self.save_config();
                        }
                        PluginHostCommand::SetAmbience { channel, level } => {
                            self.set_ambience_level(&channel, level);
                        }
                        PluginHostCommand::SetVisual { visual_id } => {
                            if let Some(sc) =
                                BUILTIN_CANVAS_SCENES.iter().find(|s| s.id == visual_id)
                            {
                                self.select_canvas_scene(sc.id, sc.name);
                            }
                        }
                        PluginHostCommand::Toast { message } => self.toast(message),
                    }
                }
            }
            Err(e) => self.toast(e.to_string()),
        }
    }

    pub fn curated_tracks_for_station(&self, station_id: &str) -> Vec<CuratedTrack> {
        tracks_for_station(&self.packs, station_id)
    }

    pub fn reload_packs(&mut self) {
        self.packs = discover_packs(&self.storage.packs_dir);
    }

    fn activate_station(&mut self, station_id: &str, auto_play: bool) -> &'static LofiStation {
        let st = BUILTIN_STATIONS
            .iter()
            .find(|s| s.id == station_id)
            .unwrap_or(&BUILTIN_STATIONS[0]);
        if !self.config.prefer_synth_stations {
            let curated = tracks_for_station(&self.packs, st.id);
            if !curated.is_empty() {
                let idx = self.station_track_idx.get(st.id).copied().unwrap_or(0) % curated.len();
                let track = &curated[idx];
                if self
                    .audio
                    .play_local_file(track.file_path.clone(), auto_play)
                    .is_ok()
                {
                    self.active_curated_track = Some(track.clone());
                    return st;
                }
            }
        }
        self.active_curated_track = None;
        self.audio.select_station(st.id, auto_play);
        st
    }

    pub fn set_prefer_synth_stations(&mut self, prefer: bool) {
        self.config.prefer_synth_stations = prefer;
        self.save_config();
        if self.config.audio_source.kind == "station" {
            let playing = self.audio.is_playing();
            let id = self.config.audio_source.id.clone();
            self.activate_station(&id, playing);
        }
        self.toast(if prefer {
            "Offline Synth Mode enabled"
        } else {
            "Curated CC0 Stations enabled"
        });
    }

    pub fn play_curated_track(&mut self, track: &CuratedTrack, record_history: bool) {
        let st = BUILTIN_STATIONS
            .iter()
            .find(|s| s.id == track.station_id)
            .unwrap_or(&BUILTIN_STATIONS[0]);
        let curated = tracks_for_station(&self.packs, st.id);
        if let Some(pos) = curated.iter().position(|t| t.id == track.id) {
            self.station_track_idx.insert(st.id.to_string(), pos);
        }
        match self.audio.play_local_file(track.file_path.clone(), true) {
            Ok(()) => {
                self.active_curated_track = Some(track.clone());
                self.config.prefer_synth_stations = false;
                self.config.audio_source = AudioSourceRef {
                    kind: "station".to_string(),
                    id: st.id.to_string(),
                    label: st.display_name.to_string(),
                };
                self.save_config();
                if record_history {
                    self.append_history(&track.title, st.mood, "station", st.id);
                }
            }
            Err(e) => self.toast(e),
        }
    }

    pub fn start_pack_download(&mut self, pack_id: &str) {
        match self
            .pack_downloader
            .start_download(pack_id, self.storage.packs_dir.clone())
        {
            Ok(()) => self.toast("Downloading CC0 music pack..."),
            Err(e) => self.toast(e),
        }
    }

    pub fn cancel_pack_download(&mut self) {
        self.pack_downloader.cancel();
        self.toast("Cancelling pack download...");
    }

    pub fn delete_user_pack(&mut self, pack_id: &str) {
        match remove_user_pack(&self.storage.packs_dir, pack_id) {
            Ok(()) => {
                if self
                    .active_curated_track
                    .as_ref()
                    .map(|t| t.pack_id == pack_id)
                    .unwrap_or(false)
                {
                    let id = self.config.audio_source.id.clone();
                    let playing = self.audio.is_playing();
                    self.reload_packs();
                    self.activate_station(&id, playing);
                } else {
                    self.reload_packs();
                }
                self.toast("Removed expansion pack");
            }
            Err(e) => self.toast(e),
        }
    }

    pub fn select_station(&mut self, station_id: &str, record_history: bool) {
        let st = self.activate_station(station_id, true);
        self.config.audio_source = AudioSourceRef {
            kind: "station".to_string(),
            id: st.id.to_string(),
            label: st.display_name.to_string(),
        };
        self.save_config();
        if record_history {
            self.append_history(st.display_name, st.mood, "station", st.id);
        }
    }

    pub fn play_local_track(&mut self, item: &MediaItem, record_history: bool) {
        match self
            .audio
            .play_local_file(PathBuf::from(&item.file_path), true)
        {
            Ok(()) => {
                self.active_curated_track = None;
                self.config.audio_source = AudioSourceRef {
                    kind: "local".to_string(),
                    id: item.id.clone(),
                    label: item.title.clone(),
                };
                self.save_config();
                if record_history {
                    self.append_history(&item.title, &item.subtitle, "track", &item.id);
                }
            }
            Err(e) => self.toast(e),
        }
    }

    fn step_station_track(&mut self, station_id: &str, delta: isize, auto_play: bool) -> bool {
        if self.config.prefer_synth_stations {
            return false;
        }
        let curated = tracks_for_station(&self.packs, station_id);
        if curated.len() <= 1 {
            return false;
        }
        let cur = self.station_track_idx.get(station_id).copied().unwrap_or(0) % curated.len();
        let next_idx = if self.config.shuffle {
            next_shuffled_index(cur, curated.len())
        } else {
            (cur as isize + delta).rem_euclid(curated.len() as isize) as usize
        };
        self.station_track_idx
            .insert(station_id.to_string(), next_idx);
        let track = &curated[next_idx];
        if self
            .audio
            .play_local_file(track.file_path.clone(), auto_play)
            .is_ok()
        {
            self.active_curated_track = Some(track.clone());
            true
        } else {
            false
        }
    }

    pub fn step_track(&mut self, delta: isize) {
        if self.config.audio_source.kind == "local" && !self.library.music.is_empty() {
            let len = self.library.music.len();
            let cur = self
                .library
                .music
                .iter()
                .position(|m| m.id == self.config.audio_source.id)
                .unwrap_or(0);
            let next_idx = if self.config.shuffle && len > 1 {
                next_shuffled_index(cur, len)
            } else {
                (cur as isize + delta).rem_euclid(len as isize) as usize
            };
            let item = self.library.music[next_idx].clone();
            self.play_local_track(&item, true);
            return;
        }
        if self.step_station_track(&self.config.audio_source.id.clone(), delta, true) {
            return;
        }
        let len = BUILTIN_STATIONS.len();
        let cur = BUILTIN_STATIONS
            .iter()
            .position(|s| s.id == self.config.audio_source.id)
            .unwrap_or(0);
        let next = if self.config.shuffle {
            next_shuffled_index(cur, len)
        } else {
            (cur as isize + delta).rem_euclid(len as isize) as usize
        };
        self.select_station(BUILTIN_STATIONS[next].id, true);
    }

    pub fn cycle_repeat(&mut self) {
        self.config.repeat_mode = match self.config.repeat_mode.as_str() {
            "all" => "one",
            "one" => "off",
            _ => "all",
        }
        .to_string();
        self.save_config();
    }

    pub fn select_canvas_scene(&mut self, id: &str, name: &str) {
        self.config.visual = VisualSource {
            kind: "canvas".to_string(),
            id: id.to_string(),
            label: name.to_string(),
        };
        self.pending_visual_init = true;
        self.save_config();
        self.toast(format!("Background: {name}"));
    }

    pub fn ensure_room_thumbnails(&mut self, ctx: &egui::Context) {
        if self.config.prefer_vector_rooms {
            return;
        }
        for sc in BUILTIN_CANVAS_SCENES {
            if self.room_thumbs.contains_key(sc.id) {
                continue;
            }
            if let Some(path) = resolve_illustrated_room(sc.id) {
                if let Ok(img) = image::open(&path) {
                    let thumb = img.thumbnail(160, 90).to_rgba8();
                    let size = [thumb.width() as usize, thumb.height() as usize];
                    let color_img = egui::ColorImage::from_rgba_unmultiplied(size, thumb.as_raw());
                    let tex = ctx.load_texture(
                        format!("kissa-room-thumb-{}", sc.id),
                        color_img,
                        egui::TextureOptions::LINEAR,
                    );
                    self.room_thumbs.insert(sc.id.to_string(), tex);
                }
            }
        }
    }

    pub fn set_prefer_vector_rooms(&mut self, prefer: bool) {
        self.config.prefer_vector_rooms = prefer;
        self.save_config();
        if self.config.visual.kind == "canvas" {
            self.pending_visual_init = true;
        }
        self.toast(if prefer {
            "Vector Canvas Mode enabled"
        } else {
            "Illustrated .webp Rooms enabled"
        });
    }

    pub fn reload_visual_packs(&mut self) {
        self.visual_packs = discover_visual_packs(&self.storage.visual_packs_dir);
    }

    pub fn start_visual_pack_download(&mut self, pack_id: &str) {
        match self
            .pack_downloader
            .start_visual_download(pack_id, self.storage.visual_packs_dir.clone())
        {
            Ok(()) => self.toast("Downloading video scene pack..."),
            Err(e) => self.toast(e),
        }
    }

    pub fn delete_visual_pack(&mut self, pack_id: &str) {
        let playing_removed = self
            .visual_packs
            .iter()
            .find(|p| p.id == pack_id)
            .map(|p| {
                p.items
                    .iter()
                    .any(|it| it.file_path.to_string_lossy() == self.config.visual.id)
            })
            .unwrap_or(false);
        match remove_visual_pack(&self.storage.visual_packs_dir, pack_id) {
            Ok(()) => {
                self.reload_visual_packs();
                if playing_removed {
                    self.select_canvas_scene(
                        BUILTIN_CANVAS_SCENES[0].id,
                        BUILTIN_CANVAS_SCENES[0].name,
                    );
                }
                self.toast("Removed video scene pack");
            }
            Err(e) => self.toast(e),
        }
    }

    pub fn select_curated_visual(&mut self, item: &CuratedVisual) {
        self.config.visual = VisualSource {
            kind: "video".to_string(),
            id: item.file_path.to_string_lossy().to_string(),
            label: item.title.clone(),
        };
        self.pending_visual_init = true;
        self.save_config();
        self.toast(format!("Background: {}", item.title));
    }

    pub fn select_local_visual(&mut self, item: &MediaItem) {
        self.config.visual = VisualSource {
            kind: if item.kind == MediaKind::Video {
                "video".to_string()
            } else {
                "image".to_string()
            },
            id: item.file_path.clone(),
            label: item.title.clone(),
        };
        self.pending_visual_init = true;
        self.save_config();
        self.toast(format!("Background: {}", item.title));
    }

    pub fn cycle_visual(&mut self, delta: isize) {
        enum Entry<'a> {
            Canvas(&'static str, &'static str),
            VisualPack(&'a CuratedVisual),
            Local(&'a MediaItem),
        }
        let mut items: Vec<Entry<'_>> = BUILTIN_CANVAS_SCENES
            .iter()
            .map(|s| Entry::Canvas(s.id, s.name))
            .collect();
        for pack in &self.visual_packs {
            for v in &pack.items {
                items.push(Entry::VisualPack(v));
            }
        }
        for v in &self.library.visuals {
            items.push(Entry::Local(v));
        }
        if items.is_empty() {
            return;
        }
        let cur = items
            .iter()
            .position(|entry| match entry {
                Entry::Canvas(id, _) => {
                    self.config.visual.kind == "canvas" && self.config.visual.id == *id
                }
                Entry::VisualPack(v) => self.config.visual.id == v.file_path.to_string_lossy(),
                Entry::Local(m) => self.config.visual.id == m.file_path,
            })
            .unwrap_or(0);
        let next = (cur as isize + delta).rem_euclid(items.len() as isize) as usize;
        match &items[next] {
            Entry::Canvas(id, name) => self.select_canvas_scene(id, name),
            Entry::VisualPack(v) => {
                let cloned = (*v).clone();
                self.select_curated_visual(&cloned);
            }
            Entry::Local(item) => {
                let cloned = (*item).clone();
                self.select_local_visual(&cloned);
            }
        }
    }

    pub fn toggle_low_power(&mut self) {
        self.config.visual_fx.low_power_mode = !self.config.visual_fx.low_power_mode;
        self.save_config();
        if self.config.visual_fx.low_power_mode {
            self.toast("Low-Power Mode: On (15 FPS)");
        } else {
            self.toast("Low-Power Mode: Off");
        }
    }

    fn sync_visual_media(&mut self, ctx: &egui::Context) {
        if !self.pending_visual_init {
            return;
        }
        self.pending_visual_init = false;
        let path = PathBuf::from(&self.config.visual.id);
        match self.config.visual.kind.as_str() {
            "video" => {
                if let Err(e) = self.media.load_video(&path, self.config.visual_fx.fps_cap) {
                    self.toast(e);
                }
            }
            "image" => {
                if let Err(e) = self.media.load_image(ctx, &path) {
                    self.toast(e);
                }
            }
            "canvas" => {
                if !self.config.prefer_vector_rooms {
                    if let Some(room_path) = resolve_illustrated_room(&self.config.visual.id) {
                        if self.media.load_image(ctx, &room_path).is_ok() {
                            return;
                        }
                    }
                }
                self.media.clear();
            }
            _ => self.media.clear(),
        }
    }

    pub fn set_ambience_level(&mut self, id: &str, level: f32) {
        let clamped = level.clamp(0.0, 1.0);
        if clamped <= 0.005 {
            self.config.ambience.remove(id);
        } else {
            self.config.ambience.insert(id.to_string(), clamped);
        }
        self.audio.set_ambience(&self.config.ambience);
        self.save_config();
    }

    pub fn clear_ambience(&mut self) {
        self.config.ambience.clear();
        self.config.custom_ambience.clear();
        self.audio.set_ambience(&self.config.ambience);
        self.audio.clear_custom_ambience();
        self.save_config();
    }

    pub fn set_keep_ambience_when_paused(&mut self, keep: bool) {
        self.config.keep_ambience_when_paused = keep;
        self.audio.set_keep_ambience_when_paused(keep);
        self.save_config();
    }

    pub fn set_crossfade_secs(&mut self, secs: f32) {
        self.config.crossfade_secs = secs.clamp(0.0, 3.0);
        self.audio.set_crossfade_secs(self.config.crossfade_secs);
        self.save_config();
    }

    pub fn set_custom_ambience_level(&mut self, item: &MediaItem, level: f32) {
        let clamped = level.clamp(0.0, 1.0);
        match self
            .audio
            .set_custom_ambience(&item.id, PathBuf::from(&item.file_path), clamped)
        {
            Ok(()) => {
                if clamped <= 0.005 {
                    self.config.custom_ambience.remove(&item.id);
                } else {
                    self.config.custom_ambience.insert(item.id.clone(), clamped);
                }
                self.save_config();
            }
            Err(e) => self.toast(e),
        }
    }

    pub fn refresh_audio_devices(&mut self) {
        self.audio_devices = AudioEngine::list_output_devices();
    }

    pub fn select_audio_device(&mut self, device: Option<String>) {
        match self.audio.set_output_device(device.as_deref()) {
            Ok(label) => {
                self.config.audio_output_device = device;
                self.save_config();
                self.toast(format!("Audio output: {label}"));
            }
            Err(e) => self.toast(e),
        }
    }

    pub fn apply_ambient_mix_preset(&mut self, name: &str, channels: &[(&str, f32)]) {
        self.config.ambience.clear();
        for &(id, level) in channels {
            self.config.ambience.insert(id.to_string(), level);
        }
        self.audio.set_ambience(&self.config.ambience);
        self.save_config();
        self.toast(format!("Ambience: {name}"));
    }

    pub fn apply_scene(&mut self, scene: ScenePreset) {
        self.config.active_scene_id = scene.id.clone();
        self.config.visual = scene.visual.clone();
        self.config.visual_fx = scene.visual_fx.clone();
        self.config.eq_preset_id = scene.eq_preset_id.clone();
        self.config.eq_bands = scene.eq_bands;
        self.config.tape_cutoff_hz = scene.tape_cutoff_hz;
        self.config.ambience = scene.ambience.clone();
        self.config.audio_source = scene.audio_source.clone();

        self.pending_visual_init = true;
        self.audio.set_eq(self.config.eq_bands);
        self.audio.set_tape_cutoff(self.config.tape_cutoff_hz);
        self.audio.set_ambience(&self.config.ambience);
        if scene.audio_source.kind == "station" {
            let playing = self.audio.is_playing();
            self.activate_station(&scene.audio_source.id, playing);
        }
        self.save_config();
        self.append_history(&scene.name, &scene.mood, "scene", &scene.id);
        self.toast(format!("Scene: {}", scene.name));
    }

    pub fn open_welcome_picker(&mut self) {
        self.close_panel();
        self.hud_hidden = false;
        self.welcome_selected_idx = WELCOME_VIBES
            .iter()
            .position(|v| v.room_id == self.config.visual.id)
            .unwrap_or(0);
        self.welcome_open = true;
    }

    fn apply_welcome_vibe_settings(&mut self, idx: usize) {
        let safe_idx = idx.min(WELCOME_VIBES.len().saturating_sub(1));
        let vibe = &WELCOME_VIBES[safe_idx];
        self.config.active_scene_id = vibe.scene_id.to_string();

        let room_name = BUILTIN_CANVAS_SCENES
            .iter()
            .find(|s| s.id == vibe.room_id)
            .map(|s| s.name)
            .unwrap_or(vibe.title);
        self.config.visual = VisualSource {
            kind: "canvas".to_string(),
            id: vibe.room_id.to_string(),
            label: room_name.to_string(),
        };
        self.pending_visual_init = true;

        self.config.visual_fx.rain_overlay = vibe.rain_overlay;
        self.config.visual_fx.snow_overlay = vibe.snow_overlay;
        self.config.visual_fx.warm_tint = vibe.warm_tint;

        if let Some(eq) = builtin_eq_presets()
            .into_iter()
            .find(|p| p.id == vibe.eq_preset_id)
        {
            self.config.eq_preset_id = eq.id;
            self.config.eq_bands = eq.bands;
            self.config.tape_cutoff_hz = eq.tape_cutoff_hz;
            self.audio.set_eq(self.config.eq_bands);
            self.audio.set_tape_cutoff(self.config.tape_cutoff_hz);
        }

        self.config.ambience.clear();
        for &(ch, level) in vibe.ambience {
            self.config.ambience.insert(ch.to_string(), level);
        }
        self.audio.set_ambience(&self.config.ambience);
    }

    pub fn preview_welcome_vibe(&mut self, idx: usize) {
        let safe_idx = idx.min(WELCOME_VIBES.len().saturating_sub(1));
        self.welcome_selected_idx = safe_idx;
        self.apply_welcome_vibe_settings(safe_idx);
    }

    pub fn apply_welcome_vibe_and_start(&mut self, idx: usize) {
        let safe_idx = idx.min(WELCOME_VIBES.len().saturating_sub(1));
        self.welcome_selected_idx = safe_idx;
        self.apply_welcome_vibe_settings(safe_idx);

        let vibe = &WELCOME_VIBES[safe_idx];
        let st = self.activate_station(vibe.station_id, true);
        self.config.audio_source = AudioSourceRef {
            kind: "station".to_string(),
            id: st.id.to_string(),
            label: st.display_name.to_string(),
        };
        self.config.onboarding_completed = true;
        self.welcome_open = false;
        self.save_config();
        self.append_history(vibe.title, vibe.mood, "scene", vibe.scene_id);
        self.toast(format!("Welcome to Kissa · {}", vibe.title));
    }

    pub fn dismiss_welcome_picker(&mut self) {
        self.config.onboarding_completed = true;
        self.welcome_open = false;
        self.save_config();
    }

    pub fn save_current_scene(&mut self, name: String, mood: String) {
        let sc = ScenePreset {
            id: format!("user-scene-{}", now_unix()),
            name: name.clone(),
            mood,
            description: format!(
                "Custom mix: {} + {}",
                self.config.visual.label,
                self.current_eq_name()
            ),
            builtin: false,
            visual: self.config.visual.clone(),
            visual_fx: self.config.visual_fx.clone(),
            eq_preset_id: self.config.eq_preset_id.clone(),
            eq_bands: self.config.eq_bands,
            tape_cutoff_hz: self.config.tape_cutoff_hz,
            ambience: self.config.ambience.clone(),
            audio_source: self.config.audio_source.clone(),
            accent_rgb: [125, 211, 252],
        };
        self.config.active_scene_id = sc.id.clone();
        self.scenes.push(sc);
        let _ = self.storage.save_user_scenes(&self.scenes);
        self.save_config();
        self.toast(format!("Saved scene \"{name}\""));
    }

    pub fn delete_scene(&mut self, id: &str) {
        self.scenes.retain(|s| s.builtin || s.id != id);
        let _ = self.storage.save_user_scenes(&self.scenes);
        self.toast("Deleted scene");
    }

    pub fn toggle_plugin(&mut self, plugin_id: &str, enabled: bool) {
        if let Err(e) = self.plugin_mgr.set_enabled(plugin_id, enabled) {
            self.toast(e.to_string());
            return;
        }
        self.config.disabled_plugins = self.plugin_mgr.disabled_ids();
        self.plugin_snap = self.plugin_mgr.snapshot();
        self.save_config();
        if !enabled {
            if let Some(ActivePanel::ExternalPlugin {
                plugin_id: active_id,
                ..
            }) = &self.active_panel
            {
                if active_id == plugin_id {
                    self.close_panel();
                }
            }
        }
    }

    pub fn reload_plugins(&mut self) {
        let mut dirs = vec![self.storage.plugins_dir.clone()];
        dirs.extend(self.config.custom_plugin_dirs.iter().map(PathBuf::from));
        self.plugin_mgr.reload(&dirs);
        self.plugin_snap = self.plugin_mgr.snapshot();
        self.toast(format!(
            "Loaded {} plugins ({} on dock)",
            self.plugin_snap.plugins.len(),
            self.plugin_snap.dock_modules.len()
        ));
    }

    pub fn pick_and_install_wasm_plugin(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Install WebAssembly Dock Plugin")
            .add_filter("WebAssembly Plugin", &["wasm", "wat"])
            .pick_file()
        {
            self.install_plugin_file(&path);
        }
    }

    fn install_plugin_file(&mut self, src: &Path) {
        if let Some(name) = src.file_name() {
            let dest = self.storage.plugins_dir.join(name);
            if let Err(e) = fs::copy(src, &dest) {
                self.toast(format!("Install failed: {e}"));
                return;
            }
            self.reload_plugins();
            self.toast("Installed Wasm plugin onto dock");
        }
    }

    pub fn pick_and_add_directory(&mut self, category: &str) {
        if let Some(dir) = rfd::FileDialog::new()
            .set_title(format!("Select local {category} folder"))
            .pick_folder()
        {
            let s = strip_windows_verbatim_prefix(&dir.to_string_lossy());
            let target = match category {
                "music" => &mut self.config.custom_music_dirs,
                "visuals" => &mut self.config.custom_visual_dirs,
                "sounds" => &mut self.config.custom_sound_dirs,
                "plugins" => &mut self.config.custom_plugin_dirs,
                _ => return,
            };
            if !target.iter().any(|x| x.eq_ignore_ascii_case(&s)) {
                target.push(s);
            }
            self.save_config();
            if category == "plugins" {
                self.reload_plugins();
            } else {
                self.rescan_library();
            }
        }
    }

    pub fn pick_local_files(&mut self, category: &str) {
        let mut dlg = rfd::FileDialog::new().set_title(format!("Select {category} files"));
        dlg = if category == "visuals" {
            dlg.add_filter(
                "Photos & Videos",
                &[
                    "mp4", "webm", "mov", "mkv", "jpg", "jpeg", "png", "webp", "gif",
                ],
            )
        } else {
            dlg.add_filter("Audio", &["mp3", "flac", "wav", "ogg", "m4a", "aac"])
        };
        if let Some(files) = dlg.pick_files() {
            if category == "sounds" {
                let mut added_ids = Vec::new();
                for path in files {
                    let Some((kind, ext)) = classify_media_path(&path) else {
                        self.toast("Unsupported sound file type");
                        continue;
                    };
                    if kind != MediaKind::Audio {
                        continue;
                    }
                    let abs = fs::canonicalize(&path).unwrap_or_else(|_| path.to_path_buf());
                    let abs_str = strip_windows_verbatim_prefix(&abs.to_string_lossy());
                    if !self
                        .config
                        .extra_sound_files
                        .iter()
                        .any(|f| f.eq_ignore_ascii_case(&abs_str))
                    {
                        self.config.extra_sound_files.push(abs_str.clone());
                    }
                    if let Some(item) = crate::storage::build_media_item(
                        Path::new(&abs_str),
                        MediaKind::Ambient,
                        &ext,
                    ) {
                        added_ids.push(item);
                    }
                }
                self.save_config();
                self.library = self.storage.scan_library(&self.config);
                for item in added_ids {
                    self.set_custom_ambience_level(&item, 0.45);
                }
            } else {
                for p in files {
                    self.register_dropped_or_picked_path(&p);
                }
            }
        }
    }

    fn register_dropped_or_picked_path(&mut self, path: &Path) {
        if let Some(ext) = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
        {
            if ext == "wasm" || ext == "wat" {
                self.install_plugin_file(path);
                return;
            }
        }
        let Some((kind, ext)) = classify_media_path(path) else {
            self.toast("Unsupported file type");
            return;
        };
        let abs = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let abs_str = strip_windows_verbatim_prefix(&abs.to_string_lossy());
        if !self
            .config
            .extra_files
            .iter()
            .any(|f| f.eq_ignore_ascii_case(&abs_str))
        {
            self.config.extra_files.push(abs_str.clone());
            self.save_config();
        }
        self.library = self.storage.scan_library(&self.config);
        if let Some(item) =
            crate::storage::build_media_item(Path::new(&abs_str), kind.clone(), &ext)
        {
            match kind {
                MediaKind::Video | MediaKind::Image => self.select_local_visual(&item),
                MediaKind::Audio | MediaKind::Ambient => self.play_local_track(&item, true),
            }
        }
    }

    pub fn rescan_library(&mut self) {
        self.library = self.storage.scan_library(&self.config);
        self.toast(format!(
            "Indexed {} tracks, {} visuals & {} sounds",
            self.library.music.len(),
            self.library.visuals.len(),
            self.library.ambient_sounds.len()
        ));
    }

    pub fn append_history(&mut self, title: &str, subtitle: &str, kind: &str, ref_id: &str) {
        let entry = HistoryEntry {
            id: format!("hist-{}-{}", now_unix(), self.history.len()),
            title: title.to_string(),
            subtitle: subtitle.to_string(),
            kind: kind.to_string(),
            ref_id: ref_id.to_string(),
            timestamp_unix: now_unix(),
        };
        if self
            .history
            .first()
            .map(|e| (e.ref_id.as_str(), e.kind.as_str()))
            == Some((ref_id, kind))
        {
            self.history[0] = entry;
        } else {
            self.history.insert(0, entry);
            self.history.truncate(80);
        }
        let _ = self.storage.save_history(&self.history);
        if kind == "scene" {
            self.plugin_mgr
                .dispatch_event(&PluginEvent::SceneChanged { scene_index: 1 });
        } else {
            self.plugin_mgr.dispatch_event(&PluginEvent::TrackChanged {
                bpm_hint: 76,
                mood_code: 1,
            });
        }
    }

    pub fn replay_history(&mut self, entry: &HistoryEntry) {
        match entry.kind.as_str() {
            "station" => self.select_station(&entry.ref_id, false),
            "track" => {
                if let Some(item) = self
                    .library
                    .music
                    .iter()
                    .find(|m| m.id == entry.ref_id)
                    .cloned()
                {
                    self.play_local_track(&item, false);
                }
            }
            "scene" => {
                if let Some(sc) = self.scenes.iter().find(|s| s.id == entry.ref_id).cloned() {
                    self.apply_scene(sc);
                }
            }
            _ => {}
        }
    }

    pub fn clear_history(&mut self) {
        self.history.clear();
        let _ = self.storage.save_history(&self.history);
        self.toast("History cleared");
    }

    pub fn import_share_code(&mut self, raw: &str) {
        let json_str = if let Some(b64) = raw.strip_prefix("lofi-scene-v1:") {
            match B64.decode(b64.trim()) {
                Ok(bytes) => String::from_utf8(bytes).unwrap_or_default(),
                Err(_) => {
                    self.toast("Invalid scene code");
                    return;
                }
            }
        } else {
            raw.to_string()
        };

        let Ok(val) = serde_json::from_str::<serde_json::Value>(&json_str) else {
            self.toast("Invalid scene JSON");
            return;
        };
        if let Some(v) = val
            .get("visual")
            .and_then(|x| serde_json::from_value(x.clone()).ok())
        {
            self.config.visual = v;
            self.pending_visual_init = true;
        }
        if let Some(fx) = val
            .get("visualFx")
            .and_then(|x| serde_json::from_value(x.clone()).ok())
        {
            self.config.visual_fx = fx;
        }
        if let Some(b) = val
            .get("eqBands")
            .and_then(|x| serde_json::from_value(x.clone()).ok())
        {
            self.config.eq_bands = b;
            self.audio.set_eq(b);
        }
        if let Some(hz) = val.get("tapeCutoffHz").and_then(|x| x.as_f64()) {
            self.config.tape_cutoff_hz = hz as f32;
            self.audio.set_tape_cutoff(hz as f32);
        }
        if let Some(amb) = val
            .get("ambience")
            .and_then(|x| serde_json::from_value(x.clone()).ok())
        {
            self.config.ambience = amb;
            self.audio.set_ambience(&self.config.ambience);
        }
        self.save_config();
        self.toast("Imported atmosphere preset");
    }

    pub fn add_focus_task(&mut self, text: String) {
        self.config.focus_tasks.insert(
            0,
            FocusTask {
                id: format!("task-{}", now_unix()),
                text,
                done: false,
            },
        );
        self.save_config();
    }

    pub fn toggle_focus_task(&mut self, id: &str) {
        if let Some(t) = self.config.focus_tasks.iter_mut().find(|t| t.id == id) {
            t.done = !t.done;
            self.save_config();
        }
    }

    pub fn delete_focus_task(&mut self, id: &str) {
        self.config.focus_tasks.retain(|t| t.id != id);
        self.save_config();
    }

    pub fn start_sleep(&mut self, minutes: u32) {
        let secs = minutes.max(1) * 60;
        self.sleep_running = true;
        self.sleep_total_sec = secs;
        self.sleep_remaining_sec = secs;
        self.audio.set_sleep_fade(1.0);
        self.toast(format!("Sleep timer set for {} min", minutes.max(1)));
    }

    pub fn cancel_sleep(&mut self) {
        self.sleep_running = false;
        self.sleep_remaining_sec = 0;
        self.sleep_total_sec = 0;
        self.audio.set_sleep_fade(1.0);
        self.toast("Sleep timer cancelled — volume restored");
    }

    pub fn set_focus_chime(&mut self, kind: &str) {
        self.config.focus_chime = kind.to_string();
        self.save_config();
        self.audio.play_chime_kind(kind);
    }

    pub fn skip_focus_phase(&mut self) {
        self.focus_running = false;
        self.focus_is_break = !self.focus_is_break;
        let mins = if self.focus_is_break {
            self.config.break_minutes.max(1)
        } else {
            self.config.focus_minutes.max(1)
        };
        self.focus_remaining_sec = mins * 60;
        self.toast(if self.focus_is_break {
            "Switched to Break phase"
        } else {
            "Switched to Focus phase"
        });
    }

    pub fn toggle_focus_pin(&mut self) {
        self.config.focus_widget_pinned = !self.config.focus_widget_pinned;
        self.save_config();
    }

    pub fn active_accent_rgb(&self) -> [u8; 3] {
        if self.config.audio_source.kind == "station" {
            if let Some(st) = BUILTIN_STATIONS
                .iter()
                .find(|s| s.id == self.config.audio_source.id)
            {
                return st.accent_rgb;
            }
        }
        if let Some(sc) = self
            .scenes
            .iter()
            .find(|s| s.id == self.config.active_scene_id)
        {
            return sc.accent_rgb;
        }
        [244, 169, 80]
    }

    pub fn current_track_display(&self) -> (String, String, String) {
        if self.config.audio_source.kind == "local" {
            let title = self
                .library
                .music
                .iter()
                .find(|m| m.id == self.config.audio_source.id)
                .map(|m| m.title.clone())
                .unwrap_or_else(|| self.config.audio_source.label.clone());
            return (
                "LOCAL LIBRARY".to_string(),
                title,
                format!("{} local tracks", self.library.music.len()),
            );
        }
        let st = BUILTIN_STATIONS
            .iter()
            .find(|s| s.id == self.config.audio_source.id)
            .unwrap_or(&BUILTIN_STATIONS[0]);
        if let Some(track) = &self.active_curated_track {
            return (
                st.mood.to_string(),
                track.title.clone(),
                format!("{} · {} ({})", track.artist, st.display_name, track.license),
            );
        }
        (
            st.mood.to_string(),
            st.display_name.to_string(),
            format!("Offline Synth · {} BPM", st.bpm as i32),
        )
    }

    fn current_eq_name(&self) -> String {
        let mut all = builtin_eq_presets();
        all.extend(self.plugin_snap.eq_presets.clone());
        all.extend(self.config.custom_eq_presets.clone());
        if let Some(p) = all.iter().find(|p| p.id == self.config.eq_preset_id) {
            return p.name.clone();
        }
        if let Some(pid) = self.config.eq_preset_id.strip_prefix("dsp:") {
            if let Some(pl) = self.plugin_snap.plugins.iter().find(|p| p.id == pid) {
                return format!("{} EQ", pl.name);
            }
        }
        "Custom EQ".to_string()
    }

    pub fn status_line(&self) -> String {
        let eq = if self.config.eq_enabled {
            self.current_eq_name()
        } else {
            "EQ Off".to_string()
        };
        let mut active_amb: Vec<String> = AMBIENT_CHANNELS
            .iter()
            .filter(|c| self.config.ambience.get(c.id).copied().unwrap_or(0.0) > 0.01)
            .map(|c| c.name.to_string())
            .collect();
        for item in &self.library.ambient_sounds {
            if self
                .config
                .custom_ambience
                .get(&item.id)
                .copied()
                .unwrap_or(0.0)
                > 0.01
            {
                active_amb.push(item.title.clone());
            }
        }
        let amb = match active_amb.len() {
            0 => "No ambience".to_string(),
            1 => active_amb[0].clone(),
            2 => format!("{}, {}", active_amb[0], active_amb[1]),
            n => format!("{} +{}", active_amb[0], n - 1),
        };
        format!("{eq} · {amb}")
    }

    fn handle_startup_overrides(&mut self) {
        let Some(ov) = self.startup_overrides.take() else {
            return;
        };
        if let Some(vid) = ov.video_path {
            if vid.is_file() {
                let title = vid
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("video")
                    .to_string();
                self.config.visual = VisualSource {
                    kind: "video".to_string(),
                    id: vid.to_string_lossy().to_string(),
                    label: title,
                };
                self.pending_visual_init = true;
            }
        }
        if let Some(aud) = ov.audio_path {
            if aud.is_file() {
                let title = aud
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("track")
                    .to_string();
                if self
                    .audio
                    .play_local_file(aud.clone(), ov.auto_play)
                    .is_ok()
                {
                    self.config.audio_source = AudioSourceRef {
                        kind: "local".to_string(),
                        id: "cli-audio".to_string(),
                        label: title,
                    };
                }
            }
        } else if ov.auto_play {
            self.audio.set_playing(true);
        }
        if let Some(r) = ov.rain_level {
            self.set_ambience_level("rain", r);
        }
        if ov.apply_wasm_tape {
            self.run_wasm_eq_transform("wasm-tape-lab", 0.75);
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if self.welcome_open {
            ctx.input(|i| {
                if i.key_pressed(Key::Escape) {
                    self.dismiss_welcome_picker();
                } else if i.key_pressed(Key::Enter) {
                    self.apply_welcome_vibe_and_start(self.welcome_selected_idx);
                } else if i.key_pressed(Key::ArrowRight) || i.key_pressed(Key::ArrowDown) {
                    self.preview_welcome_vibe(
                        (self.welcome_selected_idx + 1) % WELCOME_VIBES.len(),
                    );
                } else if i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::ArrowUp) {
                    let prev =
                        (self.welcome_selected_idx + WELCOME_VIBES.len() - 1) % WELCOME_VIBES.len();
                    self.preview_welcome_vibe(prev);
                } else if i.key_pressed(Key::Num1) {
                    self.preview_welcome_vibe(0);
                } else if i.key_pressed(Key::Num2) {
                    self.preview_welcome_vibe(1);
                } else if i.key_pressed(Key::Num3) {
                    self.preview_welcome_vibe(2);
                } else if i.key_pressed(Key::Num4) {
                    self.preview_welcome_vibe(3);
                }
            });
            return;
        }
        if ctx.wants_keyboard_input() {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                self.close_panel();
            }
            return;
        }
        ctx.input(|i| {
            if i.key_pressed(Key::Space) {
                self.audio.toggle_play();
            } else if i.key_pressed(Key::Escape) {
                if self.menu_open || self.more_tray_open || self.active_panel.is_some() {
                    self.close_panel();
                } else if self.hud_hidden {
                    self.hud_hidden = false;
                }
            } else if i.key_pressed(Key::M) {
                self.config.muted = !self.config.muted;
                self.audio.set_muted(self.config.muted);
                self.save_config();
            } else if i.key_pressed(Key::G) {
                self.toggle_plugin_manager();
            } else if i.key_pressed(Key::H) {
                self.toggle_hud();
            } else if i.key_pressed(Key::V) {
                self.cycle_visual(1);
            } else if i.key_pressed(Key::L) {
                self.toggle_low_power();
            } else if i.key_pressed(Key::F) {
                self.fullscreen = !self.fullscreen;
                ctx.send_viewport_cmd(ViewportCommand::Fullscreen(self.fullscreen));
            } else if i.key_pressed(Key::ArrowUp) {
                self.config.volume = (self.config.volume + 0.05).min(1.0);
                self.audio.set_volume(self.config.volume);
                self.save_config();
            } else if i.key_pressed(Key::ArrowDown) {
                self.config.volume = (self.config.volume - 0.05).max(0.0);
                self.audio.set_volume(self.config.volume);
                self.save_config();
            } else if i.key_pressed(Key::N) || i.key_pressed(Key::ArrowRight) {
                self.step_track(1);
            } else if i.key_pressed(Key::P) || i.key_pressed(Key::ArrowLeft) {
                self.step_track(-1);
            } else if i.key_pressed(Key::Questionmark)
                || (i.key_pressed(Key::Slash) && i.modifiers.shift)
            {
                self.toggle_dock_by_id("keys");
            } else {
                let digit_keys = [
                    (Key::Num1, "1"),
                    (Key::Num2, "2"),
                    (Key::Num3, "3"),
                    (Key::Num4, "4"),
                    (Key::Num5, "5"),
                    (Key::Num6, "6"),
                    (Key::Num7, "7"),
                    (Key::Num8, "8"),
                    (Key::Num9, "9"),
                    (Key::Num0, "0"),
                ];
                for (key, s) in digit_keys {
                    if i.key_pressed(key) {
                        if let Some(m) = self
                            .plugin_snap
                            .dock_modules
                            .iter()
                            .find(|m| m.shortcut.as_deref() == Some(s))
                            .cloned()
                        {
                            self.toggle_dock_module(&m);
                        }
                    }
                }
            }
        });
    }

    fn tick_timers(&mut self) {
        self.audio.poll_cleanup();

        if self.audio.local_finished() {
            if self.config.audio_source.kind == "station" && self.active_curated_track.is_some() {
                if self.config.repeat_mode == "one" {
                    self.audio.seek_local(0.0);
                } else if self.config.repeat_mode == "off" {
                    self.audio.set_playing(false);
                } else {
                    let st_id = self.config.audio_source.id.clone();
                    if !self.step_station_track(&st_id, 1, true) {
                        if let Some(tr) = &self.active_curated_track {
                            let _ = self.audio.play_local_file(tr.file_path.clone(), true);
                        }
                    }
                }
            } else if self.config.repeat_mode == "one" {
                self.audio.seek_local(0.0);
            } else if self.config.repeat_mode == "all" {
                self.step_track(1);
            } else {
                self.audio.set_playing(false);
            }
        }

        if let Some(done) = self.pack_downloader.take_completion() {
            match done {
                Ok(msg) => {
                    self.reload_packs();
                    self.reload_visual_packs();
                    if self.config.audio_source.kind == "station"
                        && !self.config.prefer_synth_stations
                        && self.active_curated_track.is_none()
                    {
                        let st_id = self.config.audio_source.id.clone();
                        let playing = self.audio.is_playing();
                        self.activate_station(&st_id, playing);
                    }
                    self.toast(msg);
                }
                Err(err) => self.toast(err),
            }
        }

        if self.last_sec_tick.elapsed() < Duration::from_secs(1) {
            return;
        }
        self.last_sec_tick = Instant::now();

        if self.focus_running {
            self.focus_remaining_sec = self.focus_remaining_sec.saturating_sub(1);
            if self.focus_remaining_sec == 0 {
                self.focus_running = false;
                self.audio.play_chime_kind(&self.config.focus_chime);
                if !self.focus_is_break {
                    self.config.completed_focus_sessions += 1;
                    self.focus_is_break = true;
                    self.focus_remaining_sec = self.config.break_minutes.max(1) * 60;
                    self.save_config();
                    self.plugin_mgr
                        .dispatch_event(&PluginEvent::FocusSessionComplete {
                            total_sessions: self.config.completed_focus_sessions as i32,
                        });
                    self.toast("Focus session complete! Time for a short break.");
                } else {
                    self.focus_is_break = false;
                    self.focus_remaining_sec = self.config.focus_minutes.max(1) * 60;
                    self.toast("Break complete! Ready for the next focus block.");
                }
            }
        }

        if self.sleep_running {
            self.sleep_remaining_sec = self.sleep_remaining_sec.saturating_sub(1);
            if self.sleep_remaining_sec <= 30 {
                self.audio
                    .set_sleep_fade(self.sleep_remaining_sec as f32 / 30.0);
            }
            if self.sleep_remaining_sec == 0 {
                self.sleep_running = false;
                self.audio.sleep_stop();
                self.toast("Sleep timer finished — playback paused");
            }
        }
    }
}

impl eframe::App for KissaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f32().min(0.1);
        self.last_frame = now;

        self.handle_startup_overrides();
        self.sync_visual_media(ctx);
        self.media.poll_video_frame(ctx);
        self.tick_timers();
        if self.pack_downloader.is_busy() {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
        self.handle_shortcuts(ctx);

        // Handle OS drag-and-drop onto window
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        for path in dropped {
            self.register_dropped_or_picked_path(&path);
        }

        // Track user activity for gentle idle auto-fade HUD
        let active_input = ctx.input(|i| {
            i.pointer.delta().length_sq() > 0.25
                || i.pointer.any_down()
                || i.pointer.any_released()
                || i.smooth_scroll_delta.length_sq() > 0.1
                || !i.keys_down.is_empty()
        });
        if active_input {
            self.last_pointer_activity = Instant::now();
        }
        let keep_hud_bright = !self.config.idle_auto_hide
            || self.active_panel.is_some()
            || self.menu_open
            || self.more_tray_open
            || self.welcome_open
            || self.screenshot_target.is_some()
            || self.last_pointer_activity.elapsed() < Duration::from_secs(6);
        let target_alpha = if keep_hud_bright { 1.0_f32 } else { 0.18_f32 };
        let lerp_t = (dt * 6.0).clamp(0.0, 1.0);
        self.hud_alpha += (target_alpha - self.hud_alpha) * lerp_t;

        if self.audio.is_playing() && !self.config.visual_fx.low_power_mode {
            self.vinyl_angle = (self.vinyl_angle + dt * 0.9) % std::f32::consts::TAU;
        }
        if self.config.show_visualizer && !self.config.visual_fx.low_power_mode {
            let raw = self.audio.meter_bands();
            for (dst, &src) in self.smoothed_bands.iter_mut().zip(raw.iter()) {
                let speed = if src > *dst { 18.0 } else { 8.0 };
                *dst += (src - *dst) * (dt * speed).clamp(0.0, 1.0);
            }
        } else {
            self.smoothed_bands = [0.0; 8];
        }

        // Full-bleed atmospheric background stage
        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(Color32::from_rgb(14, 12, 18)))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                self.renderer.paint(
                    ui.painter(),
                    rect,
                    dt,
                    &self.config.visual,
                    &self.config.visual_fx,
                    &self.media,
                );
            });

        // Clean 3-zone Warm Jazz Kissa HUD (or First-Run Welcome Vibe Picker)
        if self.welcome_open {
            show_welcome_vibe_picker(ctx, self);
        } else if !self.hud_hidden {
            show_top_hud(ctx, self);
            show_now_playing_overlay(ctx, self);
            show_pinned_focus_widget(ctx, self);
            show_active_popover(ctx, self);

            let active_mod_id = match &self.active_panel {
                Some(ActivePanel::Builtin(id)) => Some(id.as_str()),
                Some(ActivePanel::ExternalPlugin { module_id, .. }) => Some(module_id.as_str()),
                _ => None,
            };
            let active_sounds_count = self.config.ambience.values().filter(|&&v| v > 0.01).count()
                + self
                    .config
                    .custom_ambience
                    .values()
                    .filter(|&&v| v > 0.01)
                    .count();
            let local_progress = if self.config.audio_source.kind == "local"
                || self.active_curated_track.is_some()
            {
                Some(self.audio.local_progress())
            } else {
                None
            };

            let dock_events = show_dock(
                ctx,
                &DockViewState {
                    playing: self.audio.is_playing(),
                    volume: self.config.volume,
                    muted: self.config.muted,
                    modules: &self.plugin_snap.dock_modules,
                    active_module_id: active_mod_id,
                    active_sounds_count,
                    focus_active: self.focus_running,
                    sleep_active: self.sleep_running,
                    hud_alpha: self.hud_alpha,
                    meter_bands: self.smoothed_bands,
                    show_visualizer: self.config.show_visualizer
                        && !self.config.visual_fx.low_power_mode,
                    compact_dock: self.config.compact_dock,
                    more_tray_open: self.more_tray_open,
                    local_progress,
                },
            );

            if dock_events.toggle_play {
                self.audio.toggle_play();
            }
            if dock_events.prev_clicked {
                self.step_track(-1);
            }
            if dock_events.next_clicked {
                self.step_track(1);
            }
            if dock_events.toggle_mute {
                self.config.muted = !self.config.muted;
                self.audio.set_muted(self.config.muted);
                self.save_config();
            }
            if let Some(v) = dock_events.new_volume {
                self.config.volume = v;
                if v > 0.0 && self.config.muted {
                    self.config.muted = false;
                    self.audio.set_muted(false);
                }
                self.audio.set_volume(v);
                self.save_config();
            }
            if let Some(secs) = dock_events.seek_secs {
                self.audio.seek_local(secs);
            }
            if let Some(m) = dock_events.clicked_module {
                self.toggle_dock_module(&m);
            }
            if dock_events.toggle_more_tray {
                self.more_tray_open = !self.more_tray_open;
                if self.more_tray_open {
                    self.menu_open = false;
                }
            }
            if dock_events.open_plugin_manager {
                self.toggle_plugin_manager();
            }
            if dock_events.open_audio_menu {
                self.menu_open = true;
                self.more_tray_open = false;
                self.device_picker_open = true;
                self.refresh_audio_devices();
            }
        } else {
            egui::Area::new(egui::Id::new("kissa_restore_hud"))
                .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -16.0))
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    if hud_pill_btn(ui, "Show Controls (H)", TEXT_SECONDARY) {
                        self.hud_hidden = false;
                    }
                });
        }

        show_drop_overlay(ctx);

        // Toast notification
        if let Some((msg, at)) = &self.toast_msg {
            if at.elapsed() < Duration::from_secs(3) {
                egui::Area::new(egui::Id::new("kissa_toast"))
                    .anchor(Align2::RIGHT_TOP, Vec2::new(-20.0, 58.0))
                    .order(egui::Order::Tooltip)
                    .show(ctx, |ui| {
                        elevated_glass_frame(11, Margin::symmetric(12, 8)).show(ui, |ui| {
                            ui.label(body(msg, 12.0, TEXT_PRIMARY));
                        });
                    });
            } else {
                self.toast_msg = None;
            }
        }

        self.frame_count = self.frame_count.saturating_add(1);

        // Handle automated native screenshot capture (--screenshot <path>)
        if let Some(out_path) = self.screenshot_target.clone() {
            let captured = ctx.input(|i| {
                i.events.iter().find_map(|e| {
                    if let egui::Event::Screenshot { image, .. } = e {
                        Some(image.clone())
                    } else {
                        None
                    }
                })
            });
            if let Some(img) = captured {
                let raw: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
                let _ = image::save_buffer(
                    &out_path,
                    &raw,
                    img.width() as u32,
                    img.height() as u32,
                    image::ColorType::Rgba8,
                );
                self.screenshot_target = None;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            } else if !self.screenshot_requested && self.frame_count >= 18 {
                self.screenshot_requested = true;
                ctx.send_viewport_cmd(ViewportCommand::Screenshot(egui::UserData::default()));
            }
        }

        // Adaptive FPS cap (ultra-low CPU/GPU footprint)
        let minimized = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
        if minimized && self.config.visual_fx.pause_when_hidden {
            ctx.request_repaint_after(Duration::from_millis(500));
        } else if self.config.visual_fx.low_power_mode {
            ctx.request_repaint_after(Duration::from_millis(1000 / 15));
        } else {
            let fps = self.config.visual_fx.fps_cap.clamp(12, 60);
            ctx.request_repaint_after(Duration::from_millis((1000 / fps) as u64));
        }
    }
}

fn hud_pill_btn(ui: &mut egui::Ui, label: &str, color: Color32) -> bool {
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = Vec2::new(11.0, 5.0);
        let btn = egui::Button::new(RichText::new(label).size(11.5).color(color))
            .fill(GLASS_SURFACE)
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(99));
        ui.add(btn).clicked()
    })
    .inner
}
