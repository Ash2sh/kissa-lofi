use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackManifest {
    pub id: String,
    pub name: String,
    pub description: String,
    pub license: String,
    pub tracks: Vec<PackTrackEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackTrackEntry {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub station_id: String,
    pub mood: String,
    pub file: String,
    pub license: String,
    pub source_url: String,
    pub bpm_hint: u16,
    #[serde(default)]
    pub duration_secs: f32,
}

#[derive(Debug, Clone)]
pub struct CuratedTrack {
    pub id: String,
    pub pack_id: String,
    pub title: String,
    pub artist: String,
    pub station_id: String,
    pub mood: String,
    pub file_path: PathBuf,
    pub license: String,
    pub source_url: String,
    pub bpm_hint: u16,
    pub duration_secs: f32,
}

#[derive(Debug, Clone)]
pub struct LoadedPack {
    pub id: String,
    pub name: String,
    pub description: String,
    pub license: String,
    pub dir: PathBuf,
    pub bundled: bool,
    pub tracks: Vec<CuratedTrack>,
}

#[derive(Debug, Clone)]
pub struct DownloadableTrackSpec {
    pub id: &'static str,
    pub title: &'static str,
    pub artist: &'static str,
    pub station_id: &'static str,
    pub mood: &'static str,
    pub file: &'static str,
    pub license: &'static str,
    pub source_url: &'static str,
    pub download_url: &'static str,
    pub fallback_url: Option<&'static str>,
    pub bpm_hint: u16,
    pub approx_secs: f32,
}

#[derive(Debug, Clone)]
pub struct DownloadablePackSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub license: &'static str,
    pub approx_mb: &'static str,
    pub tracks: &'static [DownloadableTrackSpec],
}

