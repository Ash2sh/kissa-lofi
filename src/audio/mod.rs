pub mod ambience;
pub mod decoder;
pub mod dsp;
pub mod synth;

use ambience::AmbientMixer;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use decoder::LocalAudioStream;
use dsp::EqChain;
use std::collections::{HashMap, VecDeque};
use std::f32::consts::FRAC_PI_2;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use synth::LofiSynth;

pub const MAX_CUSTOM_AMBIENT_STREAMS: usize = 4;

#[inline]
pub fn equal_power_gains(t: f32) -> (f32, f32) {
    let angle = t.clamp(0.0, 1.0) * FRAC_PI_2;
    (angle.cos(), angle.sin())
}

pub struct AudioMeter {
    bands: [AtomicU32; 8],
}

impl AudioMeter {
    pub fn new() -> Self {
        Self {
            bands: std::array::from_fn(|_| AtomicU32::new(0.0_f32.to_bits())),
        }
    }

    pub fn store(&self, vals: [f32; 8]) {
        for (slot, val) in self.bands.iter().zip(vals.iter()) {
            slot.store(val.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        }
    }

    pub fn snapshot(&self) -> [f32; 8] {
        let mut out = [0.0_f32; 8];
        for (dst, slot) in out.iter_mut().zip(self.bands.iter()) {
            *dst = f32::from_bits(slot.load(Ordering::Relaxed));
        }
        out
    }
}

struct CustomAmbSlot {
    id: String,
    buf: Arc<Mutex<VecDeque<f32>>>,
    cur_level: f32,
    target_level: f32,
}

struct CustomAmbEntry {
    path: PathBuf,
    stream: LocalAudioStream,
    level: f32,
}

enum AudioCmd {
    SetPlaying(bool),
    SleepStop,
    SelectStation(String),
    AttachLocalBuffer(Option<Arc<Mutex<VecDeque<f32>>>>),
    SetVolume(f32),
    SetMuted(bool),
    SetSleepFade(f32),
    SetEq([f32; 5]),
    SetEqEnabled(bool),
    SetTapeCutoff(f32),
    SetAmbience(HashMap<String, f32>),
    SetKeepAmbienceWhenPaused(bool),
    SetCrossfadeSecs(f32),
    AttachCustomAmbience {
        id: String,
        buf: Arc<Mutex<VecDeque<f32>>>,
        level: f32,
    },
    SetCustomAmbienceLevel {
        id: String,
        level: f32,
    },
    RemoveCustomAmbience(String),
    ClearCustomAmbience,
    PlayChime(String),
}

struct CustomAmbInit {
    id: String,
    buf: Arc<Mutex<VecDeque<f32>>>,
    level: f32,
}

struct StreamInitState {
    playing: bool,
    station_id: String,
    local_buf: Option<Arc<Mutex<VecDeque<f32>>>>,
    volume: f32,
    muted: bool,
    sleep_fade: f32,
    eq_bands: [f32; 5],
    eq_enabled: bool,
    tape_cutoff_hz: f32,
    ambience: HashMap<String, f32>,
    keep_ambience_when_paused: bool,
    crossfade_secs: f32,
    custom_slots: Vec<CustomAmbInit>,
}

pub struct AudioEngine {
    tx: Sender<AudioCmd>,
    _stream: Option<cpal::Stream>,
    sample_rate: u32,
    playing: bool,
    station_id: String,
    local_path: Option<PathBuf>,
    local_stream: Option<LocalAudioStream>,
    outgoing_local_stream: Option<(LocalAudioStream, Instant)>,
    custom_ambience_streams: HashMap<String, CustomAmbEntry>,
    volume: f32,
    muted: bool,
    sleep_fade: f32,
    eq_bands: [f32; 5],
    eq_enabled: bool,
    tape_cutoff_hz: f32,
    ambience: HashMap<String, f32>,
    keep_ambience_when_paused: bool,
    crossfade_secs: f32,
    active_device_label: String,
    meter: Arc<AudioMeter>,
    #[allow(dead_code)]
    pub init_error: Option<String>,
}

impl AudioEngine {
    pub fn new(preferred_device: Option<&str>) -> Self {
        let meter = Arc::new(AudioMeter::new());
        let initial = StreamInitState {
            playing: false,
            station_id: "focus-zone-relax-mellow".to_string(),
            local_buf: None,
            volume: 0.72,
            muted: false,
            sleep_fade: 1.0,
            eq_bands: [0.0; 5],
            eq_enabled: true,
            tape_cutoff_hz: 18500.0,
            ambience: HashMap::new(),
            keep_ambience_when_paused: true,
            crossfade_secs: 1.4,
            custom_slots: Vec::new(),
        };

        let built = build_cpal_stream(preferred_device, Arc::clone(&meter), &initial);

        Self {
            tx: built.tx,
            _stream: built.stream,
            sample_rate: built.sample_rate,
            playing: false,
            station_id: initial.station_id,
            local_path: None,
            local_stream: None,
            outgoing_local_stream: None,
            custom_ambience_streams: HashMap::new(),
            volume: initial.volume,
            muted: initial.muted,
            sleep_fade: initial.sleep_fade,
            eq_bands: initial.eq_bands,
            eq_enabled: initial.eq_enabled,
            tape_cutoff_hz: initial.tape_cutoff_hz,
            ambience: initial.ambience,
            keep_ambience_when_paused: initial.keep_ambience_when_paused,
            crossfade_secs: initial.crossfade_secs,
            active_device_label: built.device_label,
            meter,
            init_error: built.init_error,
        }
    }

