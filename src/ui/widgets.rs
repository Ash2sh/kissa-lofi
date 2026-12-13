use crate::ui::theme::{
    semibold, ACCENT_AMBER, ACCENT_AMBER_BG, ACCENT_AMBER_BORDER, ACCENT_AMBER_LIGHT, ACCENT_ROSE,
    BORDER_SUBTLE, GLASS_CARD, GLASS_CARD_HOVER, GLASS_SURFACE, TEXT_DARK, TEXT_MUTED,
    TEXT_PRIMARY, TEXT_SECONDARY,
};
use egui::{
    Align, Color32, CornerRadius, Frame, Layout, Margin, Painter, Pos2, Rect, Response, Sense,
    Shape, Stroke, Ui, Vec2,
};
use std::f32::consts::FRAC_PI_2;
use std::ops::RangeInclusive;

pub fn pill_toggle(ui: &mut Ui, value: &mut bool) -> Response {
    let desired = Vec2::new(34.0, 18.0);
    let (rect, mut resp) = ui.allocate_exact_size(desired, Sense::click());
    if resp.clicked() {
        *value = !*value;
        resp.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let on = *value;
        let bg = if on {
            ACCENT_AMBER
        } else if resp.hovered() {
            GLASS_CARD_HOVER
        } else {
            Color32::from_rgba_unmultiplied(255, 246, 234, 24)
        };
        ui.painter().rect_filled(rect, CornerRadius::same(9), bg);
        if !on {
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(9),
                Stroke::new(1.0_f32, BORDER_SUBTLE),
                egui::StrokeKind::Inside,
            );
        }
        let knob_x = if on {
            rect.right() - 9.0
        } else {
            rect.left() + 9.0
        };
        let knob_col = if on { TEXT_DARK } else { TEXT_PRIMARY };
        ui.painter()
            .circle_filled(Pos2::new(knob_x, rect.center().y), 6.2_f32, knob_col);
    }
    resp
}

pub fn sleek_slider(
    ui: &mut Ui,
    value: &mut f32,
    range: RangeInclusive<f32>,
    width: f32,
) -> Response {
    let min = *range.start();
    let max = *range.end();
    let span = (max - min).max(1e-5);
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::click_and_drag());

    if (resp.clicked() || resp.dragged()) && rect.width() > 1.0 {
        if let Some(pos) = resp.interact_pointer_pos() {
            let t = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
            *value = min + t * span;
            resp.mark_changed();
        }
    }

    if ui.is_rect_visible(rect) {
        let t = ((*value - min) / span).clamp(0.0, 1.0);
        let track_h = 4.0_f32;
        let track = Rect::from_center_size(rect.center(), Vec2::new(rect.width(), track_h));
        ui.painter().rect_filled(
            track,
            CornerRadius::same(2),
            Color32::from_rgba_unmultiplied(255, 246, 234, 28),
        );
        let fill_w = (track.width() * t).max(0.0);
        if fill_w > 0.5 {
            let filled = Rect::from_min_size(track.left_top(), Vec2::new(fill_w, track_h));
            ui.painter()
                .rect_filled(filled, CornerRadius::same(2), ACCENT_AMBER);
        }
        let thumb_x = track.left() + fill_w;
        let r = if resp.hovered() || resp.dragged() {
            5.8_f32
        } else {
            4.6_f32
        };
        if resp.hovered() || resp.dragged() {
            ui.painter().circle_filled(
                Pos2::new(thumb_x, rect.center().y),
                8.5_f32,
                Color32::from_rgba_unmultiplied(244, 169, 80, 55),
            );
        }
        ui.painter().circle_filled(
            Pos2::new(thumb_x, rect.center().y),
            r,
            if resp.hovered() || resp.dragged() {
                ACCENT_AMBER_LIGHT
            } else {
                TEXT_PRIMARY
            },
        );
    }
    resp
}

