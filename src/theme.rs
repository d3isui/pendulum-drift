#![allow(dead_code)] // the full token set is kept even where a token is not used yet
//! Design tokens and egui styling. Every colour, size and radius in the UI comes from here.
//!
//! Palette: deep ink surfaces with frosted-glass panels over the full-bleed canvas, the brand's
//! aurora accents (teal → blue → violet) for state and focus. Text tokens meet WCAG contrast on
//! the darkest effective panel colour (#0B1020): primary ≈ 15:1, secondary ≈ 8:1, tertiary ≈ 4.8:1.

use std::sync::Arc;

use egui::{
    epaint::Shadow, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin,
    Stroke, TextStyle, Vec2,
};

// ---------------------------------------------------------------- colour tokens
pub const INK: Color32 = Color32::from_rgb(0x05, 0x08, 0x0F);
/// Frosted panel glass (premultiplied by `glass()`).
pub const GLASS_RGB: (u8, u8, u8) = (0x0A, 0x0F, 0x1E);
pub const CARD: Color32 = Color32::from_rgba_premultiplied(9, 11, 15, 22);
pub const CARD_BORDER: Color32 = Color32::from_rgba_premultiplied(18, 20, 24, 24);
pub const WELL: Color32 = Color32::from_rgba_premultiplied(0, 0, 0, 90);
pub const HOVER: Color32 = Color32::from_rgba_premultiplied(15, 17, 20, 20);
pub const PRESSED: Color32 = Color32::from_rgba_premultiplied(25, 28, 33, 33);
pub const HAIRLINE: Color32 = Color32::from_rgba_premultiplied(15, 17, 20, 20);

pub const TEXT: Color32 = Color32::from_rgb(0xE8, 0xEE, 0xF8);
pub const TEXT_2: Color32 = Color32::from_rgb(0xA6, 0xB3, 0xCA);
pub const TEXT_3: Color32 = Color32::from_rgb(0x7C, 0x8A, 0xA5);
pub const TEXT_DISABLED: Color32 = Color32::from_rgb(0x4C, 0x58, 0x70);

pub const TEAL: Color32 = Color32::from_rgb(0x3D, 0xF5, 0xC8);
pub const BLUE: Color32 = Color32::from_rgb(0x5C, 0xC0, 0xFF);
pub const VIOLET: Color32 = Color32::from_rgb(0xA7, 0x7B, 0xFF);
/// The interactive accent (selection, active tab, slider fill).
pub const ACCENT: Color32 = BLUE;
pub const ACCENT_SOFT: Color32 = Color32::from_rgba_premultiplied(18, 38, 50, 52);
pub const FOCUS: Color32 = Color32::from_rgb(0x9F, 0xDD, 0xFF);
pub const WARN: Color32 = Color32::from_rgb(0xFF, 0x9B, 0x7A);
pub const OK: Color32 = TEAL;

pub fn glass(alpha: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(GLASS_RGB.0, GLASS_RGB.1, GLASS_RGB.2, (alpha.clamp(0.0, 1.0) * 255.0) as u8)
}

/// Accent colour for each sidebar tab, so the rail doubles as a colour-coded map.
pub fn tab_accent(i: usize) -> Color32 {
    [TEAL, Color32::from_rgb(0x5C, 0xE0, 0xE6), BLUE, Color32::from_rgb(0x84, 0x9B, 0xFF), VIOLET, TEXT_2][i.min(5)]
}

// ---------------------------------------------------------------- spacing / radius / type
pub const SP_1: f32 = 4.0;
pub const SP_2: f32 = 8.0;
pub const SP_3: f32 = 12.0;
pub const SP_4: f32 = 16.0;
pub const SP_5: f32 = 24.0;

pub const R_SM: u8 = 6;
pub const R_MD: u8 = 10;
pub const R_LG: u8 = 14;

pub const ICON_SM: f32 = 14.0;
pub const ICON_MD: f32 = 18.0;
pub const ICON_STROKE: f32 = 1.6;

pub const SIDEBAR_W: f32 = 392.0;
pub const RAIL_W: f32 = 64.0;

pub fn body(size: f32) -> FontId {
    FontId::proportional(size)
}
pub fn strong(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("strong".into()))
}
pub fn brand_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("brand".into()))
}
pub fn mono(size: f32) -> FontId {
    FontId::monospace(size)
}

pub fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, CARD_BORDER))
        .corner_radius(CornerRadius::same(R_MD))
        .inner_margin(Margin::same(12))
}

pub fn floating_frame(alpha: f32) -> egui::Frame {
    egui::Frame::new()
        .fill(glass(alpha))
        .stroke(Stroke::new(1.0, Color32::from_rgba_premultiplied(20, 24, 30, 30)))
        .corner_radius(CornerRadius::same(R_LG))
        .shadow(Shadow {
            offset: [0, 8],
            blur: 28,
            spread: 0,
            color: Color32::from_black_alpha(110),
        })
}