    pub fn list_output_devices() -> Vec<String> {
        let host = cpal::default_host();
        let Ok(devices) = host.output_devices() else {
            return Vec::new();
        };
        let mut names = Vec::new();
        for dev in devices {
            if let Ok(name) = dev.name() {
                if !names.contains(&name) {
                    names.push(name);
                }
            }
        }
        names
    }

    pub fn active_device_label(&self) -> &str {
        &self.active_device_label
    }

    pub fn set_output_device(&mut self, device_name: Option<&str>) -> Result<String, String> {
        // Capture current local track position before dropping old stream
        let local_pos = self
            .local_stream
            .as_ref()
            .map(|s| s.position_secs())
            .unwrap_or(0.0);

        // Drop old stream handle first so ALSA/Pulse/WASAPI frees the audio device cleanly
        self._stream = None;
        self.outgoing_local_stream = None;

        let target_rate = probe_device_sample_rate(device_name).unwrap_or(self.sample_rate);
        if let Some(path) = &self.local_path {
            match LocalAudioStream::open(path.clone(), target_rate) {
                Ok(new_stream) => {
                    if local_pos > 0.25 {
                        new_stream.seek_seconds(local_pos);
                    }
                    self.local_stream = Some(new_stream);
                }
                Err(e) => {
                    self.local_stream = None;
                    return Err(e);
                }
            }
        }

        let mut custom_slots = Vec::with_capacity(MAX_CUSTOM_AMBIENT_STREAMS);
        for (id, entry) in &mut self.custom_ambience_streams {
            if let Ok(reopened) = LocalAudioStream::open_looping(entry.path.clone(), target_rate) {
                custom_slots.push(CustomAmbInit {
                    id: id.clone(),
                    buf: reopened.buffer(),
                    level: entry.level,
                });
                entry.stream = reopened;
            }
        }

        let init = StreamInitState {
            playing: self.playing,
            station_id: self.station_id.clone(),
            local_buf: self.local_stream.as_ref().map(|s| s.buffer()),
            volume: self.volume,
            muted: self.muted,
            sleep_fade: self.sleep_fade,
            eq_bands: self.eq_bands,
            eq_enabled: self.eq_enabled,
            tape_cutoff_hz: self.tape_cutoff_hz,
            ambience: self.ambience.clone(),
            keep_ambience_when_paused: self.keep_ambience_when_paused,
            crossfade_secs: self.crossfade_secs,
            custom_slots,
        };

        let built = build_cpal_stream(device_name, Arc::clone(&self.meter), &init);
        self.tx = built.tx;
        self._stream = built.stream;
        self.sample_rate = built.sample_rate;
        self.active_device_label = built.device_label.clone();
        self.init_error = built.init_error.clone();

        if let Some(err) = built.init_error {
            Err(err)
        } else {
            Ok(built.device_label)
        }
    }

    pub fn is_playing(&self) -> bool {
        self.playing
    }

