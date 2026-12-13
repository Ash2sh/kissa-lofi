use crate::ui::theme::{ACCENT_AMBER, BG_DEEP, TEXT_DARK};
use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use std::f32::consts::TAU;

pub fn paint_play_pause(painter: &Painter, c: Pos2, playing: bool, color: Color32) {
    if playing {
        painter.rect_filled(
            Rect::from_center_size(c + Vec2::new(-3.4, 0.0), Vec2::new(3.2, 11.5)),
            1.2,
            color,
        );
        painter.rect_filled(
            Rect::from_center_size(c + Vec2::new(3.4, 0.0), Vec2::new(3.2, 11.5)),
            1.2,
            color,
        );
    } else {
        painter.add(Shape::convex_polygon(
            vec![
                c + Vec2::new(-3.6, -6.2),
                c + Vec2::new(6.8, 0.0),
                c + Vec2::new(-3.6, 6.2),
            ],
            color,
            Stroke::NONE,
        ));
    }
}

pub fn paint_prev(painter: &Painter, c: Pos2, color: Color32) {
    painter.rect_filled(
        Rect::from_center_size(c + Vec2::new(-4.8, 0.0), Vec2::new(1.8, 9.5)),
        0.8,
        color,
    );
    painter.add(Shape::convex_polygon(
        vec![
            c + Vec2::new(5.0, -4.8),
            c + Vec2::new(-2.8, 0.0),
            c + Vec2::new(5.0, 4.8),
        ],
        color,
        Stroke::NONE,
    ));
}

pub fn paint_next(painter: &Painter, c: Pos2, color: Color32) {
    painter.add(Shape::convex_polygon(
        vec![
            c + Vec2::new(-5.0, -4.8),
            c + Vec2::new(2.8, 0.0),
            c + Vec2::new(-5.0, 4.8),
        ],
        color,
        Stroke::NONE,
    ));
    painter.rect_filled(
        Rect::from_center_size(c + Vec2::new(4.8, 0.0), Vec2::new(1.8, 9.5)),
        0.8,
        color,
    );
}

pub fn paint_speaker(painter: &Painter, rect: Rect, muted: bool, color: Color32) {
    let c = rect.center();
    let st = Stroke::new(1.45_f32, color);
    painter.add(Shape::convex_polygon(
        vec![
            c + Vec2::new(-6.5, -2.3),
            c + Vec2::new(-3.2, -2.3),
            c + Vec2::new(0.4, -5.6),
            c + Vec2::new(0.4, 5.6),
            c + Vec2::new(-3.2, 2.3),
            c + Vec2::new(-6.5, 2.3),
        ],
        color,
        Stroke::NONE,
    ));
    if muted {
        painter.line_segment([c + Vec2::new(2.8, -2.8), c + Vec2::new(7.4, 2.8)], st);
        painter.line_segment([c + Vec2::new(7.4, -2.8), c + Vec2::new(2.8, 2.8)], st);
    } else {
        painter.line_segment([c + Vec2::new(3.2, -2.8), c + Vec2::new(4.6, 0.0)], st);
        painter.line_segment([c + Vec2::new(4.6, 0.0), c + Vec2::new(3.2, 2.8)], st);
        painter.line_segment([c + Vec2::new(5.8, -4.6), c + Vec2::new(7.6, 0.0)], st);
        painter.line_segment([c + Vec2::new(7.6, 0.0), c + Vec2::new(5.8, 4.6)], st);
    }
}

pub fn paint_vinyl_disc(painter: &Painter, rect: Rect, accent: Color32, angle: f32, playing: bool) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.5;
    painter.circle_filled(c, r, Color32::from_rgb(20, 18, 24));
    painter.circle_stroke(
        c,
        r - 0.5,
        Stroke::new(
            1.1_f32,
            if playing {
                Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 150)
            } else {
                Color32::from_rgba_unmultiplied(255, 244, 230, 45)
            },
        ),
    );
    painter.circle_stroke(
        c,
        r * 0.72,
        Stroke::new(0.9_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 22)),
    );
    // Rotating light glint on vinyl surface
    let dx = angle.cos();
    let dy = angle.sin();
    let glint = Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(255, 248, 235, 68));
    painter.line_segment(
        [
            c + Vec2::new(dx * r * 0.52, dy * r * 0.52),
            c + Vec2::new(dx * r * 0.86, dy * r * 0.86),
        ],
        glint,
    );
    painter.circle_filled(c, r * 0.42, accent);
    painter.circle_filled(c, r * 0.14, BG_DEEP);
    let _ = angle % TAU;
}

