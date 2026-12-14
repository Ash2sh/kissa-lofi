#!/usr/bin/env python3
"""Fetch, loudness-normalize (-16 LUFS), and encode Kissa's CC0 Starter Pack into assets/music/starter/."""

from __future__ import annotations

import json
import subprocess
import tempfile
import urllib.request
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
OUT_DIR = REPO_ROOT / "assets/music/starter"

STARTER_TRACKS = [
    {
        "id": "starter-chilling-calm-currents",
        "title": "Calm Currents",
        "artist": "HoliznaCC0",
        "stationId": "focus-zone-relax-mellow",
        "mood": "CHILLING",
        "file": "chilling_calm_currents.ogg",
        "license": "CC0 1.0",
        "sourceUrl": "https://freemusicarchive.org/music/holiznacc0/public-domain-lofi/calm-currents-lofi-relax-calm",
        "streamUrl": "https://freemusicarchive.org/track/calm-currents-lofi-relax-calm/stream/",
        "bpmHint": 74,
    },
    {
        "id": "starter-focusing-theta-frequency",
        "title": "Theta Frequency",
        "artist": "HoliznaCC0",
        "stationId": "midnight-study-rhodes",
        "mood": "FOCUSING",
        "file": "focusing_theta_frequency.ogg",
        "license": "CC0 1.0",
        "sourceUrl": "https://freemusicarchive.org/music/holiznacc0/public-domain-lofi/theta-frequency-lofi-chill-calm",
        "streamUrl": "https://freemusicarchive.org/track/theta-frequency-lofi-chill-calm/stream/",
        "bpmHint": 78,
    },
    {
        "id": "starter-drifting-peaceful-drift",
        "title": "Peaceful Drift",
        "artist": "HoliznaCC0",
        "stationId": "tokyo-afterhours-dub",
        "mood": "DRIFTING",
        "file": "drifting_peaceful_drift.ogg",
        "license": "CC0 1.0",
        "sourceUrl": "https://freemusicarchive.org/music/holiznacc0/public-domain-lofi/peaceful-drift-lofi-nostalgic-calm",
        "streamUrl": "https://freemusicarchive.org/track/peaceful-drift-lofi-nostalgic-calm/stream/",
        "bpmHint": 70,
    },
    {
        "id": "starter-unwinding-tokyo-sunset",
        "title": "Tokyo Sunset",
        "artist": "HoliznaCC0",
        "stationId": "sleepy-sunset-tape",
        "mood": "UNWINDING",
        "file": "unwinding_tokyo_sunset.ogg",
        "license": "CC0 1.0",
        "sourceUrl": "https://freemusicarchive.org/music/holiznacc0/public-domain-lofi/tokyo-sunset-lofi-peaceful-soft",
        "streamUrl": "https://freemusicarchive.org/track/tokyo-sunset-lofi-peaceful-soft/stream/",
        "bpmHint": 64,
    },
]


def download_file(url: str, dest: Path) -> None:
    req = urllib.request.Request(url, headers={"User-Agent": "Kissa-Lofi/0.3 (CC0 Pack Builder)"})
    with urllib.request.urlopen(req, timeout=45) as resp:
        dest.write_bytes(resp.read())


def probe_duration_secs(path: Path) -> float:
    out = subprocess.check_output(
        [
            "ffprobe",
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "default=noprint_wrappers=1:nokey=1",
            str(path),
        ],
        text=True,
    )
    return round(float(out.strip()), 2)


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    manifest_tracks = []

    with tempfile.TemporaryDirectory() as tmp_str:
        tmp_dir = Path(tmp_str)
        for item in STARTER_TRACKS:
            raw_mp3 = tmp_dir / f"{item['id']}.mp3"
            out_ogg = OUT_DIR / item["file"]
            print(f"Downloading {item['title']} ({item['artist']})...")
            download_file(item["streamUrl"], raw_mp3)

            print(f"Normalizing (-16 LUFS) -> {out_ogg.relative_to(REPO_ROOT)}...")
            subprocess.run(
                [
                    "ffmpeg",
                    "-y",
                    "-v",
                    "error",
                    "-i",
                    str(raw_mp3),
                    "-vn",
                    "-ar",
                    "44100",
                    "-ac",
                    "2",
                    "-af",
                    "loudnorm=I=-16:TP=-1.5:LRA=11",
                    "-c:a",
                    "libvorbis",
                    "-q:a",
                    "2",
                    "-metadata",
                    f"title={item['title']}",
                    "-metadata",
                    f"artist={item['artist']}",
                    "-metadata",
                    "album=Kissa Starter Pack",
                    "-metadata",
                    "license=CC0 1.0 Universal",
                    str(out_ogg),
                ],
                check=True,
            )

            dur = probe_duration_secs(out_ogg)
            sz_mb = out_ogg.stat().st_size / (1024 * 1024)
            print(f"  OK {out_ogg.name}: {dur:.1f}s ({sz_mb:.2f} MB)")
            manifest_tracks.append(
                {
                    "id": item["id"],
                    "title": item["title"],
                    "artist": item["artist"],
                    "stationId": item["stationId"],
                    "mood": item["mood"],
                    "file": item["file"],
                    "license": item["license"],
                    "sourceUrl": item["sourceUrl"],
                    "bpmHint": item["bpmHint"],
                    "durationSecs": dur,
                }
            )

    manifest = {
        "id": "starter",
        "name": "Kissa Starter Pack",
        "description": "Four verified CC0 1.0 public-domain lofi tracks by HoliznaCC0 — one tuned for each mood station.",
        "license": "CC0 1.0",
        "tracks": manifest_tracks,
    }
    manifest_path = OUT_DIR / "pack.json"
    manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    total_mb = sum(p.stat().st_size for p in OUT_DIR.iterdir() if p.is_file()) / (1024 * 1024)
    print(f"Wrote {manifest_path.relative_to(REPO_ROOT)} (total starter pack: {total_mb:.2f} MB)")


if __name__ == "__main__":
    main()