pub fn volume_eq_slider(
    ui: &mut Ui,
    volume_01: &mut f32,
    muted: bool,
    playing: bool,
    bands: &[f32; 8],
    show_viz: bool,
) -> Response {
    let desired = Vec2::new(108.0, 28.0);
    let (rect, mut resp) = ui.allocate_exact_size(desired, Sense::click_and_drag());

    if (resp.clicked() || resp.dragged()) && rect.width() > 1.0 {
        if let Some(pos) = resp.interact_pointer_pos() {
            *volume_01 = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
            resp.mark_changed();
        }
    }
    if resp.hovered() {
        let scroll_y = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll_y.abs() > 0.5 {
            *volume_01 = (*volume_01 + scroll_y * 0.0015).clamp(0.0, 1.0);
            resp.mark_changed();
        }
    }

    if ui.is_rect_visible(rect) {
        let level = if muted { 0.0 } else { *volume_01 };
        // Upper live spectrum bars fused above the slider track
        if show_viz {
            let bar_count = 16usize;
            let gap = 3.0_f32;
            let bar_w = ((rect.width() - gap * (bar_count as f32 - 1.0)) / bar_count as f32)
                .clamp(2.2, 4.5);
            let base_y = rect.bottom() - 9.0;
            let max_h = 15.0_f32;

            for i in 0..bar_count {
                let u = i as f32 / (bar_count - 1) as f32;
                let f_idx = u * 7.0;
                let lo = (f_idx.floor() as usize).min(7);
                let hi = (lo + 1).min(7);
                let frac = f_idx - lo as f32;
                let raw = bands[lo] * (1.0 - frac) + bands[hi] * frac;
                let norm = if playing && !muted {
                    (raw * (0.35 + level * 0.65)).clamp(0.08, 1.0)
                } else {
                    0.08
                };
                let bar_h = 2.0 + norm * (max_h - 2.0);
                let x = rect.left() + i as f32 * (bar_w + gap);
                let col = lerp_color(ACCENT_AMBER, ACCENT_ROSE, u);
                let alpha = if playing && !muted {
                    if u <= level + 0.08 {
                        215
                    } else {
                        78
                    }
                } else {
                    65
                };
                let c = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), alpha);
                ui.painter().rect_filled(
                    Rect::from_min_max(Pos2::new(x, base_y - bar_h), Pos2::new(x + bar_w, base_y)),
                    CornerRadius::same(1),
                    c,
                );
            }
        }

        // Lower sleek volume track + thumb
        let track_y = rect.bottom() - 4.0;
        let track = Rect::from_min_max(
            Pos2::new(rect.left(), track_y - 2.0),
            Pos2::new(rect.right(), track_y + 2.0),
        );
        ui.painter().rect_filled(
            track,
            CornerRadius::same(2),
            Color32::from_rgba_unmultiplied(255, 246, 234, 34),
        );
        let fill_w = (track.width() * level).max(0.0);
        if fill_w > 0.5 {
            ui.painter().rect_filled(
                Rect::from_min_size(track.left_top(), Vec2::new(fill_w, 4.0)),
                CornerRadius::same(2),
                ACCENT_AMBER,
            );
        }
        let thumb_x = track.left() + fill_w;
        let thumb_r = if resp.hovered() || resp.dragged() {
            5.2_f32
        } else {
            3.8_f32
        };
        ui.painter().circle_filled(
            Pos2::new(thumb_x, track_y),
            thumb_r,
            if resp.hovered() || resp.dragged() {
                ACCENT_AMBER_LIGHT
            } else {
                TEXT_PRIMARY
            },
        );
    }

    resp
}

pub fn circular_timer_ring(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    thickness: f32,
    progress_01: f32,
    accent: Color32,
) {
    painter.circle_stroke(
        center,
        radius,
        Stroke::new(
            thickness,
            Color32::from_rgba_unmultiplied(255, 246, 234, 24),
        ),
    );
    let clamped = progress_01.clamp(0.0, 1.0);
    if clamped <= 0.005 {
        return;
    }
    let steps = ((64.0 * clamped).ceil() as usize).max(2);
    let start = -FRAC_PI_2;
    let total = std::f32::consts::TAU * clamped;
    let mut pts = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let a = start + total * (i as f32 / steps as f32);
        pts.push(Pos2::new(
            center.x + a.cos() * radius,
            center.y + a.sin() * radius,
        ));
    }
    painter.add(Shape::line(pts, Stroke::new(thickness, accent)));
}