pub fn paint_close(painter: &Painter, c: Pos2, color: Color32) {
    let st = Stroke::new(1.5_f32, color);
    painter.line_segment([c + Vec2::new(-4.5, -4.5), c + Vec2::new(4.5, 4.5)], st);
    painter.line_segment([c + Vec2::new(4.5, -4.5), c + Vec2::new(-4.5, 4.5)], st);
}

pub fn paint_menu(painter: &Painter, c: Pos2, color: Color32) {
    let st = Stroke::new(1.5_f32, color);
    for dy in [-4.0_f32, 0.0_f32, 4.0_f32] {
        painter.line_segment([c + Vec2::new(-5.5, dy), c + Vec2::new(5.5, dy)], st);
    }
}

pub fn paint_more_dots(painter: &Painter, c: Pos2, color: Color32) {
    for dx in [-4.5_f32, 0.0_f32, 4.5_f32] {
        painter.circle_filled(c + Vec2::new(dx, 0.0), 1.6_f32, color);
    }
}

pub fn paint_eye(painter: &Painter, c: Pos2, color: Color32) {
    let st = Stroke::new(1.4_f32, color);
    let top = vec![
        c + Vec2::new(-7.0, 0.0),
        c + Vec2::new(-3.2, -3.6),
        c + Vec2::new(0.0, -4.4),
        c + Vec2::new(3.2, -3.6),
        c + Vec2::new(7.0, 0.0),
    ];
    let bot = vec![
        c + Vec2::new(-7.0, 0.0),
        c + Vec2::new(-3.2, 3.6),
        c + Vec2::new(0.0, 4.4),
        c + Vec2::new(3.2, 3.6),
        c + Vec2::new(7.0, 0.0),
    ];
    painter.add(Shape::line(top, st));
    painter.add(Shape::line(bot, st));
    painter.circle_filled(c, 2.0_f32, color);
}

pub fn paint_fullscreen(painter: &Painter, c: Pos2, is_fs: bool, color: Color32) {
    let st = Stroke::new(1.4_f32, color);
    if !is_fs {
        let d = 5.5_f32;
        let arm = 3.2_f32;
        for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let corner = c + Vec2::new(sx * d, sy * d);
            painter.line_segment([corner, corner - Vec2::new(sx * arm, 0.0)], st);
            painter.line_segment([corner, corner - Vec2::new(0.0, sy * arm)], st);
        }
    } else {
        let d = 2.2_f32;
        let arm = 3.2_f32;
        for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let corner = c + Vec2::new(sx * d, sy * d);
            painter.line_segment([corner, corner + Vec2::new(sx * arm, 0.0)], st);
            painter.line_segment([corner, corner + Vec2::new(0.0, sy * arm)], st);
        }
    }
}

pub fn paint_eco_leaf(painter: &Painter, c: Pos2, color: Color32) {
    let st = Stroke::new(1.4_f32, color);
    let outline = vec![
        c + Vec2::new(-5.0, 5.0),
        c + Vec2::new(-4.5, -1.5),
        c + Vec2::new(1.5, -5.5),
        c + Vec2::new(5.5, -5.5),
        c + Vec2::new(4.8, 0.5),
        c + Vec2::new(-0.5, 4.5),
        c + Vec2::new(-5.0, 5.0),
    ];
    painter.add(Shape::line(outline, st));
    painter.line_segment([c + Vec2::new(-5.5, 5.5), c + Vec2::new(2.0, -2.0)], st);
}

pub fn paint_chevron(painter: &Painter, c: Pos2, right: bool, color: Color32) {
    let st = Stroke::new(1.45_f32, color);
    let dir = if right { 1.0_f32 } else { -1.0_f32 };
    painter.line_segment(
        [
            c + Vec2::new(-2.0 * dir, -3.5),
            c + Vec2::new(2.0 * dir, 0.0),
        ],
        st,
    );
    painter.line_segment(
        [
            c + Vec2::new(2.0 * dir, 0.0),
            c + Vec2::new(-2.0 * dir, 3.5),
        ],
        st,
    );
}