pub const DOWNLOADABLE_PACKS: &[DownloadablePackSpec] = &[
    DownloadablePackSpec {
        id: "holizna-lofi-vol1",
        name: "HoliznaCC0 · Night & Rain Vol. 1",
        description: "Four mellow late-night CC0 lofi beats by HoliznaCC0, one for each mood station.",
        license: "CC0 1.0",
        approx_mb: "~22 MB",
        tracks: &[
            DownloadableTrackSpec {
                id: "vol1-chilling-one-night",
                title: "One Night In France",
                artist: "HoliznaCC0",
                station_id: "focus-zone-relax-mellow",
                mood: "CHILLING",
                file: "chilling_one_night_in_france.mp3",
                license: "CC0 1.0",
                source_url: "https://freemusicarchive.org/music/holiznacc0/public-domain-lofi/one-night-in-france-lofi-nostalgic-chill",
                download_url: "https://freemusicarchive.org/track/one-night-in-france-lofi-nostalgic-chill/stream/",
                fallback_url: Some("https://files.freemusicarchive.org/storage-freemusicarchive-org/tracks/hgY8pG5KicULRbUJjUVavqs1h53lNSHdLptPoCwS.mp3"),
                bpm_hint: 74,
                approx_secs: 185.0,
            },
            DownloadableTrackSpec {
                id: "vol1-focusing-still-life",
                title: "Still Life",
                artist: "HoliznaCC0",
                station_id: "midnight-study-rhodes",
                mood: "FOCUSING",
                file: "focusing_still_life.mp3",
                license: "CC0 1.0",
                source_url: "https://freemusicarchive.org/music/holiznacc0/public-domain-lofi/still-life-lofi-chill-nostalgic",
                download_url: "https://freemusicarchive.org/track/still-life-lofi-chill-nostalgic/stream/",
                fallback_url: Some("https://files.freemusicarchive.org/storage-freemusicarchive-org/tracks/X2xAunfMENT4KSm1XpnQC2qUUC4hcMVbDXBMw9GI.mp3"),
                bpm_hint: 78,
                approx_secs: 130.0,
            },
            DownloadableTrackSpec {
                id: "vol1-drifting-ocean-memory",
                title: "Ocean Memory",
                artist: "HoliznaCC0",
                station_id: "tokyo-afterhours-dub",
                mood: "DRIFTING",
                file: "drifting_ocean_memory.mp3",
                license: "CC0 1.0",
                source_url: "https://freemusicarchive.org/music/holiznacc0/ocean-memory-lo-fi-chill/ocean-memory",
                download_url: "https://freemusicarchive.org/track/ocean-memory/stream/",
                fallback_url: Some("https://files.freemusicarchive.org/storage-freemusicarchive-org/tracks/jkiKJYaKX3gCpdz1GF8UuNr17z0h0WAf8bIFY409.mp3"),
                bpm_hint: 70,
                approx_secs: 150.0,
            },
            DownloadableTrackSpec {
                id: "vol1-unwinding-down-time",
                title: "Down Time",
                artist: "HoliznaCC0",
                station_id: "sleepy-sunset-tape",
                mood: "UNWINDING",
                file: "unwinding_down_time.mp3",
                license: "CC0 1.0",
                source_url: "https://freemusicarchive.org/music/holiznacc0/public-domain-lofi/down-time-lofi-peaceful-mp3",
                download_url: "https://freemusicarchive.org/track/down-time-lofi-peaceful-mp3/stream/",
                fallback_url: Some("https://files.freemusicarchive.org/storage-freemusicarchive-org/tracks/HXpGyFBObrT0P6D50O8gDWbuEmcOeFRZfcqKsc6C.mp3"),
                bpm_hint: 64,
                approx_secs: 125.0,
            },
        ],
    },
    DownloadablePackSpec {
        id: "community-cc0-chill",
        name: "Community CC0 · Late Study Mix",
        description: "Four independent CC0 lofi tracks from OpenGameArt and FMA (omfgdude, Tarush Singhal, pickentcode, HoliznaCC0).",
        license: "CC0 1.0",
        approx_mb: "~17 MB",
        tracks: &[
            DownloadableTrackSpec {
                id: "comm-chilling-chill-lofi",
                title: "Chill Lofi",
                artist: "omfgdude",
                station_id: "focus-zone-relax-mellow",
                mood: "CHILLING",
                file: "chilling_chill_lofi.mp3",
                license: "CC0 1.0",
                source_url: "https://opengameart.org/content/chill-lofi-inspired",
                download_url: "https://opengameart.org/sites/default/files/ChillLofiR.mp3",
                fallback_url: Some("https://opengameart.org/sites/default/files/ChillLofiR_0.mp3"),
                bpm_hint: 74,
                approx_secs: 105.0,
            },
            DownloadableTrackSpec {
                id: "comm-focusing-happy-lofi-day",
                title: "Happy Lofi Day",
                artist: "Tarush Singhal",
                station_id: "midnight-study-rhodes",
                mood: "FOCUSING",
                file: "focusing_happy_lofi_day.mp3",
                license: "CC0 1.0",
                source_url: "https://opengameart.org/content/happy-lofi-day",
                download_url: "https://opengameart.org/sites/default/files/rhodes.mp3",
                fallback_url: Some("https://opengameart.org/sites/default/files/rhodes_0.mp3"),
                bpm_hint: 78,
                approx_secs: 110.0,
            },
            DownloadableTrackSpec {
                id: "comm-drifting-japanese-lofi",
                title: "Japanese Lofi Hip-Hop",
                artist: "pickentcode",
                station_id: "tokyo-afterhours-dub",
                mood: "DRIFTING",
                file: "drifting_japanese_lofi.mp3",
                license: "CC0 1.0",
                source_url: "https://opengameart.org/content/japanese-lofi-hiphop-track",
                download_url: "https://opengameart.org/sites/default/files/gods_notebook_-_main_theme.mp3",
                fallback_url: Some("https://opengameart.org/sites/default/files/gods_notebook_-_main_theme_1.mp3"),
                bpm_hint: 72,
                approx_secs: 135.0,
            },
            DownloadableTrackSpec {
                id: "comm-unwinding-when-time-called",
                title: "When Time Called Me Darling",
                artist: "HoliznaCC0",
                station_id: "sleepy-sunset-tape",
                mood: "UNWINDING",
                file: "unwinding_when_time_called_me_darling.mp3",
                license: "CC0 1.0",
                source_url: "https://freemusicarchive.org/music/holiznacc0/public-domain-lofi/when-time-called-me-darling-lofi-relaxing-chill",
                download_url: "https://freemusicarchive.org/track/when-time-called-me-darling-lofi-relaxing-chill/stream/",
                fallback_url: Some("https://files.freemusicarchive.org/storage-freemusicarchive-org/tracks/3Jox99wj2ur7YR7O1ug3fdP8NdOOpmHfVPFBRhq5.mp3"),
                bpm_hint: 64,
                approx_secs: 205.0,
            },
        ],
    },
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualPackManifest {
    pub id: String,
    pub name: String,
    pub description: String,
    pub license: String,
    pub items: Vec<VisualPackEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VisualPackEntry {
    pub id: String,
    pub title: String,
    pub author: String,
    pub file: String,
    pub license: String,
    pub source_url: String,
    pub paired_room_id: String,
}

#[derive(Debug, Clone)]
pub struct CuratedVisual {
    pub id: String,
    pub pack_id: String,
    pub title: String,
    pub author: String,
    pub file_path: PathBuf,
    pub license: String,
    pub source_url: String,
    pub paired_room_id: String,
}

#[derive(Debug, Clone)]
pub struct LoadedVisualPack {
    pub id: String,
    pub name: String,
    pub description: String,
    pub license: String,
    pub dir: PathBuf,
    pub items: Vec<CuratedVisual>,
}

#[derive(Debug, Clone)]
pub struct DownloadableVisualSpec {
    pub id: &'static str,
    pub title: &'static str,
    pub author: &'static str,
    pub file: &'static str,
    pub license: &'static str,
    pub source_url: &'static str,
    pub download_url: &'static str,
    pub paired_room_id: &'static str,
}

#[derive(Debug, Clone)]
pub struct DownloadableVisualPackSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub license: &'static str,
    pub approx_mb: &'static str,
    pub items: &'static [DownloadableVisualSpec],
}

pub const DOWNLOADABLE_VISUAL_PACKS: &[DownloadableVisualPackSpec] = &[
    DownloadableVisualPackSpec {
        id: "night-rain-and-stars",
        name: "Night Rain & Starlight Loops",
        description: "Four widescreen HD rain & starry night sky video loops from Wikimedia Commons (CC0 / Public Domain / CC BY 4.0).",
        license: "CC0 / CC BY 4.0",
        approx_mb: "~22 MB",
        items: &[
            DownloadableVisualSpec {
                id: "vid-night-city-rain",
                title: "Night City Raindrops",
                author: "slavikfi (Vjatseslav Robtsenkov)",
                file: "night_city_raindrops.webm",
                license: "CC0 1.0",
                source_url: "https://commons.wikimedia.org/wiki/File:Raindrops_against_the_window_in_the_night_city,_Las_Palmas.webm",
                download_url: "https://upload.wikimedia.org/wikipedia/commons/9/95/Raindrops_against_the_window_in_the_night_city%2C_Las_Palmas.webm",
                paired_room_id: "rainy-window-cat",
            },
            DownloadableVisualSpec {
                id: "vid-tokyo-spring-rain",
                title: "Tokyo Spring Rain",
                author: "Fumikas Sagisavas",
                file: "tokyo_spring_rain.webm",
                license: "CC BY 4.0",
                source_url: "https://commons.wikimedia.org/wiki/File:Heavy_rain_in_early_spring_in_Tokyo.webm",
                download_url: "https://upload.wikimedia.org/wikipedia/commons/5/5c/Heavy_rain_in_early_spring_in_Tokyo.webm",
                paired_room_id: "neon-rain-skyline",
            },
            DownloadableVisualSpec {
                id: "vid-milky-way-sky",
                title: "Milky Way Night Sky",
                author: "Joshua Tree National Park",
                file: "milky_way_night_sky.webm",
                license: "Public Domain",
                source_url: "https://commons.wikimedia.org/wiki/File:Milky_Way_over_a_Joshua_tree_(30865856965).webm",
                download_url: "https://upload.wikimedia.org/wikipedia/commons/9/92/Milky_Way_over_a_Joshua_tree_%2830865856965%29.webm",
                paired_room_id: "midnight-starlight",
            },
            DownloadableVisualSpec {
                id: "vid-stars-clouds",
                title: "Stars & Drifting Clouds",
                author: "Joshua Tree National Park",
                file: "stars_and_clouds.webm",
                license: "Public Domain",
                source_url: "https://commons.wikimedia.org/wiki/File:Stars_and_Clouds_Over_Headstone_Rock_(30230087163).webm",
                download_url: "https://upload.wikimedia.org/wikipedia/commons/1/12/Stars_and_Clouds_Over_Headstone_Rock_%2830230087163%29.webm",
                paired_room_id: "midnight-starlight",
            },
        ],
    },
    DownloadableVisualPackSpec {
        id: "cozy-nature-loops",
        name: "Hearth, Snow & Ocean Loops",
        description: "Four widescreen HD snowfall, ocean waves, dusk clouds, and fireplace loops from Wikimedia Commons (CC0 / CC BY).",
        license: "CC0 / CC BY",
        approx_mb: "~42 MB",
        items: &[
            DownloadableVisualSpec {
                id: "vid-snow-streetlamp",
                title: "Snowfall Under Streetlamp",
                author: "W.carter",
                file: "snowfall_streetlamp.webm",
                license: "CC BY 4.0",
                source_url: "https://commons.wikimedia.org/wiki/File:Snow_under_LED_street_light_in_Tuntorp,_Brastad.webm",
                download_url: "https://upload.wikimedia.org/wikipedia/commons/f/f1/Snow_under_LED_street_light_in_Tuntorp%2C_Brastad.webm",
                paired_room_id: "rainy-window-cat",
            },
            DownloadableVisualSpec {
                id: "vid-ocean-waves",
                title: "Ocean Surface Waves",
                author: "Mostafameraji",
                file: "ocean_surface_waves.ogv",
                license: "CC0 1.0",
                source_url: "https://commons.wikimedia.org/wiki/File:Ocean_surface_waves_06.ogv",
                download_url: "https://upload.wikimedia.org/wikipedia/commons/0/08/Ocean_surface_waves_06.ogv",
                paired_room_id: "midnight-starlight",
            },
            DownloadableVisualSpec {
                id: "vid-dusk-clouds",
                title: "Warm Dusk Clouds",
                author: "Sparkus Design",
                file: "warm_dusk_clouds.webm",
                license: "CC BY 2.0",
                source_url: "https://commons.wikimedia.org/wiki/File:Cloudy_sunset_on_the_edge_of_small_town._HD_1080p_Timelapse_(video).webm",
                download_url: "https://upload.wikimedia.org/wikipedia/commons/8/86/Cloudy_sunset_on_the_edge_of_small_town._HD_1080p_Timelapse_%28video%29.webm",
                paired_room_id: "warm-study-dusk",
            },
            DownloadableVisualSpec {
                id: "vid-hearth-fireplace",
                title: "Hearth Fireplace Glow",
                author: "free video library",
                file: "hearth_fireplace_glow.webm",
                license: "CC BY 3.0",
                source_url: "https://commons.wikimedia.org/wiki/File:Fantastic-fireplace-fire-chimney-hearth-_background_-_texture_-_motion_graphics_-_free_video_library.webm",
                download_url: "https://upload.wikimedia.org/wikipedia/commons/b/bb/Fantastic-fireplace-fire-chimney-hearth-_background_-_texture_-_motion_graphics_-_free_video_library.webm",
                paired_room_id: "warm-study-dusk",
            },
        ],
    },
];

fn bundled_sub_roots(sub: &str) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            roots.push(dir.join("assets").join(sub));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        roots.push(cwd.join("assets").join(sub));
    }
    roots.push(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join(sub),
    );

    let mut deduped = Vec::new();
    let mut seen = HashSet::new();
    for root in roots {
        let key = root.canonicalize().unwrap_or_else(|_| root.clone());
        if seen.insert(key) {
            deduped.push(root);
        }
    }
    deduped
}