    pub fn set_playing(&mut self, playing: bool) {
        self.playing = playing;
        let _ = self.tx.send(AudioCmd::SetPlaying(playing));
    }

    pub fn toggle_play(&mut self) -> bool {
        self.set_playing(!self.playing);
        self.playing
    }

    pub fn sleep_stop(&mut self) {
        self.playing = false;
        self.sleep_fade = 1.0;
        let _ = self.tx.send(AudioCmd::SleepStop);
    }

    pub fn select_station(&mut self, station_id: &str, auto_play: bool) {
        self.station_id = station_id.to_string();
        self.local_path = None;
        if let Some(prev) = self.local_stream.take() {
            self.outgoing_local_stream = Some((prev, Instant::now()));
        }
        let _ = self
            .tx
            .send(AudioCmd::SelectStation(station_id.to_string()));
        if auto_play {
            self.set_playing(true);
        }
    }

    pub fn play_local_file(&mut self, path: PathBuf, auto_play: bool) -> Result<(), String> {
        let stream = LocalAudioStream::open(path.clone(), self.sample_rate)?;
        let buf = stream.buffer();
        if let Some(prev) = self.local_stream.take() {
            self.outgoing_local_stream = Some((prev, Instant::now()));
        }
        self.local_path = Some(path);
        self.local_stream = Some(stream);
        let _ = self.tx.send(AudioCmd::AttachLocalBuffer(Some(buf)));
        if auto_play {
            self.set_playing(true);
        }
        Ok(())
    }

    pub fn seek_local(&self, secs: f32) {
        if let Some(s) = &self.local_stream {
            s.seek_seconds(secs);
        }
    }

    pub fn local_progress(&self) -> (f32, f32) {
        if let Some(s) = &self.local_stream {
            (s.position_secs(), s.duration_secs())
        } else {
            (0.0, 0.0)
        }
    }

    pub fn local_finished(&self) -> bool {
        self.playing
            && self
                .local_stream
                .as_ref()
                .map(|s| s.is_finished())
                .unwrap_or(false)
    }

    pub fn set_volume(&mut self, v: f32) {
        self.volume = v.clamp(0.0, 1.0);
        let _ = self.tx.send(AudioCmd::SetVolume(self.volume));
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
        let _ = self.tx.send(AudioCmd::SetMuted(muted));
    }

    pub fn set_sleep_fade(&mut self, mult: f32) {
        self.sleep_fade = mult.clamp(0.0, 1.0);
        let _ = self.tx.send(AudioCmd::SetSleepFade(self.sleep_fade));
    }

    pub fn set_eq(&mut self, bands: [f32; 5]) {
        self.eq_bands = bands;
        let _ = self.tx.send(AudioCmd::SetEq(bands));
    }

    pub fn set_eq_enabled(&mut self, enabled: bool) {
        self.eq_enabled = enabled;
        let _ = self.tx.send(AudioCmd::SetEqEnabled(enabled));
    }

    pub fn set_tape_cutoff(&mut self, hz: f32) {
        self.tape_cutoff_hz = hz;
        let _ = self.tx.send(AudioCmd::SetTapeCutoff(hz));
    }

    pub fn set_ambience(&mut self, map: &HashMap<String, f32>) {
        self.ambience = map.clone();
        let _ = self.tx.send(AudioCmd::SetAmbience(map.clone()));
    }

    pub fn set_keep_ambience_when_paused(&mut self, keep: bool) {
        self.keep_ambience_when_paused = keep;
        let _ = self.tx.send(AudioCmd::SetKeepAmbienceWhenPaused(keep));
    }

    pub fn set_crossfade_secs(&mut self, secs: f32) {
        self.crossfade_secs = secs.clamp(0.0, 3.0);
        let _ = self
            .tx
            .send(AudioCmd::SetCrossfadeSecs(self.crossfade_secs));
    }