pub fn paint_pin(painter: &Painter, c: Pos2, pinned: bool, color: Color32) {
    let st = Stroke::new(1.35_f32, color);
    if pinned {
        painter.circle_filled(c + Vec2::new(0.0, -2.0), 3.4_f32, color);
    } else {
        painter.circle_stroke(c + Vec2::new(0.0, -2.0), 3.4_f32, st);
    }
    painter.line_segment([c + Vec2::new(0.0, 1.4), c + Vec2::new(0.0, 5.8)], st);
}

pub fn paint_shuffle(painter: &Painter, c: Pos2, color: Color32) {
    let st = Stroke::new(1.35_f32, color);
    painter.line_segment([c + Vec2::new(-5.5, -3.2), c + Vec2::new(5.5, 3.2)], st);
    painter.line_segment([c + Vec2::new(-5.5, 3.2), c + Vec2::new(5.5, -3.2)], st);
}

pub fn paint_repeat(painter: &Painter, c: Pos2, mode: &str, color: Color32) {
    let st = Stroke::new(1.35_f32, color);
    let r = Rect::from_center_size(c, Vec2::new(10.5, 7.5));
    painter.rect_stroke(r, 2.5, st, egui::StrokeKind::Middle);
    if mode == "one" {
        painter.circle_filled(c, 1.7_f32, color);
    } else if mode == "off" {
        painter.line_segment([c + Vec2::new(-6.0, 4.5), c + Vec2::new(6.0, -4.5)], st);
    }
}

pub fn paint_trash(painter: &Painter, c: Pos2, color: Color32) {
    let st = Stroke::new(1.3_f32, color);
    painter.line_segment([c + Vec2::new(-4.5, -3.5), c + Vec2::new(4.5, -3.5)], st);
    painter.rect_stroke(
        Rect::from_center_size(c + Vec2::new(0.0, 1.0), Vec2::new(7.0, 7.5)),
        1.2,
        st,
        egui::StrokeKind::Middle,
    );
}