pub fn segmented_tabs(ui: &mut Ui, active: &mut usize, labels: &[&str]) -> bool {
    let mut changed = false;
    Frame::new()
        .fill(GLASS_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 3.0;
                for (idx, lbl) in labels.iter().enumerate() {
                    let is_on = *active == idx;
                    let fill = if is_on {
                        ACCENT_AMBER_BG
                    } else {
                        Color32::TRANSPARENT
                    };
                    let stroke = if is_on {
                        Stroke::new(1.0_f32, ACCENT_AMBER_BORDER)
                    } else {
                        Stroke::NONE
                    };
                    let txt = if is_on {
                        semibold(*lbl, 11.8, ACCENT_AMBER_LIGHT)
                    } else {
                        egui::RichText::new(*lbl).size(11.8).color(TEXT_SECONDARY)
                    };
                    let btn = egui::Button::new(txt)
                        .fill(fill)
                        .stroke(stroke)
                        .corner_radius(CornerRadius::same(7));
                    if ui.add(btn).clicked() && !is_on {
                        *active = idx;
                        changed = true;
                    }
                }
            });
        });
    changed
}

pub fn kbd_badge(ui: &mut Ui, key: &str) {
    Frame::new()
        .fill(GLASS_CARD_HOVER)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(key)
                    .monospace()
                    .size(11.0)
                    .color(ACCENT_AMBER_LIGHT),
            );
        });
}

pub fn glass_circle_btn<F>(
    ui: &mut Ui,
    size: f32,
    active: bool,
    tooltip: &str,
    paint_icon: F,
) -> Response
where
    F: FnOnce(&Painter, Pos2, Color32),
{
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if active {
            ACCENT_AMBER_BG
        } else if resp.hovered() {
            Color32::from_rgba_unmultiplied(44, 38, 52, 236)
        } else {
            GLASS_SURFACE
        };
        let border = if active {
            ACCENT_AMBER_BORDER
        } else if resp.hovered() {
            Color32::from_rgba_unmultiplied(255, 244, 230, 56)
        } else {
            BORDER_SUBTLE
        };
        let fg = if active {
            ACCENT_AMBER_LIGHT
        } else if resp.hovered() {
            TEXT_PRIMARY
        } else {
            TEXT_SECONDARY
        };
        let r = size * 0.5;
        ui.painter().circle_filled(rect.center(), r, fill);
        ui.painter()
            .circle_stroke(rect.center(), r - 0.5, Stroke::new(1.0_f32, border));
        paint_icon(ui.painter(), rect.center(), fg);
    }
    resp.on_hover_text(tooltip)
}

pub fn icon_small_btn<F>(
    ui: &mut Ui,
    size: f32,
    active: bool,
    tooltip: &str,
    paint_icon: F,
) -> Response
where
    F: FnOnce(&Painter, Pos2, Color32),
{
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if active {
            ACCENT_AMBER_BG
        } else if resp.hovered() {
            GLASS_CARD_HOVER
        } else {
            GLASS_CARD
        };
        let fg = if active {
            ACCENT_AMBER_LIGHT
        } else if resp.hovered() {
            TEXT_PRIMARY
        } else {
            TEXT_SECONDARY
        };
        ui.painter().rect_filled(rect, CornerRadius::same(8), fill);
        if active || resp.hovered() {
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(8),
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
        }
        paint_icon(ui.painter(), rect.center(), fg);
    }
    resp.on_hover_text(tooltip)
}

pub fn action_btn(ui: &mut Ui, label: &str, primary: bool) -> Response {
    let txt = if primary {
        semibold(label, 12.0, TEXT_DARK)
    } else {
        egui::RichText::new(label).size(12.0).color(TEXT_PRIMARY)
    };
    let fill = if primary {
        ACCENT_AMBER
    } else {
        GLASS_CARD_HOVER
    };
    let stroke = if primary {
        Stroke::NONE
    } else {
        Stroke::new(1.0_f32, BORDER_SUBTLE)
    };
    ui.add(
        egui::Button::new(txt)
            .fill(fill)
            .stroke(stroke)
            .corner_radius(CornerRadius::same(8)),
    )
}

pub fn section_label(ui: &mut Ui, text: &str) {
    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
        ui.label(
            egui::RichText::new(text.to_uppercase())
                .size(10.0)
                .color(TEXT_MUTED),
        );
    });
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round() as u8 };
    Color32::from_rgb(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()))
}