// ---------------------------------------------------------------- install
pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "Inter".into(),
        Arc::new(FontData::from_static(include_bytes!("../assets/fonts/Inter-Regular.ttf"))),
    );
    fonts.font_data.insert(
        "Inter-SemiBold".into(),
        Arc::new(FontData::from_static(include_bytes!("../assets/fonts/Inter-SemiBold.ttf"))),
    );
    let fallbacks: Vec<String> = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    // Inter first, egui's fonts (incl. symbols/emoji) as fallbacks
    let mut prop = vec!["Inter".to_string()];
    prop.extend(fallbacks.iter().cloned());
    fonts.families.insert(FontFamily::Proportional, prop);
    let mut strong_f = vec!["Inter-SemiBold".to_string()];
    strong_f.extend(fallbacks.iter().cloned());
    fonts.families.insert(FontFamily::Name("strong".into()), strong_f);
    // the wordmark keeps the typeface its outlines were made from
    let mut brand_f = vec!["Ubuntu-Light".to_string()];
    brand_f.extend(fallbacks.iter().cloned());
    fonts.families.insert(FontFamily::Name("brand".into()), brand_f);
    ctx.set_fonts(fonts);

    let mut v = egui::Visuals::dark();
    v.dark_mode = true;
    v.panel_fill = Color32::TRANSPARENT;
    v.window_fill = glass(0.96);
    v.window_stroke = Stroke::new(1.0, CARD_BORDER);
    v.window_corner_radius = CornerRadius::same(R_LG);
    v.window_shadow = Shadow {
        offset: [0, 10],
        blur: 32,
        spread: 0,
        color: Color32::from_black_alpha(140),
    };
    v.popup_shadow = Shadow {
        offset: [0, 6],
        blur: 20,
        spread: 0,
        color: Color32::from_black_alpha(130),
    };
    v.menu_corner_radius = CornerRadius::same(R_MD);
    v.extreme_bg_color = WELL;
    v.faint_bg_color = CARD;
    v.code_bg_color = WELL;
    v.selection.bg_fill = Color32::from_rgb(0x1E, 0x5E, 0x86);
    v.selection.stroke = Stroke::new(1.0, TEXT);
    v.hyperlink_color = BLUE;
    v.warn_fg_color = WARN;
    v.override_text_color = None;
    v.slider_trailing_fill = true;
    v.handle_shape = egui::style::HandleShape::Circle;
    v.striped = false;
    v.indent_has_left_vline = false;

    let w = &mut v.widgets;
    let r = CornerRadius::same(R_SM);
    w.noninteractive.bg_fill = Color32::TRANSPARENT;
    w.noninteractive.weak_bg_fill = Color32::TRANSPARENT;
    w.noninteractive.bg_stroke = Stroke::new(1.0, HAIRLINE);
    w.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_2);
    w.noninteractive.corner_radius = r;

    w.inactive.bg_fill = Color32::from_rgba_premultiplied(8, 9, 11, 14);
    w.inactive.weak_bg_fill = Color32::from_rgba_premultiplied(8, 9, 11, 14);
    w.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgba_premultiplied(16, 18, 22, 22));
    w.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    w.inactive.corner_radius = r;
    w.inactive.expansion = 0.0;

    w.hovered.bg_fill = HOVER;
    w.hovered.weak_bg_fill = HOVER;
    w.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgba_premultiplied(40, 56, 70, 70));
    w.hovered.fg_stroke = Stroke::new(1.5, TEXT);
    w.hovered.corner_radius = r;
    w.hovered.expansion = 0.0;

    w.active.bg_fill = PRESSED;
    w.active.weak_bg_fill = PRESSED;
    w.active.bg_stroke = Stroke::new(1.0, FOCUS);
    w.active.fg_stroke = Stroke::new(2.0, TEXT);
    w.active.corner_radius = r;
    w.active.expansion = 0.0;

    w.open.bg_fill = PRESSED;
    w.open.weak_bg_fill = PRESSED;
    w.open.bg_stroke = Stroke::new(1.0, Color32::from_rgba_premultiplied(40, 56, 70, 70));
    w.open.fg_stroke = Stroke::new(1.0, TEXT);
    w.open.corner_radius = r;
    ctx.set_visuals(v);

    ctx.global_style_mut(|s| {
        s.text_styles = [
            (TextStyle::Small, body(11.5)),
            (TextStyle::Body, body(13.5)),
            (TextStyle::Button, body(13.0)),
            (TextStyle::Heading, strong(17.0)),
            (TextStyle::Monospace, mono(12.0)),
        ]
        .into();
        s.spacing.item_spacing = Vec2::new(SP_2, SP_2);
        s.spacing.button_padding = Vec2::new(10.0, 5.0);
        s.spacing.interact_size = Vec2::new(36.0, 28.0);
        s.spacing.slider_width = 200.0;
        s.spacing.slider_rail_height = 4.0;
        s.spacing.combo_width = 200.0;
        s.spacing.icon_width = 16.0;
        s.spacing.icon_spacing = 6.0;
        s.spacing.menu_margin = Margin::same(6);
        s.spacing.scroll = egui::style::ScrollStyle::thin();
        s.interaction.tooltip_delay = 0.35;
        s.visuals.interact_cursor = Some(egui::CursorIcon::PointingHand);
    });
}