pub fn paint_dock_icon(painter: &Painter, c: Pos2, icon: &str, color: Color32) {
    let st = Stroke::new(1.45_f32, color);
    match icon {
        "eq" => {
            for &(x, knob_y) in &[(-4.8_f32, 1.5_f32), (0.0_f32, -2.0_f32), (4.8_f32, 2.5_f32)] {
                painter.line_segment([c + Vec2::new(x, -6.0), c + Vec2::new(x, 6.0)], st);
                painter.line_segment(
                    [
                        c + Vec2::new(x - 2.0, knob_y),
                        c + Vec2::new(x + 2.0, knob_y),
                    ],
                    Stroke::new(2.0_f32, color),
                );
            }
        }
        "music" => {
            painter.line_segment([c + Vec2::new(-2.4, 4.2), c + Vec2::new(-2.4, -4.8)], st);
            painter.line_segment([c + Vec2::new(4.8, 2.8), c + Vec2::new(4.8, -6.2)], st);
            painter.line_segment([c + Vec2::new(-2.4, -4.8), c + Vec2::new(4.8, -6.2)], st);
            painter.circle_stroke(c + Vec2::new(-4.2, 4.8), 2.1_f32, st);
            painter.circle_stroke(c + Vec2::new(3.0, 3.3), 2.1_f32, st);
        }
        "visuals" => {
            let r = Rect::from_center_size(c, Vec2::splat(12.5));
            painter.rect_stroke(r, 2.5, st, egui::StrokeKind::Middle);
            painter.circle_filled(c + Vec2::new(-2.4, -2.4), 1.3_f32, color);
            painter.line_segment([c + Vec2::new(-5.0, 4.8), c + Vec2::new(-0.2, 0.2)], st);
            painter.line_segment([c + Vec2::new(-0.2, 0.2), c + Vec2::new(5.0, 4.8)], st);
        }
        "sounds" => {
            for &(dx, h) in &[
                (-5.2_f32, 2.5_f32),
                (-1.8_f32, 5.8_f32),
                (1.8_f32, 4.0_f32),
                (5.2_f32, 6.2_f32),
            ] {
                painter.line_segment([c + Vec2::new(dx, -h), c + Vec2::new(dx, h)], st);
            }
        }
        "scenes" => {
            let pts = vec![
                c + Vec2::new(0.0, -6.2),
                c + Vec2::new(1.7, -1.7),
                c + Vec2::new(6.2, 0.0),
                c + Vec2::new(1.7, 1.7),
                c + Vec2::new(0.0, 6.2),
                c + Vec2::new(-1.7, 1.7),
                c + Vec2::new(-6.2, 0.0),
                c + Vec2::new(-1.7, -1.7),
                c + Vec2::new(0.0, -6.2),
            ];
            painter.add(Shape::line(pts, st));
        }
        "history" => {
            painter.circle_stroke(c, 5.8_f32, st);
            painter.line_segment([c, c + Vec2::new(0.0, -3.2)], st);
            painter.line_segment([c, c + Vec2::new(2.6, 1.7)], st);
        }
        "share" => {
            painter.circle_filled(c + Vec2::new(-4.2, 0.0), 1.8_f32, color);
            painter.circle_filled(c + Vec2::new(3.8, -4.0), 1.8_f32, color);
            painter.circle_filled(c + Vec2::new(3.8, 4.0), 1.8_f32, color);
            painter.line_segment([c + Vec2::new(-3.0, -0.8), c + Vec2::new(2.6, -3.4)], st);
            painter.line_segment([c + Vec2::new(-3.0, 0.8), c + Vec2::new(2.6, 3.4)], st);
        }
        "keys" => {
            let r = Rect::from_center_size(c, Vec2::new(13.5, 9.5));
            painter.rect_stroke(r, 2.2, st, egui::StrokeKind::Middle);
            for dx in [-3.4_f32, 0.0_f32, 3.4_f32] {
                painter.circle_filled(c + Vec2::new(dx, -1.6), 1.0_f32, color);
            }
            painter.line_segment([c + Vec2::new(-3.4, 2.0), c + Vec2::new(3.4, 2.0)], st);
        }
        "focus" => {
            painter.circle_stroke(c + Vec2::new(0.0, 0.8), 5.5_f32, st);
            painter.line_segment([c + Vec2::new(-2.4, -6.2), c + Vec2::new(2.4, -6.2)], st);
            painter.line_segment([c + Vec2::new(0.0, 0.8), c + Vec2::new(0.0, -2.0)], st);
            painter.line_segment([c + Vec2::new(0.0, 0.8), c + Vec2::new(2.5, 2.0)], st);
        }
        "sleep" => {
            let pts = vec![
                c + Vec2::new(2.0, -5.8),
                c + Vec2::new(-2.2, -4.6),
                c + Vec2::new(-4.8, -1.0),
                c + Vec2::new(-4.4, 3.4),
                c + Vec2::new(-1.0, 5.8),
                c + Vec2::new(3.8, 5.0),
                c + Vec2::new(5.6, 2.4),
                c + Vec2::new(1.8, 3.0),
                c + Vec2::new(-0.8, 1.0),
                c + Vec2::new(-0.6, -2.6),
                c + Vec2::new(2.0, -5.8),
            ];
            painter.add(Shape::line(pts, st));
        }
        "tape" => {
            let r = Rect::from_center_size(c, Vec2::new(14.0, 9.6));
            painter.rect_stroke(r, 2.2, st, egui::StrokeKind::Middle);
            painter.circle_stroke(c + Vec2::new(-3.2, 0.0), 1.8_f32, st);
            painter.circle_stroke(c + Vec2::new(3.2, 0.0), 1.8_f32, st);
            painter.line_segment([c + Vec2::new(-3.2, 2.0), c + Vec2::new(3.2, 2.0)], st);
        }
        "flame" => {
            let pts = vec![
                c + Vec2::new(0.0, -6.2),
                c + Vec2::new(4.2, 0.5),
                c + Vec2::new(2.3, 5.5),
                c + Vec2::new(-2.3, 5.5),
                c + Vec2::new(-4.2, 0.5),
                c + Vec2::new(0.0, -6.2),
            ];
            painter.add(Shape::line(pts, st));
        }
        "plugins" => {
            let r = Rect::from_center_size(c, Vec2::splat(11.0));
            painter.rect_stroke(r, 3.0, st, egui::StrokeKind::Middle);
            painter.circle_filled(c, 2.0_f32, ACCENT_AMBER);
        }
        _ => {
            let r = Rect::from_center_size(c, Vec2::splat(10.8));
            painter.rect_stroke(r, 3.0, st, egui::StrokeKind::Middle);
            painter.circle_filled(c, 1.8_f32, color);
        }
    }
    let _ = TEXT_DARK;
}

