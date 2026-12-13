use egui::{
    Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Frame, Margin, Painter,
    Pos2, Rect, RichText, Shadow, Stroke, TextStyle, Vec2,
};
use std::sync::Arc;

pub const BG_DEEP: Color32 = Color32::from_rgb(14, 12, 18);
pub const GLASS_SURFACE: Color32 = Color32::from_rgba_premultiplied(20, 17, 24, 230);
pub const GLASS_ELEVATED: Color32 = Color32::from_rgba_premultiplied(29, 25, 35, 244);
pub const GLASS_CARD: Color32 = Color32::from_rgba_premultiplied(12, 12, 11, 12);
pub const GLASS_CARD_HOVER: Color32 = Color32::from_rgba_premultiplied(22, 21, 20, 22);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgba_premultiplied(26, 25, 23, 26);
pub const BORDER_SPECULAR: Color32 = Color32::from_rgba_premultiplied(22, 21, 21, 22);
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(243, 236, 226);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(179, 168, 188);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(128, 118, 139);
pub const TEXT_DARK: Color32 = Color32::from_rgb(24, 18, 14);
pub const ACCENT_AMBER: Color32 = Color32::from_rgb(244, 169, 80);
pub const ACCENT_AMBER_LIGHT: Color32 = Color32::from_rgb(255, 212, 152);
pub const ACCENT_AMBER_BG: Color32 = Color32::from_rgba_premultiplied(33, 23, 11, 34);
pub const ACCENT_AMBER_BORDER: Color32 = Color32::from_rgba_premultiplied(129, 89, 42, 135);
pub const ACCENT_ROSE: Color32 = Color32::from_rgb(229, 122, 141);

pub fn semibold_family() -> FontFamily {
    FontFamily::Name("semibold".into())
}

pub fn semibold(text: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(text)
        .family(semibold_family())
        .size(size)
        .color(color)
}

pub fn body(text: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(text).size(size).color(color)
}

pub fn mono(text: impl Into<String>, size: f32, color: Color32) -> RichText {
    RichText::new(text).monospace().size(size).color(color)
}

pub fn apply_kissa_theme(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "jakarta_regular".to_string(),
        Arc::new(FontData::from_static(include_bytes!(
            "../../assets/fonts/PlusJakartaSans-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "jakarta_semibold".to_string(),
        Arc::new(FontData::from_static(include_bytes!(
            "../../assets/fonts/PlusJakartaSans-SemiBold.ttf"
        ))),
    );
    fonts.font_data.insert(
        "jetbrains_mono".to_string(),
        Arc::new(FontData::from_static(include_bytes!(
            "../../assets/fonts/JetBrainsMono-Regular.ttf"
        ))),
    );

    if let Some(prop) = fonts.families.get_mut(&FontFamily::Proportional) {
        prop.insert(0, "jakarta_regular".to_string());
    }
    if let Some(m) = fonts.families.get_mut(&FontFamily::Monospace) {
        m.insert(0, "jetbrains_mono".to_string());
    }
    let mut semi_list = vec![
        "jakarta_semibold".to_string(),
        "jakarta_regular".to_string(),
    ];
    if let Some(prop) = fonts.families.get(&FontFamily::Proportional) {
        for name in prop {
            if name != "jakarta_regular" {
                semi_list.push(name.clone());
            }
        }
    }
    fonts.families.insert(semibold_family(), semi_list);
    ctx.set_fonts(fonts);

    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (
            TextStyle::Small,
            FontId::new(11.0, FontFamily::Proportional),
        ),
        (TextStyle::Body, FontId::new(13.0, FontFamily::Proportional)),
        (
            TextStyle::Button,
            FontId::new(12.5, FontFamily::Proportional),
        ),
        (TextStyle::Heading, FontId::new(16.0, semibold_family())),
        (
            TextStyle::Monospace,
            FontId::new(12.0, FontFamily::Monospace),
        ),
    ]
    .into();
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(10.0, 5.0);

    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = GLASS_ELEVATED;
    visuals.panel_fill = BG_DEEP;
    visuals.extreme_bg_color = Color32::from_rgba_unmultiplied(15, 13, 20, 230);
    visuals.faint_bg_color = GLASS_CARD;
    visuals.window_corner_radius = CornerRadius::same(16);
    visuals.menu_corner_radius = CornerRadius::same(12);
    visuals.window_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);

    visuals.override_text_color = Some(TEXT_PRIMARY);
    visuals.widgets.noninteractive.bg_fill = GLASS_CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_SECONDARY);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(8);

    visuals.widgets.inactive.bg_fill = Color32::from_rgba_unmultiplied(255, 246, 234, 16);
    visuals.widgets.inactive.weak_bg_fill = Color32::from_rgba_unmultiplied(255, 246, 234, 14);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::TRANSPARENT);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

    visuals.widgets.hovered.bg_fill = Color32::from_rgba_unmultiplied(255, 246, 234, 28);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgba_unmultiplied(255, 246, 234, 24);
    visuals.widgets.hovered.bg_stroke =
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(244, 169, 80, 90));
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);

    visuals.widgets.active.bg_fill = ACCENT_AMBER_BG;
    visuals.widgets.active.weak_bg_fill = ACCENT_AMBER_BG;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT_AMBER_BORDER);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, ACCENT_AMBER_LIGHT);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);

    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(244, 169, 80, 56);
    visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT_AMBER);

    style.visuals = visuals;
    ctx.set_style(style);
}

pub fn glass_frame(radius: u8, margin: Margin) -> Frame {
    Frame::new()
        .fill(GLASS_SURFACE)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(radius))
        .inner_margin(margin)
        .shadow(Shadow {
            offset: [0, 14],
            blur: 36,
            spread: 2,
            color: Color32::from_rgba_unmultiplied(0, 0, 0, 150),
        })
}

pub fn elevated_glass_frame(radius: u8, margin: Margin) -> Frame {
    Frame::new()
        .fill(GLASS_ELEVATED)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(radius))
        .inner_margin(margin)
        .shadow(Shadow {
            offset: [0, 18],
            blur: 44,
            spread: 2,
            color: Color32::from_rgba_unmultiplied(0, 0, 0, 175),
        })
}

pub fn card_frame(active: bool) -> Frame {
    Frame::new()
        .fill(if active { ACCENT_AMBER_BG } else { GLASS_CARD })
        .stroke(Stroke::new(
            1.0_f32,
            if active {
                ACCENT_AMBER_BORDER
            } else {
                BORDER_SUBTLE
            },
        ))
        .corner_radius(CornerRadius::same(11))
        .inner_margin(Margin::same(10))
}

pub fn paint_top_specular(painter: &Painter, rect: Rect, inset: f32) {
    let y = rect.top() + 1.0;
    let x1 = rect.left() + inset;
    let x2 = rect.right() - inset;
    if x2 > x1 {
        painter.line_segment(
            [Pos2::new(x1, y), Pos2::new(x2, y)],
            Stroke::new(1.0_f32, BORDER_SPECULAR),
        );
    }
}