    pub fn set_custom_ambience(
        &mut self,
        id: &str,
        path: PathBuf,
        level: f32,
    ) -> Result<(), String> {
        let clamped = level.clamp(0.0, 1.0);
        if clamped <= 0.005 {
            self.custom_ambience_streams.remove(id);
            let _ = self.tx.send(AudioCmd::RemoveCustomAmbience(id.to_string()));
            return Ok(());
        }

        if let Some(entry) = self.custom_ambience_streams.get_mut(id) {
            entry.level = clamped;
            let _ = self.tx.send(AudioCmd::SetCustomAmbienceLevel {
                id: id.to_string(),
                level: clamped,
            });
            return Ok(());
        }

        if self.custom_ambience_streams.len() >= MAX_CUSTOM_AMBIENT_STREAMS {
            return Err(format!(
                "Maximum {MAX_CUSTOM_AMBIENT_STREAMS} simultaneous custom ambient loops reached"
            ));
        }

        let stream = LocalAudioStream::open_looping(path.clone(), self.sample_rate)?;
        let buf = stream.buffer();
        self.custom_ambience_streams.insert(
            id.to_string(),
            CustomAmbEntry {
                path,
                stream,
                level: clamped,
            },
        );
        let _ = self.tx.send(AudioCmd::AttachCustomAmbience {
            id: id.to_string(),
            buf,
            level: clamped,
        });
        Ok(())
    }

    pub fn clear_custom_ambience(&mut self) {
        self.custom_ambience_streams.clear();
        let _ = self.tx.send(AudioCmd::ClearCustomAmbience);
    }

    pub fn play_chime_kind(&self, kind: &str) {
        let _ = self.tx.send(AudioCmd::PlayChime(kind.to_string()));
    }

    pub fn meter_bands(&self) -> [f32; 8] {
        self.meter.snapshot()
    }

