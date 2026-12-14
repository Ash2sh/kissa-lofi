<div align="center">

<img src="assets/kissa-icon.png" width="120" height="120" alt="Kissa App Icon" />

# Kissa

### Your quiet, offline lofi café for studying, working, and unwinding.

*Warm beats, rain & fireplace soundscapes, cozy animated rooms or your own wallpapers, and built-in focus & sleep timers — free, private, and 100% offline.*

[![CI](https://github.com/Ash2sh/kissa-lofi/actions/workflows/ci.yml/badge.svg)](https://github.com/Ash2sh/kissa-lofi/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/tag/Ash2sh/kissa-lofi?label=beta&color=7c3aed&style=flat)](https://github.com/Ash2sh/kissa-lofi/tags)
[![License: MIT](https://img.shields.io/badge/license-MIT-22c55e?style=flat)](LICENSE)
[![Platforms](https://img.shields.io/badge/platforms-Windows%20%C2%B7%20macOS%20%C2%B7%20Linux-f4a950?style=flat)](#getting-started)

[What You Can Do](#what-you-can-do) ·
[Use Your Own Files](#use-your-own-files) ·
[Getting Started](#getting-started) ·
[Shortcuts](#keyboard-shortcuts) ·
[Roadmap](#roadmap) ·
[For Developers](#for-developers--technical-details)

<br />

<img src="assets/preview.png" alt="Kissa desktop app showing the Rainy Window Cat scene, ambient perimeter HUD, vinyl Now Playing overlay, and floating capsule dock with live audio spectrum" width="900" />

</div>

---

## What is Kissa?

Named after Japan's cozy, dimly lit listening cafés (*jazz kissa*), **Kissa** gives you a calm desktop space for studying, deep work, reading, or drifting off to sleep — inspired by [LofiCafe](https://lofi.cafe/).

There are no distracting browser tabs, no accounts, no ads, and no internet connection required. Kissa opens straight into a warm animated room, stays light on your computer, and gently fades its buttons out of sight whenever your mouse rests so only the atmosphere remains.

---

## What You Can Do

- **Cozy Illustrated Rooms & Video Scene Packs** — Relax inside 4 warm illustrated `.webp` rooms (*Rainy Window Cat*, *Neon Rain Skyline*, *Midnight Starlight*, *Warm Study Dusk*) with gentle living camera motion and real-time rain, snow, warm tint, dimmer, and CRT overlays — or download 1-click CC0/CC-BY looping **Scene Packs** or drop in your own photos and videos. Toggle **Vector Mode** anytime, press `V` to cycle rooms, `H` for **Cinema Mode** (hide all controls), or `L` for **Low-Power Mode**.
- **Instant Offline Music + Your Own Library** — Start listening right away with 4 mood stations (*Chilling*, *Focusing*, *Drifting*, *Unwinding*) stocked with curated CC0 lofi tracks (plus optional 1-click CC0 **Music Packs** and an **Offline Synth Mode** toggle), or add your own `.mp3`, `.flac`, `.wav`, `.ogg`, `.m4a`, and `.aac` folders with shuffle, repeat, live audio bars on the volume slider, and smooth 1–2 second **crossfades** between songs, stations, and scenes.
- **Mix Your Own Background Sounds** — Blend 8 cozy ambient layers (*Rain*, *Vinyl Crackle*, *Fireplace*, *Thunder*, *Night Wind*, *Café*, *Forest*, *Ocean*) alongside 5 one-click presets and up to 4 of your own local sound loops. Turn on **"Keep playing when music is paused"** whenever you only want rain or fireplace audio while reading.
- **Warm EQ & Speaker Picker** — Shape the tone with a 5-band equalizer, descriptive presets, and a warm tape smoothness slider. Switch between headphones and speakers live from the top-right `≡` menu or by right-clicking the speaker icon on the bottom bar.
- **Focus & Sleep Timers** — Stay in flow with a circular Pomodoro timer, 3 gentle completion chimes (*Bell*, *Singing Bowl*, *Soft Rhodes*), a draggable mini focus pill, and a simple session checklist. Ready to wind down? Pick a Sleep preset (*Nap 15m*..*Cycle 90m*) for a smooth 30-second fade-out that quietly stops both music and ambience when time is up.
- **Save & Share Favorite Vibes** — Save any combination of room, music, soundscape, and EQ as a one-click **Scene**, and share presets with friends offline using compact `lofi-scene-v1:...` codes. Everything stays strictly on your computer — zero logins, zero tracking.

---

## Use Your Own Files

Once Kissa is open, just **drag and drop files onto the window**:

- **Music** (`.mp3`, `.flac`, `.wav`, `.ogg`, `.m4a`, `.aac`) — adds to your local library and plays right away.
- **Photos & Looping Videos** (`.jpg`, `.png`, `.webp`, `.gif`, `.mp4`, `.webm`, `.mov`, `.mkv`) — sets directly as your room background.
- **Custom Ambient Loops** — open **Sounds → Local Ambient Loops** (`+ Files` or `+ Folder`) to layer up to 4 personal rain, café, or nature recordings.

> **Video wallpaper note:** Built-in scenes, photo/GIF wallpapers, and all music and ambient audio work right out of the box. For looping `.mp4` / `.webm` / `.mov` / `.mkv` video backgrounds, Kissa uses [FFmpeg](https://ffmpeg.org/) if installed on your computer.

---

## Getting Started

> **Beta:** One-click installers for Windows, macOS, and Linux are coming on the Roadmap. Until the first packaged release is ready, you can run Kissa locally in three commands using the free [Rust installer](https://rustup.rs/).

```bash
git clone https://github.com/Ash2sh/kissa-lofi.git
cd kissa-lofi
cargo run --release
```

<details>
<summary><strong>Linux (Ubuntu / Debian) one-time setup</strong></summary>

Install audio and windowing development libraries before building:

```bash
sudo apt-get update
sudo apt-get install -y libasound2-dev libgtk-3-dev libxkbcommon-dev libwayland-dev libxcb-shape0-dev libxcb-xfixes0-dev
```

</details>

---

## Keyboard Shortcuts

Every control fits cleanly into the compact bottom bar and responds to the keyboard (shortcuts pause automatically while typing in text fields):

| Key | Action | Key | Action |
| :---: | :--- | :---: | :--- |
| `Space` | Play / Pause | `1` – `5` | `EQ`, `Music`, `Visuals`, `Sounds`, `Scenes` |
| `M` | Mute / Unmute All *(Right-click speaker: Output Device)* | `6` – `0` | `History`, `Share`, `Keys`, `Focus`, `Sleep` |
| `↑` / `↓` | Volume Up / Down | `G` | Open **Plugin Manager** |
| `N` / `P` · `←` / `→` | Next / Previous Track or Station | `H` | **Cinema Mode** (Hide / Show Controls) |
| `V` | Cycle Visual Room | `L` | Toggle **Low-Power Mode** |
| `F` | Toggle Fullscreen | `?` / `Esc` | Shortcuts / Close Panel or Exit Cinema |

---

## Roadmap

### Already Shipped
- [x] Fast native desktop UI & real-time audio engine with offline music & 8 ambient layers
- [x] 4 animated rooms + local photo & looping video wallpaper support
- [x] Warm Jazz Kissa redesign (quiet perimeter HUD, compact bottom dock, live audio spectrum, snow & CRT effects)
- [x] Audio Experience Pack (ambience while paused, smooth crossfades, custom local sound loops, live output device switcher)
- [x] Pure-vector Kissa app icon redesign (`assets/icons/kissa.svg`, `assets/kissa-icon.png`, Windows `.ico`, macOS `.icns`, Linux `hicolor` + `.desktop`)
- [x] Everyday-user-first `README.md` redesign with technical documentation organized below
- [x] Curated CC0 1.0 lofi Starter Pack (`assets/music/starter/`) + 1-click downloadable Music Packs (`CREDITS.md`, keeping offline synth fallback)
- [x] Illustrated `1280×720` `.webp` default rooms (`assets/visuals/rooms/`) + 1-click downloadable CC0/CC-BY Video Scene Packs (`Visuals → Scene Packs`)
- [x] First-run Welcome Vibe Picker with 4 illustrated room + CC0 soundtrack presets and live room preview (re-open anytime from `≡` Menu)

### Coming Next

**Music, Rooms & Everyday Polish**
- [ ] Optional automatic time-of-day room shifts (e.g., warm dusk → late-night skyline)
- [ ] Real-world CC0 ambient soundscape packs (1-click downloadable rain, café murmur, hearth & nature loops)

**Library & Focus**
- [ ] Local playlists, favorites, `.m3u` support, and optional live internet radio streams (Icecast / HTTP)
- [ ] Embedded album art & track metadata (ID3 / Vorbis) for local music libraries
- [ ] Local private Focus stats & gentle daily streak (stored on disk, zero accounts)

**OS Integration, Installers & Plugins**
- [ ] System tray icon & OS media key integration (Windows SMTC, Linux MPRIS, macOS Now Playing)
- [ ] Pre-built cross-platform installers (Windows, macOS, Linux) via GitHub Actions with zero-setup bundled FFmpeg for video loops
- [ ] Custom Wasm visual shader & ambient generator plugin hooks
- [ ] *(Later)* Always-on-top compact Mini-Player mode

---

## For Developers & Technical Details

[![Built with Rust](https://img.shields.io/badge/built%20with-100%25%20Rust-f97316?style=flat&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![WebAssembly Plugins](https://img.shields.io/badge/plugins-WebAssembly-654FF0?style=flat&logo=webassembly&logoColor=white)](plugins/README.md)

### Architecture & Core Stack

Kissa is built as a single **100% Pure Rust (`edition = "2021"`)** desktop crate with zero Electron, zero WebView2, zero Chromium, and zero Node.js:

| Subsystem | Crate / Tech | Role |
| :--- | :--- | :--- |
| **Native UI & GPU SceneFX** | `eframe` / `egui` `0.31` (`glow` OpenGL, Wayland & X11) | Frameless-friendly glass HUD, `Painter` scenes, pre-allocated particles & CRT scanlines |
| **Audio Output & DSP** | `cpal` `0.15` + custom stereo 5-band biquad EQ & tape LPF | Real-time lock-free 8-band `AudioMeter`, equal-power crossfades, live device hot-rebuild |
| **Local Media Decoding** | `symphonia` `0.5` (`mp3`, `flac`, `wav`, `ogg`, `aac`, `mp4`) | Bounded streaming ring buffers (`<= 1 MB` RAM) + up to 4 looping custom ambient decoders |
| **Video Wallpapers** | `image` `0.25` + optional `ffmpeg` / `ffprobe` pipe | Single reused `<= 960×540` RGBA frame buffer streamed into one GPU texture in place |
| **Plugin Sandbox** | `wasmi` `0.40` + `wat` `1` | Safe WebAssembly Plugin ABI v1 runtime with starter Tape Lab DSP module |
| **Local Storage & UX** | `dirs`, `rfd`, `walkdir`, `arboard`, `chrono`, `serde` | Persistent `config.json`, `scenes.json`, `history.json` in `dirs::data_dir()/kissa` |

**Core design invariants:** adaptive FPS caps (`15 / 30 / 60 FPS`), minimized-window throttling, bounded ring buffers, and zero heavy per-frame or `cpal` audio-callback heap allocations.

### Resource & Memory Profile

Measured natively on **Windows x64** (`cargo build --release` with LTO + stripped binary):

- **Idle (animated GPU canvas scene):** `102.2 MB` RAM working set *(1 process)*
- **Active media (`854×480` H.264 video loop + local MP3 + Rain ambience + Wasm Tape Lab DSP):** `140.9 MB` RAM working set *(3 processes)*
- **Standalone binary size:** `6.96 MB` on Windows *(zero external WebView or browser runtime required; ~`11 MB` release ELF on Linux)*

<details>
<summary><strong>Historical benchmark: earlier WebView2 prototype (v0.1) vs Pure Rust (v0.2)</strong></summary>

Measured over a 23-second steady-state playback window streaming an `854×480` H.264 video wallpaper + local MP3 + Rain ambience + Wasm Tape Lab DSP:

| Workload | Earlier WebView2 Prototype (`v0.1`) | Pure-Rust Native (`v0.2`) | Delta |
| :--- | :---: | :---: | :---: |
| **Idle (Canvas Scene — RAM Working Set)** | `409.1 MB` *(7 procs)* | **`102.2 MB`** *(1 proc)* | **-75.0%** |
| **Video + Music + Rain (RAM Working Set)** | `519.2 MB` *(8 procs)* | **`140.9 MB`** *(3 procs)* | **-72.9%** |
| **Video + Music + Rain (Steady Private)** | `300.4 MB` *(8 procs)* | **`166.8 MB`** *(3 procs)* | **-44.5%** |
| **Video Decode Init Peak (Private)** | `460.9 MB` | **`167.1 MB`** | **-63.7%** |
| **Standalone Binary Size** | `5.29 MB` *(+ ~150 MB WebView2)* | **`6.96 MB`** *(self-contained)* | **No runtime** |

</details>

### WebAssembly Plugins (ABI v1)

Kissa's bottom dock is driven dynamically from a unified `LofiPlugin` trait: all 10 built-in modules (`EQ` through `Sleep`) and external `.wasm` / `.wat` plugins share the same registration contract.

- Press **`G`** (or open **Plugin Manager** from `≡` or `•••`) to toggle dock module visibility or load `.wasm` / `.wat` files.
- Drop any `.wasm` / `.wat` file onto the Kissa window to install and enable it live.
- See **[`plugins/README.md`](plugins/README.md)** for the WebAssembly Plugin ABI v1 spec and inspect **[`plugins/rainy-lo-fi-warmth.wat`](plugins/rainy-lo-fi-warmth.wat)** for a working example.

### Build, Test & Icon Packaging

```bash
cargo fmt --all -- --check
cargo clippy --all-targets
cargo test --verbose
cargo build --release
```

App icons are generated reproducibly from the single pure-vector source [`assets/icons/kissa.svg`](assets/icons/kissa.svg) via [`scripts/generate-icons.py`](scripts/generate-icons.py):
- **Windows:** [`assets/icons/kissa.ico`](assets/icons/kissa.ico) embedded into the executable via [`build.rs`](build.rs) (`winresource`)
- **macOS:** [`assets/icons/kissa.icns`](assets/icons/kissa.icns) (`icp4`–`ic10` Retina chunks up to `1024px`)
- **Linux:** `assets/icons/hicolor/` (`16`–`512px`) + [`assets/linux/kissa.desktop`](assets/linux/kissa.desktop) (`app_id` / `StartupWMClass = "kissa"`)

### Contributing, Credits & License

- Read **[CONTRIBUTING.md](CONTRIBUTING.md)** and **[AGENTS.md](AGENTS.md)** before opening PRs.
- See **[CREDITS.md](CREDITS.md)** for music track licenses (`CC0 1.0`), font attributions, and inspirations.
- Report bugs or suggest ideas via **[GitHub Issues](https://github.com/Ash2sh/kissa-lofi/issues/new/choose)**.
- Community participation follows our **[Code of Conduct](CODE_OF_CONDUCT.md)**.
- Conceptually and visually inspired by **[LofiCafe](https://lofi.cafe/)**, **[Melofi](https://www.melofi.app/)**, and **[LofiRadio24](https://lofiradio24.com/)**.
- Bundles SIL Open Font License fonts (**Plus Jakarta Sans** & **JetBrains Mono** — [`assets/fonts/OFL.txt`](assets/fonts/OFL.txt)).
- Released under the **[MIT License](LICENSE)**.