fn bundled_pack_roots() -> Vec<PathBuf> {
    bundled_sub_roots("music")
}

pub fn resolve_illustrated_room(room_id: &str) -> Option<PathBuf> {
    let file_name = format!("{room_id}.webp");
    for root in bundled_sub_roots("visuals/rooms") {
        if let Some(path) = safe_relative_file(&root, &file_name) {
            return Some(path);
        }
    }
    None
}

pub fn ffmpeg_available() -> bool {
    let mut cmd = Command::new("ffmpeg");
    cmd.arg("-version")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.status().map(|s| s.success()).unwrap_or(false)
}

fn safe_relative_file(base_dir: &Path, rel: &str) -> Option<PathBuf> {
    let rel_path = Path::new(rel);
    if rel_path.is_absolute() {
        return None;
    }
    for comp in rel_path.components() {
        if matches!(
            comp,
            Component::ParentDir | Component::RootDir | Component::Prefix(_)
        ) {
            return None;
        }
    }
    let resolved = base_dir.join(rel_path);
    resolved.is_file().then_some(resolved)
}

fn load_pack_from_dir(pack_dir: &Path, bundled: bool) -> Option<LoadedPack> {
    let manifest_path = pack_dir.join("pack.json");
    let raw = fs::read_to_string(&manifest_path).ok()?;
    let manifest: PackManifest = serde_json::from_str(&raw).ok()?;

    let mut tracks = Vec::new();
    for entry in manifest.tracks {
        if let Some(file_path) = safe_relative_file(pack_dir, &entry.file) {
            tracks.push(CuratedTrack {
                id: entry.id,
                pack_id: manifest.id.clone(),
                title: entry.title,
                artist: entry.artist,
                station_id: entry.station_id,
                mood: entry.mood,
                file_path,
                license: entry.license,
                source_url: entry.source_url,
                bpm_hint: entry.bpm_hint,
                duration_secs: entry.duration_secs,
            });
        }
    }

    if tracks.is_empty() {
        return None;
    }

    Some(LoadedPack {
        id: manifest.id,
        name: manifest.name,
        description: manifest.description,
        license: manifest.license,
        dir: pack_dir.to_path_buf(),
        bundled,
        tracks,
    })
}