    pub fn poll_cleanup(&mut self) {
        if let Some((_, at)) = &self.outgoing_local_stream {
            if at.elapsed() > Duration::from_secs(3) {
                self.outgoing_local_stream = None;
            }
        }
    }
}

struct BuiltStream {
    tx: Sender<AudioCmd>,
    stream: Option<cpal::Stream>,
    sample_rate: u32,
    device_label: String,
    init_error: Option<String>,
}

fn find_output_device(preferred_device: Option<&str>) -> Option<(cpal::Device, String)> {
    let host = cpal::default_host();
    if let Some(target) = preferred_device {
        if let Ok(devices) = host.output_devices() {
            for dev in devices {
                if let Ok(name) = dev.name() {
                    if name == target {
                        return Some((dev, name));
                    }
                }
            }
        }
    }
    let dev = host.default_output_device()?;
    let label = dev.name().unwrap_or_else(|_| "System Default".to_string());
    Some((dev, label))
}

fn probe_device_sample_rate(preferred_device: Option<&str>) -> Option<u32> {
    let (dev, _) = find_output_device(preferred_device)?;
    let cfg = dev.default_output_config().ok()?;
    Some(cfg.sample_rate().0)
}

fn build_cpal_stream(
    preferred_device: Option<&str>,
    meter: Arc<AudioMeter>,
    initial: &StreamInitState,
) -> BuiltStream {
    let (tx, rx) = mpsc::channel::<AudioCmd>();
    let Some((device, device_label)) = find_output_device(preferred_device) else {
        return BuiltStream {
            tx,
            stream: None,
            sample_rate: 44_100,
            device_label: "No Output Device".to_string(),
            init_error: Some("No default audio output device found".to_string()),
        };
    };

    let config = match device.default_output_config() {
        Ok(c) => c,
        Err(e) => {
            return BuiltStream {
                tx,
                stream: None,
                sample_rate: 44_100,
                device_label,
                init_error: Some(format!("Audio config error: {e}")),
            };
        }
    };

    let sample_rate = config.sample_rate().0;
    let sr_f = sample_rate.max(8_000) as f32;
    let channels = config.channels() as usize;

    let mut synth = LofiSynth::new(sr_f);
    synth.select_station(&initial.station_id);
    let mut chime_synth = LofiSynth::new(sr_f);
    let mut ambience = AmbientMixer::new(sr_f);
    ambience.set_map(&initial.ambience);

    let mut eq = EqChain::new(sr_f);
    eq.set_eq(initial.eq_bands);
    eq.set_enabled(initial.eq_enabled);
    eq.set_tape_cutoff(initial.tape_cutoff_hz);

    let mut is_playing = initial.playing;
    let mut sleep_stopped = false;
    let mut keep_ambience_when_paused = initial.keep_ambience_when_paused;
    let mut volume = initial.volume;
    let mut muted = initial.muted;
    let mut sleep_fade = initial.sleep_fade;
    let mut local_buf = initial.local_buf.clone();
    let mut smoothed_gain = if initial.muted {
        0.0
    } else {
        initial.volume * initial.sleep_fade
    };
    let mut music_gain = if initial.playing { 1.0_f32 } else { 0.0_f32 };
    let mut amb_master_gain = if initial.playing || initial.keep_ambience_when_paused {
        1.0_f32
    } else {
        0.0_f32
    };

    let mut crossfade_secs = initial.crossfade_secs;
    let mut outgoing_synth: Option<LofiSynth> = None;
    let mut outgoing_local: Option<Arc<Mutex<VecDeque<f32>>>> = None;
    let mut xfade_pos = 0.0_f32;
    let mut xfade_dur = 0.0_f32;

    let mut custom_slots: Vec<CustomAmbSlot> = Vec::with_capacity(MAX_CUSTOM_AMBIENT_STREAMS);
    for slot in &initial.custom_slots {
        custom_slots.push(CustomAmbSlot {
            id: slot.id.clone(),
            buf: Arc::clone(&slot.buf),
            cur_level: slot.level,
            target_level: slot.level,
        });
    }

    let mut lp_bank = [0.0_f32; 8];
    let mut env_bank = [0.0_f32; 8];
    const BAND_ALPHAS: [f32; 8] = [0.008, 0.018, 0.04, 0.085, 0.17, 0.34, 0.62, 0.92];
    const BAND_GAINS: [f32; 8] = [5.5, 7.0, 8.5, 10.5, 13.0, 16.0, 20.0, 26.0];
    let music_ramp_step = 1.0 / (0.08 * sr_f);
    let amb_ramp_step = 1.0 / (0.15 * sr_f);
    let custom_glide = (1.0 / (0.25 * sr_f)).min(1.0);
    let dt_sec = 1.0 / sr_f;

    let err_fn = |err| eprintln!("Audio stream error: {err}");

    let stream = device.build_output_stream(
        &config.into(),
        move |data: &mut [f32], _| {
            while let Ok(cmd) = rx.try_recv() {
                match cmd {
                    AudioCmd::SetPlaying(p) => {
                        is_playing = p;
                        if p {
                            sleep_stopped = false;
                        }
                    }
                    AudioCmd::SleepStop => {
                        is_playing = false;
                        sleep_stopped = true;
                        sleep_fade = 1.0;
                    }
                    AudioCmd::SelectStation(id) => {
                        if crossfade_secs > 0.05 && is_playing && music_gain > 0.05 {
                            if let Some(prev_buf) = local_buf.take() {
                                outgoing_local = Some(prev_buf);
                                outgoing_synth = None;
                            } else {
                                outgoing_synth = Some(synth.clone());
                                outgoing_local = None;
                            }
                            xfade_pos = 0.0;
                            xfade_dur = crossfade_secs;
                        } else {
                            local_buf = None;
                            outgoing_synth = None;
                            outgoing_local = None;
                            xfade_dur = 0.0;
                        }
                        synth.select_station(&id);
                    }
                    AudioCmd::AttachLocalBuffer(new_opt) => {
                        if let Some(new_buf) = new_opt {
                            if crossfade_secs > 0.05 && is_playing && music_gain > 0.05 {
                                if let Some(prev_buf) = local_buf.take() {
                                    outgoing_local = Some(prev_buf);
                                    outgoing_synth = None;
                                } else {
                                    outgoing_synth = Some(synth.clone());
                                    outgoing_local = None;
                                }
                                xfade_pos = 0.0;
                                xfade_dur = crossfade_secs;
                            } else {
                                outgoing_synth = None;
                                outgoing_local = None;
                                xfade_dur = 0.0;
                            }
                            local_buf = Some(new_buf);
                        } else {
                            local_buf = None;
                        }
                    }
                    AudioCmd::SetVolume(v) => volume = v.clamp(0.0, 1.0),
                    AudioCmd::SetMuted(m) => muted = m,
                    AudioCmd::SetSleepFade(f) => sleep_fade = f.clamp(0.0, 1.0),
                    AudioCmd::SetEq(b) => eq.set_eq(b),
                    AudioCmd::SetEqEnabled(on) => eq.set_enabled(on),
                    AudioCmd::SetTapeCutoff(hz) => eq.set_tape_cutoff(hz),
                    AudioCmd::SetAmbience(map) => {
                        sleep_stopped = false;
                        ambience.set_map(&map);
                    }
                    AudioCmd::SetKeepAmbienceWhenPaused(keep) => keep_ambience_when_paused = keep,
                    AudioCmd::SetCrossfadeSecs(s) => crossfade_secs = s.clamp(0.0, 3.0),
                    AudioCmd::AttachCustomAmbience { id, buf, level } => {
                        sleep_stopped = false;
                        if let Some(slot) = custom_slots.iter_mut().find(|s| s.id == id) {
                            slot.buf = buf;
                            slot.target_level = level;
                        } else if custom_slots.len() < MAX_CUSTOM_AMBIENT_STREAMS {
                            custom_slots.push(CustomAmbSlot {
                                id,
                                buf,
                                cur_level: 0.0,
                                target_level: level,
                            });
                        }
                    }
                    AudioCmd::SetCustomAmbienceLevel { id, level } => {
                        sleep_stopped = false;
                        if let Some(slot) = custom_slots.iter_mut().find(|s| s.id == id) {
                            slot.target_level = level;
                        }
                    }
                    AudioCmd::RemoveCustomAmbience(id) => {
                        custom_slots.retain(|s| s.id != id);
                    }
                    AudioCmd::ClearCustomAmbience => {
                        custom_slots.clear();
                    }
                    AudioCmd::PlayChime(kind) => chime_synth.trigger_chime_kind(&kind),
                }
            }

            let target_gain = if muted { 0.0 } else { volume * sleep_fade };
            let target_music = if is_playing { 1.0_f32 } else { 0.0_f32 };
            let target_amb = if !sleep_stopped && (is_playing || keep_ambience_when_paused) {
                1.0_f32
            } else {
                0.0_f32
            };

            let use_local = local_buf.is_some();
            let mut local_guard = if use_local && (is_playing || music_gain > 0.001) {
                local_buf.as_ref().and_then(|b| b.try_lock().ok())
            } else {
                None
            };
            let mut out_local_guard = if xfade_dur > 0.0 {
                outgoing_local.as_ref().and_then(|b| b.try_lock().ok())
            } else {
                None
            };
            let mut clear_outgoing = false;

            let mut any_custom_active = false;
            for slot in &custom_slots {
                if slot.cur_level > 0.002 || slot.target_level > 0.002 {
                    any_custom_active = true;
                    break;
                }
            }
            let any_amb_audible = ambience.any_active() || any_custom_active;

            for frame in data.chunks_mut(channels.max(1)) {
                smoothed_gain += (target_gain - smoothed_gain) * 0.004;

                if music_gain < target_music {
                    music_gain = (music_gain + music_ramp_step).min(target_music);
                } else if music_gain > target_music {
                    music_gain = (music_gain - music_ramp_step).max(target_music);
                }

                if amb_master_gain < target_amb {
                    amb_master_gain = (amb_master_gain + amb_ramp_step).min(target_amb);
                } else if amb_master_gain > target_amb {
                    amb_master_gain = (amb_master_gain - amb_ramp_step).max(target_amb);
                }

                let (mut ml, mut mr) = if music_gain > 0.0005 {
                    if use_local {
                        if let Some(ref mut q) = local_guard {
                            let l = q.pop_front().unwrap_or(0.0);
                            let r = q.pop_front().unwrap_or(l);
                            (l, r)
                        } else {
                            (0.0, 0.0)
                        }
                    } else {
                        synth.next_sample(is_playing)
                    }
                } else {
                    (0.0, 0.0)
                };

                if xfade_dur > 0.0 && music_gain > 0.0005 {
                    let t = (xfade_pos / xfade_dur).clamp(0.0, 1.0);
                    let (out_w, in_w) = equal_power_gains(t);
                    let (ol, or) = if let Some(ref mut q) = out_local_guard {
                        let l = q.pop_front().unwrap_or(0.0);
                        let r = q.pop_front().unwrap_or(l);
                        (l, r)
                    } else if let Some(ref mut os) = outgoing_synth {
                        os.next_sample(true)
                    } else {
                        (0.0, 0.0)
                    };
                    ml = ml * in_w + ol * out_w;
                    mr = mr * in_w + or * out_w;
                    xfade_pos += dt_sec;
                    if xfade_pos >= xfade_dur {
                        xfade_dur = 0.0;
                        clear_outgoing = true;
                    }
                }

                // Always render Focus chimes cleanly even when music is paused
                let (cl, cr) = chime_synth.next_sample(false);
                let (eq_l, eq_r) = eq.process(ml * music_gain + cl, mr * music_gain + cr);

                let (mut amb_l, mut amb_r) = if amb_master_gain > 0.0005 {
                    ambience.next_sample()
                } else {
                    (0.0, 0.0)
                };

                if amb_master_gain > 0.0005 && !custom_slots.is_empty() {
                    for slot in &mut custom_slots {
                        slot.cur_level += (slot.target_level - slot.cur_level) * custom_glide;
                        if slot.cur_level > 0.002 {
                            if let Ok(mut q) = slot.buf.try_lock() {
                                let l = q.pop_front().unwrap_or(0.0);
                                let r = q.pop_front().unwrap_or(l);
                                amb_l += l * slot.cur_level * 0.72;
                                amb_r += r * slot.cur_level * 0.72;
                            }
                        }
                    }
                }

                let out_l = ((eq_l + amb_l * amb_master_gain) * smoothed_gain).clamp(-1.0, 1.0);
                let out_r = ((eq_r + amb_r * amb_master_gain) * smoothed_gain).clamp(-1.0, 1.0);
                let mono = (out_l + out_r) * 0.5;

                let mut prev_lp = 0.0_f32;
                for i in 0..8 {
                    lp_bank[i] += BAND_ALPHAS[i] * (mono - lp_bank[i]);
                    let bp = if i == 0 {
                        lp_bank[0]
                    } else {
                        lp_bank[i] - prev_lp
                    };
                    prev_lp = lp_bank[i];
                    let mag = (bp.abs() * BAND_GAINS[i]).min(1.0).sqrt();
                    let rate = if mag > env_bank[i] { 0.015 } else { 0.00045 };
                    env_bank[i] += (mag - env_bank[i]) * rate;
                }

                if frame.len() >= 2 {
                    frame[0] = out_l;
                    frame[1] = out_r;
                    for extra in &mut frame[2..] {
                        *extra = mono;
                    }
                } else if let Some(s) = frame.first_mut() {
                    *s = mono;
                }
            }

            drop(out_local_guard);
            if clear_outgoing {
                outgoing_local = None;
                outgoing_synth = None;
            }

            let meter_active =
                !muted && (music_gain > 0.01 || (amb_master_gain > 0.01 && any_amb_audible));
            if meter_active {
                meter.store(env_bank);
            } else {
                meter.store([0.0; 8]);
            }
        },
        err_fn,
        None,
    );

    match stream {
        Ok(s) => {
            let _ = s.play();
            BuiltStream {
                tx,
                stream: Some(s),
                sample_rate,
                device_label,
                init_error: None,
            }
        }
        Err(e) => BuiltStream {
            tx,
            stream: None,
            sample_rate,
            device_label,
            init_error: Some(format!("Failed building audio output stream: {e}")),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_meter_updates_lock_free() {
        let meter = AudioMeter::new();
        meter.store([0.1, 0.25, 0.5, 0.9, 1.4, -0.2, 0.6, 0.0]);
        let snap = meter.snapshot();
        assert!((snap[0] - 0.1).abs() < 1e-6);
        assert!((snap[3] - 0.9).abs() < 1e-6);
        assert_eq!(snap[4], 1.0);
        assert_eq!(snap[5], 0.0);
    }

    #[test]
    fn equal_power_crossfade_weights_preserve_energy() {
        for i in 0..=10 {
            let t = i as f32 / 10.0;
            let (out_w, in_w) = equal_power_gains(t);
            let power = out_w * out_w + in_w * in_w;
            assert!((power - 1.0).abs() < 1e-5, "power={power} at t={t}");
        }
        assert!((equal_power_gains(0.0).0 - 1.0).abs() < 1e-6);
        assert!((equal_power_gains(1.0).1 - 1.0).abs() < 1e-6);
    }
}