pub fn paint_ambient_icon(painter: &Painter, c: Pos2, channel_id: &str, color: Color32) {
    let st = Stroke::new(1.35_f32, color);
    match channel_id {
        "rain" => {
            painter.line_segment([c + Vec2::new(-4.5, -1.5), c + Vec2::new(4.5, -1.5)], st);
            painter.line_segment([c + Vec2::new(-3.5, -4.0), c + Vec2::new(2.5, -4.0)], st);
            for dx in [-3.2_f32, 0.0_f32, 3.2_f32] {
                painter.line_segment([c + Vec2::new(dx, 1.2), c + Vec2::new(dx - 1.2, 5.0)], st);
            }
        }
        "vinyl" => {
            painter.circle_stroke(c, 5.6_f32, st);
            painter.circle_filled(c, 1.7_f32, color);
        }
        "fireplace" => {
            let pts = vec![
                c + Vec2::new(0.0, -5.5),
                c + Vec2::new(4.0, 0.5),
                c + Vec2::new(2.2, 5.0),
                c + Vec2::new(-2.2, 5.0),
                c + Vec2::new(-4.0, 0.5),
                c + Vec2::new(0.0, -5.5),
            ];
            painter.add(Shape::line(pts, st));
        }
        "thunder" => {
            let pts = vec![
                c + Vec2::new(1.5, -5.5),
                c + Vec2::new(-3.0, 0.2),
                c + Vec2::new(0.5, 0.2),
                c + Vec2::new(-1.8, 5.5),
            ];
            painter.add(Shape::line(pts, st));
        }
        "wind" => {
            painter.line_segment([c + Vec2::new(-5.5, -2.5), c + Vec2::new(4.0, -2.5)], st);
            painter.line_segment([c + Vec2::new(-4.0, 0.5), c + Vec2::new(5.5, 0.5)], st);
            painter.line_segment([c + Vec2::new(-5.0, 3.5), c + Vec2::new(2.5, 3.5)], st);
        }
        "cafe" => {
            let cup = Rect::from_center_size(c + Vec2::new(-0.8, 1.2), Vec2::new(7.5, 6.2));
            painter.rect_stroke(cup, 1.5, st, egui::StrokeKind::Middle);
            painter.line_segment([c + Vec2::new(-4.8, 5.2), c + Vec2::new(3.5, 5.2)], st);
            painter.line_segment([c + Vec2::new(-2.0, -4.5), c + Vec2::new(-2.0, -2.5)], st);
            painter.line_segment([c + Vec2::new(0.6, -4.5), c + Vec2::new(0.6, -2.5)], st);
        }
        "forest" => {
            let tree = vec![
                c + Vec2::new(0.0, -5.8),
                c + Vec2::new(4.5, 2.2),
                c + Vec2::new(-4.5, 2.2),
                c + Vec2::new(0.0, -5.8),
            ];
            painter.add(Shape::line(tree, st));
            painter.line_segment([c + Vec2::new(0.0, 2.2), c + Vec2::new(0.0, 5.6)], st);
        }
        "ocean" => {
            for dy in [-2.0_f32, 2.2_f32] {
                let pts = vec![
                    c + Vec2::new(-5.5, dy),
                    c + Vec2::new(-2.5, dy - 1.5),
                    c + Vec2::new(0.0, dy),
                    c + Vec2::new(2.5, dy + 1.5),
                    c + Vec2::new(5.5, dy),
                ];
                painter.add(Shape::line(pts, st));
            }
        }
        _ => {
            painter.circle_stroke(c, 4.5_f32, st);
        }
    }
}
