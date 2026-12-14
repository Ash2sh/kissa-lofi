#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod models;
mod packs;
mod plugins;
mod storage;
mod ui;
mod video;

use std::path::PathBuf;
use ui::{KissaApp, StartupOverrides};

fn load_app_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../assets/icons/hicolor/128x128/apps/kissa.png");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

fn parse_startup_overrides() -> StartupOverrides {
    let mut ov = StartupOverrides {
        video_path: None,
        audio_path: None,
        auto_play: false,
        rain_level: None,
        apply_wasm_tape: false,
        screenshot_path: None,
        show_welcome: false,
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--video" => {
                if let Some(p) = args.next() {
                    ov.video_path = Some(PathBuf::from(p));
                }
            }
            "--audio" => {
                if let Some(p) = args.next() {
                    ov.audio_path = Some(PathBuf::from(p));
                }
            }
            "--play" => ov.auto_play = true,
            "--rain" => {
                if let Some(v) = args.next().and_then(|s| s.parse::<f32>().ok()) {
                    ov.rain_level = Some(v.clamp(0.0, 1.0));
                }
            }
            "--wasm-tape" => ov.apply_wasm_tape = true,
            "--screenshot" => {
                if let Some(p) = args.next() {
                    ov.screenshot_path = Some(PathBuf::from(p));
                }
            }
            "--welcome" => ov.show_welcome = true,
            _ => {}
        }
    }
    ov
}

fn main() -> eframe::Result<()> {
    let overrides = parse_startup_overrides();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Kissa")
        .with_app_id("kissa")
        .with_inner_size([1280.0, 760.0])
        .with_min_inner_size([840.0, 520.0]);

    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        vsync: true,
        multisampling: 0,
        depth_buffer: 0,
        stencil_buffer: 0,
        persist_window: false,
        ..Default::default()
    };

    eframe::run_native(
        "Kissa",
        options,
        Box::new(move |cc| Ok(Box::new(KissaApp::new(cc, overrides)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_app_icon_decodes_cleanly() {
        let icon = load_app_icon().expect("embedded app icon should decode");
        assert_eq!((icon.width, icon.height), (128, 128));
        assert_eq!(icon.rgba.len(), 128 * 128 * 4);
        // Top-left corner outside squircle is transparent; center pixel is opaque.
        assert_eq!(icon.rgba[3], 0);
        let center_idx = (64 * 128 + 64) * 4;
        assert_eq!(icon.rgba[center_idx + 3], 255);
    }
}
