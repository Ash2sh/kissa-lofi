# Kissa — Credits, Licenses & Media Attributions

Kissa is built with verified public-domain (`CC0 1.0`) audio and open-licensed fonts so you can study, work, stream, or redistribute offline without copyright headaches.

---

## Bundled Music — Starter Pack (`assets/music/starter/`)

Loudness-normalized to `-16 LUFS` and encoded as VBR Ogg Vorbis (`44.1 kHz` stereo) via [`scripts/fetch-starter-pack.py`](scripts/fetch-starter-pack.py).

| Station / Mood | Track | Artist | License | Source |
| :--- | :--- | :--- | :---: | :--- |
| **CHILLING** · Focus Zone | *Calm Currents* | **HoliznaCC0** | [CC0 1.0 Universal](https://creativecommons.org/publicdomain/zero/1.0/) | [Free Music Archive](https://freemusicarchive.org/music/holiznacc0/public-domain-lofi/calm-currents-lofi-relax-calm) |
| **FOCUSING** · Midnight Study | *Theta Frequency* | **HoliznaCC0** | [CC0 1.0 Universal](https://creativecommons.org/publicdomain/zero/1.0/) | [Free Music Archive](https://freemusicarchive.org/music/holiznacc0/public-domain-lofi/theta-frequency-lofi-chill-calm) |
| **DRIFTING** · Tokyo Afterhours | *Peaceful Drift* | **HoliznaCC0** | [CC0 1.0 Universal](https://creativecommons.org/publicdomain/zero/1.0/) | [Free Music Archive](https://freemusicarchive.org/music/holiznacc0/public-domain-lofi/peaceful-drift-lofi-nostalgic-calm) |
| **UNWINDING** · Sleepy Sunset | *Tokyo Sunset* | **HoliznaCC0** | [CC0 1.0 Universal](https://creativecommons.org/publicdomain/zero/1.0/) | [Free Music Archive](https://freemusicarchive.org/music/holiznacc0/public-domain-lofi/tokyo-sunset-lofi-peaceful-soft) |

---

## Optional Downloadable Expansion Packs (**Music → Music Packs**)

Expansion packs download on demand into your local app data directory (`dirs::data_dir()/kissa/packs/`):

### 1. *HoliznaCC0 · Night & Rain Vol. 1* (`holizna-lofi-vol1`)

| Mood | Track | Artist | License | Source |
| :--- | :--- | :--- | :---: | :--- |
| **CHILLING** | *One Night In France* | **HoliznaCC0** | CC0 1.0 Universal | [Free Music Archive](https://freemusicarchive.org/music/holiznacc0/public-domain-lofi/one-night-in-france-lofi-nostalgic-chill) |
| **FOCUSING** | *Still Life* | **HoliznaCC0** | CC0 1.0 Universal | [Free Music Archive](https://freemusicarchive.org/music/holiznacc0/public-domain-lofi/still-life-lofi-chill-nostalgic) |
| **DRIFTING** | *Ocean Memory* | **HoliznaCC0** | CC0 1.0 Universal | [Free Music Archive](https://freemusicarchive.org/music/holiznacc0/ocean-memory-lo-fi-chill/ocean-memory) |
| **UNWINDING** | *Down Time* | **HoliznaCC0** | CC0 1.0 Universal | [Free Music Archive](https://freemusicarchive.org/music/holiznacc0/public-domain-lofi/down-time-lofi-peaceful-mp3) |

### 2. *Community CC0 · Late Study Mix* (`community-cc0-chill`)

| Mood | Track | Artist | License | Source |
| :--- | :--- | :--- | :---: | :--- |
| **CHILLING** | *Chill Lofi* | **omfgdude** | CC0 1.0 Universal | [OpenGameArt](https://opengameart.org/content/chill-lofi-inspired) |
| **FOCUSING** | *Happy Lofi Day* | **Tarush Singhal** | CC0 1.0 Universal | [OpenGameArt](https://opengameart.org/content/happy-lofi-day) |
| **DRIFTING** | *Japanese Lofi Hip-Hop* | **pickentcode** | CC0 1.0 Universal | [OpenGameArt](https://opengameart.org/content/japanese-lofi-hiphop-track) |
| **UNWINDING** | *When Time Called Me Darling* | **HoliznaCC0** | CC0 1.0 Universal | [Free Music Archive](https://freemusicarchive.org/music/holiznacc0/public-domain-lofi/when-time-called-me-darling-lofi-relaxing-chill) |

---

## Procedural Fallback Audio

When **Synth Mode** is enabled (or if curated pack files are absent), Kissa synthesizes chord progressions, tape hiss/crackle, rain, fireplace, wind, café chatter, ocean waves, and completion chimes purely in Rust.

---

## Fonts & Inspirations

- **Plus Jakarta Sans** & **JetBrains Mono** — bundled under the SIL Open Font License 1.1 ([`assets/fonts/OFL.txt`](assets/fonts/OFL.txt)).
- Visually and conceptually inspired by **[LofiCafe](https://lofi.cafe/)**, **[Melofi](https://www.melofi.app/)**, and **[LofiRadio24](https://lofiradio24.com/)**.
- Kissa source code is licensed under the **[MIT License](LICENSE)**.