fn scan_pack_root(root: &Path, bundled: bool, map: &mut HashMap<String, LoadedPack>) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        if let Some(pack) = load_pack_from_dir(&path, bundled) {
            match map.get(&pack.id) {
                Some(existing) if existing.bundled && !pack.bundled => {}
                Some(_) if bundled => {}
                _ => {
                    map.insert(pack.id.clone(), pack);
                }
            }
        }
    }
}

pub fn discover_packs(user_packs_dir: &Path) -> Vec<LoadedPack> {
    discover_packs_with_roots(&bundled_pack_roots(), user_packs_dir)
}

pub fn discover_packs_with_roots(
    bundled_roots: &[PathBuf],
    user_packs_dir: &Path,
) -> Vec<LoadedPack> {
    let mut by_id: HashMap<String, LoadedPack> = HashMap::new();
    for root in bundled_roots {
        scan_pack_root(root, true, &mut by_id);
    }
    scan_pack_root(user_packs_dir, false, &mut by_id);

    let mut list: Vec<LoadedPack> = by_id.into_values().collect();
    list.sort_by(|a, b| {
        let a_starter = a.id == "starter";
        let b_starter = b.id == "starter";
        b_starter
            .cmp(&a_starter)
            .then_with(|| b.bundled.cmp(&a.bundled))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    list
}

pub fn tracks_for_station(packs: &[LoadedPack], station_id: &str) -> Vec<CuratedTrack> {
    let mut out = Vec::new();
    for pack in packs {
        for tr in &pack.tracks {
            if tr.station_id == station_id {
                out.push(tr.clone());
            }
        }
    }
    out
}

fn remove_safe_dir(base_dir: &Path, pack_id: &str, kind_label: &str) -> Result<(), String> {
    if pack_id.is_empty()
        || pack_id.contains("..")
        || pack_id.contains('/')
        || pack_id.contains('\\')
    {
        return Err("Invalid pack ID".to_string());
    }
    let dir = base_dir.join(pack_id);
    if !dir.is_dir() {
        return Err(format!("{kind_label} '{pack_id}' not found"));
    }
    fs::remove_dir_all(&dir).map_err(|e| format!("Failed removing {kind_label} '{pack_id}': {e}"))
}

pub fn remove_user_pack(user_packs_dir: &Path, pack_id: &str) -> Result<(), String> {
    remove_safe_dir(user_packs_dir, pack_id, "Pack")
}

pub fn discover_visual_packs(user_visual_packs_dir: &Path) -> Vec<LoadedVisualPack> {
    let mut list = Vec::new();
    let Ok(entries) = fs::read_dir(user_visual_packs_dir) else {
        return list;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let manifest_path = path.join("pack.json");
        let Ok(raw) = fs::read_to_string(&manifest_path) else {
            continue;
        };
        let Ok(manifest) = serde_json::from_str::<VisualPackManifest>(&raw) else {
            continue;
        };
        let mut items = Vec::new();
        for item in manifest.items {
            if let Some(file_path) = safe_relative_file(&path, &item.file) {
                items.push(CuratedVisual {
                    id: item.id,
                    pack_id: manifest.id.clone(),
                    title: item.title,
                    author: item.author,
                    file_path,
                    license: item.license,
                    source_url: item.source_url,
                    paired_room_id: item.paired_room_id,
                });
            }
        }
        if !items.is_empty() {
            list.push(LoadedVisualPack {
                id: manifest.id,
                name: manifest.name,
                description: manifest.description,
                license: manifest.license,
                dir: path,
                items,
            });
        }
    }
    list.sort_by_key(|a| a.name.to_lowercase());
    list
}

pub fn remove_visual_pack(user_visual_packs_dir: &Path, pack_id: &str) -> Result<(), String> {
    remove_safe_dir(user_visual_packs_dir, pack_id, "Visual pack")
}

#[derive(Debug, Clone, Default)]
pub struct PackDownloadSnapshot {
    pub active_pack_id: Option<String>,
    pub track_index: usize,
    pub total_tracks: usize,
    pub status_label: String,
}

pub struct PackDownloader {
    progress: Arc<Mutex<PackDownloadSnapshot>>,
    completion: Arc<Mutex<Option<Result<String, String>>>>,
    cancel_flag: Arc<AtomicBool>,
}

impl Default for PackDownloader {
    fn default() -> Self {
        Self::new()
    }
}

impl PackDownloader {
    pub fn new() -> Self {
        Self {
            progress: Arc::new(Mutex::new(PackDownloadSnapshot::default())),
            completion: Arc::new(Mutex::new(None)),
            cancel_flag: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn is_busy(&self) -> bool {
        self.progress
            .lock()
            .map(|p| p.active_pack_id.is_some())
            .unwrap_or(false)
    }

    pub fn progress(&self) -> PackDownloadSnapshot {
        self.progress.lock().map(|p| p.clone()).unwrap_or_default()
    }

    pub fn cancel(&self) {
        self.cancel_flag.store(true, Ordering::Relaxed);
    }

    pub fn take_completion(&self) -> Option<Result<String, String>> {
        self.completion.lock().ok().and_then(|mut c| c.take())
    }

    pub fn start_download(&mut self, pack_id: &str, user_packs_dir: PathBuf) -> Result<(), String> {
        let Some(spec) = DOWNLOADABLE_PACKS.iter().find(|p| p.id == pack_id) else {
            return Err(format!("Unknown music pack: {pack_id}"));
        };
        if self.is_busy() {
            return Err("Another music pack download is already running".to_string());
        }

        self.cancel_flag.store(false, Ordering::Relaxed);
        if let Ok(mut c) = self.completion.lock() {
            *c = None;
        }
        if let Ok(mut p) = self.progress.lock() {
            *p = PackDownloadSnapshot {
                active_pack_id: Some(spec.id.to_string()),
                track_index: 0,
                total_tracks: spec.tracks.len(),
                status_label: format!("Starting {}...", spec.name),
            };
        }

        let progress_arc = Arc::clone(&self.progress);
        let completion_arc = Arc::clone(&self.completion);
        let cancel_arc = Arc::clone(&self.cancel_flag);
        let spec_clone = spec.clone();

        thread::spawn(move || {
            let result =
                run_pack_download(&spec_clone, &user_packs_dir, &progress_arc, &cancel_arc);
            if let Ok(mut p) = progress_arc.lock() {
                *p = PackDownloadSnapshot::default();
            }
            if let Ok(mut c) = completion_arc.lock() {
                *c = Some(result);
            }
        });

        Ok(())
    }

    pub fn start_visual_download(
        &mut self,
        pack_id: &str,
        user_visual_packs_dir: PathBuf,
    ) -> Result<(), String> {
        let Some(spec) = DOWNLOADABLE_VISUAL_PACKS.iter().find(|p| p.id == pack_id) else {
            return Err(format!("Unknown visual pack: {pack_id}"));
        };
        if self.is_busy() {
            return Err("Another pack download is already running".to_string());
        }

        self.cancel_flag.store(false, Ordering::Relaxed);
        if let Ok(mut c) = self.completion.lock() {
            *c = None;
        }
        if let Ok(mut p) = self.progress.lock() {
            *p = PackDownloadSnapshot {
                active_pack_id: Some(spec.id.to_string()),
                track_index: 0,
                total_tracks: spec.items.len(),
                status_label: format!("Starting {}...", spec.name),
            };
        }

        let progress_arc = Arc::clone(&self.progress);
        let completion_arc = Arc::clone(&self.completion);
        let cancel_arc = Arc::clone(&self.cancel_flag);
        let spec_clone = spec.clone();

        thread::spawn(move || {
            let result = run_visual_pack_download(
                &spec_clone,
                &user_visual_packs_dir,
                &progress_arc,
                &cancel_arc,
            );
            if let Ok(mut p) = progress_arc.lock() {
                *p = PackDownloadSnapshot::default();
            }
            if let Ok(mut c) = completion_arc.lock() {
                *c = Some(result);
            }
        });

        Ok(())
    }
}

fn download_with_fallback(
    primary_url: &str,
    fallback_url: Option<&str>,
    part_path: &Path,
    cancel_flag: &Arc<AtomicBool>,
) -> Result<(), String> {
    match download_with_curl(primary_url, part_path, cancel_flag) {
        Ok(()) => Ok(()),
        Err(err) => {
            let _ = fs::remove_file(part_path);
            if cancel_flag.load(Ordering::Relaxed) {
                return Err(err);
            }
            if let Some(fb) = fallback_url {
                if let Err(fb_err) = download_with_curl(fb, part_path, cancel_flag) {
                    let _ = fs::remove_file(part_path);
                    return Err(fb_err);
                }
                Ok(())
            } else {
                Err(err)
            }
        }
    }
}

fn run_visual_pack_download(
    spec: &DownloadableVisualPackSpec,
    user_visual_packs_dir: &Path,
    progress: &Arc<Mutex<PackDownloadSnapshot>>,
    cancel_flag: &Arc<AtomicBool>,
) -> Result<String, String> {
    let pack_dir = user_visual_packs_dir.join(spec.id);
    fs::create_dir_all(&pack_dir).map_err(|e| {
        format!(
            "Failed to create visual pack directory {}: {e}",
            pack_dir.display()
        )
    })?;

    let mut manifest_entries = Vec::with_capacity(spec.items.len());
    for (idx, item) in spec.items.iter().enumerate() {
        if cancel_flag.load(Ordering::Relaxed) {
            return Err(format!("Cancelled downloading {}", spec.name));
        }
        if let Ok(mut p) = progress.lock() {
            p.track_index = idx + 1;
            p.status_label = format!(
                "Downloading {}/{}: {} — {}",
                idx + 1,
                spec.items.len(),
                item.title,
                item.author
            );
        }

        let final_path = pack_dir.join(item.file);
        if !final_path.is_file() {
            let part_path = pack_dir.join(format!("{}.part", item.file));
            download_with_fallback(item.download_url, None, &part_path, cancel_flag)
                .map_err(|e| format!("{} ({}): {e}", item.title, spec.name))?;
            fs::rename(&part_path, &final_path)
                .map_err(|e| format!("Failed saving {}: {e}", item.file))?;
        }

        manifest_entries.push(VisualPackEntry {
            id: item.id.to_string(),
            title: item.title.to_string(),
            author: item.author.to_string(),
            file: item.file.to_string(),
            license: item.license.to_string(),
            source_url: item.source_url.to_string(),
            paired_room_id: item.paired_room_id.to_string(),
        });
    }

    let manifest = VisualPackManifest {
        id: spec.id.to_string(),
        name: spec.name.to_string(),
        description: spec.description.to_string(),
        license: spec.license.to_string(),
        items: manifest_entries,
    };
    let manifest_raw = serde_json::to_string_pretty(&manifest)
        .map_err(|e| format!("Failed serializing visual pack manifest: {e}"))?;
    fs::write(pack_dir.join("pack.json"), manifest_raw)
        .map_err(|e| format!("Failed writing pack.json: {e}"))?;

    Ok(format!(
        "Installed {} ({} video scenes)",
        spec.name,
        spec.items.len()
    ))
}

fn run_pack_download(
    spec: &DownloadablePackSpec,
    user_packs_dir: &Path,
    progress: &Arc<Mutex<PackDownloadSnapshot>>,
    cancel_flag: &Arc<AtomicBool>,
) -> Result<String, String> {
    let pack_dir = user_packs_dir.join(spec.id);
    fs::create_dir_all(&pack_dir).map_err(|e| {
        format!(
            "Failed to create pack directory {}: {e}",
            pack_dir.display()
        )
    })?;

    let mut manifest_entries = Vec::with_capacity(spec.tracks.len());

    for (idx, tr) in spec.tracks.iter().enumerate() {
        if cancel_flag.load(Ordering::Relaxed) {
            return Err(format!("Cancelled downloading {}", spec.name));
        }

        if let Ok(mut p) = progress.lock() {
            p.track_index = idx + 1;
            p.status_label = format!(
                "Downloading {}/{}: {} — {}",
                idx + 1,
                spec.tracks.len(),
                tr.title,
                tr.artist
            );
        }

        let final_path = pack_dir.join(tr.file);
        if !final_path.is_file() {
            let part_path = pack_dir.join(format!("{}.part", tr.file));
            download_with_fallback(tr.download_url, tr.fallback_url, &part_path, cancel_flag)
                .map_err(|e| format!("{} ({}): {e}", tr.title, spec.name))?;
            fs::rename(&part_path, &final_path)
                .map_err(|e| format!("Failed saving {}: {e}", tr.file))?;
        }

        manifest_entries.push(PackTrackEntry {
            id: tr.id.to_string(),
            title: tr.title.to_string(),
            artist: tr.artist.to_string(),
            station_id: tr.station_id.to_string(),
            mood: tr.mood.to_string(),
            file: tr.file.to_string(),
            license: tr.license.to_string(),
            source_url: tr.source_url.to_string(),
            bpm_hint: tr.bpm_hint,
            duration_secs: tr.approx_secs,
        });
    }

    let manifest = PackManifest {
        id: spec.id.to_string(),
        name: spec.name.to_string(),
        description: spec.description.to_string(),
        license: spec.license.to_string(),
        tracks: manifest_entries,
    };
    let manifest_raw = serde_json::to_string_pretty(&manifest)
        .map_err(|e| format!("Failed serializing pack manifest: {e}"))?;
    fs::write(pack_dir.join("pack.json"), manifest_raw)
        .map_err(|e| format!("Failed writing pack.json: {e}"))?;

    Ok(format!(
        "Installed {} ({} tracks, CC0 1.0)",
        spec.name,
        spec.tracks.len()
    ))
}

fn download_with_curl(
    url: &str,
    part_path: &Path,
    cancel_flag: &Arc<AtomicBool>,
) -> Result<(), String> {
    let mut cmd = Command::new("curl");
    cmd.args([
        "-fsSL",
        "--retry",
        "2",
        "--connect-timeout",
        "15",
        "-A",
        "Kissa-Lofi/0.5 (https://github.com/Ash2sh/kissa-lofi)",
        "-o",
    ])
    .arg(part_path)
    .arg(url)
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::piped());

    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Could not launch curl: {e}"))?;

    loop {
        if cancel_flag.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Download cancelled".to_string());
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                if status.success() {
                    let meta = fs::metadata(part_path)
                        .map_err(|e| format!("Missing downloaded file: {e}"))?;
                    if meta.len() < 4096 {
                        return Err("Downloaded file was unexpectedly small".to_string());
                    }
                    return Ok(());
                }
                return Err(format!("curl exited with status {status}"));
            }
            Ok(None) => thread::sleep(Duration::from_millis(120)),
            Err(e) => return Err(format!("Failed waiting for curl: {e}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::decoder::LocalAudioStream;
    use crate::models::BUILTIN_STATIONS;

    #[test]
    fn starter_pack_manifest_loads_and_decodes_with_symphonia() {
        let bundled = vec![PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("music")];
        let temp_user = std::env::temp_dir().join("kissa_test_empty_user_packs");
        let _ = fs::remove_dir_all(&temp_user);

        let packs = discover_packs_with_roots(&bundled, &temp_user);
        let starter = packs
            .iter()
            .find(|p| p.id == "starter")
            .expect("bundled starter pack should load");
        assert!(starter.bundled);
        assert_eq!(starter.tracks.len(), 4);

        for st in BUILTIN_STATIONS {
            let tracks = tracks_for_station(&packs, st.id);
            assert!(
                !tracks.is_empty(),
                "station {} should have >= 1 starter track",
                st.id
            );
            let stream = LocalAudioStream::open(tracks[0].file_path.clone(), 44_100)
                .unwrap_or_else(|e| panic!("failed decoding {}: {e}", tracks[0].title));
            assert!(
                stream.duration_secs() > 20.0,
                "track {} duration too short: {}",
                tracks[0].title,
                stream.duration_secs()
            );
        }
    }

    #[test]
    fn pack_discovery_handles_missing_and_user_packs() {
        let root =
            std::env::temp_dir().join(format!("kissa_test_user_packs_{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);

        let pack_dir = root.join("custom-pack");
        fs::create_dir_all(&pack_dir).unwrap();
        let existing_file = pack_dir.join("present.ogg");
        fs::write(&existing_file, b"placeholder").unwrap();

        let manifest = PackManifest {
            id: "custom-pack".to_string(),
            name: "Custom Pack".to_string(),
            description: "Test pack".to_string(),
            license: "CC0 1.0".to_string(),
            tracks: vec![
                PackTrackEntry {
                    id: "t1".to_string(),
                    title: "Present".to_string(),
                    artist: "Tester".to_string(),
                    station_id: "focus-zone-relax-mellow".to_string(),
                    mood: "CHILLING".to_string(),
                    file: "present.ogg".to_string(),
                    license: "CC0 1.0".to_string(),
                    source_url: "https://example.com".to_string(),
                    bpm_hint: 74,
                    duration_secs: 60.0,
                },
                PackTrackEntry {
                    id: "t2".to_string(),
                    title: "Missing".to_string(),
                    artist: "Tester".to_string(),
                    station_id: "focus-zone-relax-mellow".to_string(),
                    mood: "CHILLING".to_string(),
                    file: "does_not_exist.ogg".to_string(),
                    license: "CC0 1.0".to_string(),
                    source_url: "https://example.com".to_string(),
                    bpm_hint: 74,
                    duration_secs: 60.0,
                },
            ],
        };
        fs::write(
            pack_dir.join("pack.json"),
            serde_json::to_string_pretty(&manifest).unwrap(),
        )
        .unwrap();

        let packs = discover_packs_with_roots(&[], &root);
        assert_eq!(packs.len(), 1);
        assert_eq!(packs[0].tracks.len(), 1);
        assert_eq!(packs[0].tracks[0].title, "Present");

        assert!(remove_user_pack(&root, "../evil").is_err());
        assert!(remove_user_pack(&root, "custom-pack").is_ok());
        assert!(!pack_dir.exists());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn illustrated_default_rooms_exist_and_decode_as_webp() {
        let rooms = [
            "rainy-window-cat",
            "neon-rain-skyline",
            "midnight-starlight",
            "warm-study-dusk",
        ];
        for room_id in rooms {
            let path = resolve_illustrated_room(room_id)
                .unwrap_or_else(|| panic!("missing illustrated .webp room: {room_id}"));
            let img = image::open(&path)
                .unwrap_or_else(|e| panic!("failed decoding {}: {e}", path.display()));
            assert_eq!((img.width(), img.height()), (1280, 720), "room {room_id}");
        }
    }

    #[test]
    fn visual_pack_discovery_and_safe_removal() {
        let root =
            std::env::temp_dir().join(format!("kissa_test_visual_packs_{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);

        let pack_dir = root.join("test-video-pack");
        fs::create_dir_all(&pack_dir).unwrap();
        fs::write(pack_dir.join("rain.webm"), b"fake-webm").unwrap();

        let manifest = VisualPackManifest {
            id: "test-video-pack".to_string(),
            name: "Test Video Pack".to_string(),
            description: "Test visual pack".to_string(),
            license: "CC0 1.0".to_string(),
            items: vec![
                VisualPackEntry {
                    id: "v1".to_string(),
                    title: "Rain Clip".to_string(),
                    author: "Tester".to_string(),
                    file: "rain.webm".to_string(),
                    license: "CC0 1.0".to_string(),
                    source_url: "https://commons.wikimedia.org".to_string(),
                    paired_room_id: "rainy-window-cat".to_string(),
                },
                VisualPackEntry {
                    id: "v2".to_string(),
                    title: "Missing Clip".to_string(),
                    author: "Tester".to_string(),
                    file: "missing.webm".to_string(),
                    license: "CC0 1.0".to_string(),
                    source_url: "https://commons.wikimedia.org".to_string(),
                    paired_room_id: "rainy-window-cat".to_string(),
                },
            ],
        };
        fs::write(
            pack_dir.join("pack.json"),
            serde_json::to_string_pretty(&manifest).unwrap(),
        )
        .unwrap();

        let packs = discover_visual_packs(&root);
        assert_eq!(packs.len(), 1);
        assert_eq!(packs[0].items.len(), 1);
        assert_eq!(packs[0].items[0].title, "Rain Clip");

        assert!(remove_visual_pack(&root, "../bad").is_err());
        assert!(remove_visual_pack(&root, "test-video-pack").is_ok());
        assert!(!pack_dir.exists());

        let _ = fs::remove_dir_all(&root);
    }
}
