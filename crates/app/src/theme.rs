/* Custom Dark Theme and styling for ATK Control
 * Monochrome dark-grey palette matching the reference mockups with scaled typography.
 */

use eframe::egui::{
    Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Rounding, Stroke, TextStyle,
    Vec2, Visuals,
};
use std::sync::Arc;

pub const COLOR_BG_SIDEBAR: Color32 = Color32::from_rgb(18, 20, 24);
pub const COLOR_BG_CANVAS: Color32 = Color32::from_rgb(13, 14, 17);
pub const COLOR_CARD_BG: Color32 = Color32::from_rgb(24, 27, 33);
pub const COLOR_TEXT_PRIMARY: Color32 = Color32::from_rgb(236, 238, 242);
pub const COLOR_TEXT_MUTED: Color32 = Color32::from_rgb(155, 163, 176);
pub const COLOR_TEXT_DIM: Color32 = Color32::from_rgb(115, 122, 134);

/* Design tokens used by the shared UI kit (monochrome slate cards, pill controls, crisp grey accent) */
pub const COLOR_BORDER: Color32 = Color32::from_rgb(43, 48, 58);
pub const COLOR_INPUT_BG: Color32 = Color32::from_rgb(13, 14, 17);
pub const COLOR_ROW_BG: Color32 = Color32::from_rgb(31, 35, 43);
pub const COLOR_ACCENT: Color32 = Color32::from_rgb(230, 231, 234);
pub const COLOR_ACCENT_TINT: Color32 = Color32::from_rgb(34, 36, 39);
pub const COLOR_ACCENT_TILE_ACTIVE: Color32 = Color32::from_rgb(44, 48, 53);
pub const COLOR_ON_ACCENT: Color32 = Color32::from_rgb(20, 22, 26);
pub const COLOR_SUCCESS: Color32 = Color32::from_rgb(156, 197, 154);
pub const COLOR_INFO: Color32 = Color32::from_rgb(141, 182, 204);
pub const COLOR_DANGER: Color32 = Color32::from_rgb(217, 154, 154);
pub const COLOR_DANGER_BORDER: Color32 = Color32::from_rgb(90, 46, 52);

/* Named font family backed by Inter SemiBold (falls back to Inter Regular + system glyphs) */
pub const FONT_SEMIBOLD: &str = "InterSemiBold";

pub fn font_semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FONT_SEMIBOLD.into()))
}

pub fn setup_custom_theme(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "inter_regular".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Inter-Regular.ttf"
        ))),
    );
    fonts.font_data.insert(
        "inter_semibold".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Inter-SemiBold.ttf"
        ))),
    );

    let mut semibold_family = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    semibold_family.insert(0, "inter_regular".to_owned());
    semibold_family.insert(0, "inter_semibold".to_owned());
    fonts
        .families
        .insert(FontFamily::Name(FONT_SEMIBOLD.into()), semibold_family);

    if let Some(prop) = fonts.families.get_mut(&FontFamily::Proportional) {
        prop.insert(0, "inter_regular".to_owned());
    }
    ctx.set_fonts(fonts);
    let mut visuals = Visuals::dark();

    visuals.panel_fill = COLOR_BG_SIDEBAR;
    visuals.window_fill = COLOR_BG_CANVAS;
    visuals.extreme_bg_color = COLOR_INPUT_BG;
    visuals.selection.bg_fill = Color32::from_rgb(66, 74, 88);
    visuals.selection.stroke = Stroke::new(1.0_f32, COLOR_ACCENT);

    visuals.widgets.noninteractive.bg_fill = COLOR_CARD_BG;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, COLOR_BORDER);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, Color32::from_gray(190));

    visuals.widgets.inactive.bg_fill = COLOR_ROW_BG;
    visuals.widgets.inactive.rounding = Rounding::same(8.0);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(42, 47, 57);
    visuals.widgets.hovered.rounding = Rounding::same(8.0);

    visuals.widgets.active.bg_fill = COLOR_ACCENT;
    visuals.widgets.active.rounding = Rounding::same(8.0);

    ctx.set_visuals(visuals);

    /* Make all text elements and interactive widgets larger and spacious */
    ctx.style_mut(|style| {
        style.spacing.item_spacing = Vec2::new(10.0, 10.0);
        style.spacing.button_padding = Vec2::new(14.0, 8.0);
        style.spacing.interact_size = Vec2::new(42.0, 26.0);
        style.spacing.slider_width = 280.0;

        /* Ultra-sleek slim scrollbar (width 3px, floating overlay) */
        style.spacing.scroll.floating = true;
        style.spacing.scroll.bar_width = 3.0;
        style.spacing.scroll.floating_width = 3.0;
        style.spacing.scroll.floating_allocated_width = 0.0;
        style.spacing.scroll.bar_inner_margin = 0.0;
        style.spacing.scroll.bar_outer_margin = 0.0;
        style.spacing.scroll.handle_min_length = 24.0;
        style.spacing.scroll.dormant_background_opacity = 0.0;
        style.spacing.scroll.active_background_opacity = 0.0;
        style.spacing.scroll.interact_background_opacity = 0.0;
        style.spacing.scroll.dormant_handle_opacity = 0.0;
        style.spacing.scroll.active_handle_opacity = 0.5;
        style.spacing.scroll.interact_handle_opacity = 0.8;

        /* Custom font scale */
        style.text_styles.insert(TextStyle::Heading, font_semibold(22.0));
        style.text_styles.insert(TextStyle::Body, FontId::proportional(14.0));
        style.text_styles.insert(TextStyle::Button, FontId::proportional(13.5));
        style.text_styles.insert(TextStyle::Small, FontId::proportional(11.5));
    });

    /* Global UI scale factor (+15% larger for better ergonomics and high-DPI displays) */
    ctx.set_zoom_factor(1.15);
}
