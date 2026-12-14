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

fn bundled_pack_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            roots.push(dir.join("assets").join("music"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        roots.push(cwd.join("assets").join("music"));
    }
    roots.push(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("music"),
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

pub fn remove_user_pack(user_packs_dir: &Path, pack_id: &str) -> Result<(), String> {
    if pack_id.is_empty()
        || pack_id.contains("..")
        || pack_id.contains('/')
        || pack_id.contains('\\')
    {
        return Err("Invalid pack ID".to_string());
    }
    let dir = user_packs_dir.join(pack_id);
    if !dir.is_dir() {
        return Err(format!("Pack '{pack_id}' not found"));
    }
    fs::remove_dir_all(&dir).map_err(|e| format!("Failed removing pack '{pack_id}': {e}"))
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
            if let Err(err) = download_with_curl(tr.download_url, &part_path, cancel_flag) {
                let _ = fs::remove_file(&part_path);
                let recovered = if !cancel_flag.load(Ordering::Relaxed) {
                    if let Some(fb) = tr.fallback_url {
                        download_with_curl(fb, &part_path, cancel_flag)
                    } else {
                        Err(err)
                    }
                } else {
                    Err(err)
                };
                if let Err(final_err) = recovered {
                    let _ = fs::remove_file(&part_path);
                    return Err(format!("{} ({}): {final_err}", tr.title, spec.name));
                }
            }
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
        "Kissa-Lofi/0.3",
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
}
