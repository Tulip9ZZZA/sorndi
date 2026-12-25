//! Bundled Thai font registration and headless glyph-coverage check.

use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily, FontId};

/// Font key registered in egui's `FontDefinitions`.
pub const THAI_FONT_NAME: &str = "NotoSansThai-Regular";

/// Hinted Noto Sans Thai TTF (SIL OFL 1.1) bundled so old school PCs render Thai offline.
pub const THAI_FONT_BYTES: &[u8] = include_bytes!("../../../assets/fonts/NotoSansThai-Regular.ttf");

/// Builds `FontDefinitions` with bundled `NotoSansThai-Regular` installed as fallback
/// for both `Proportional` and `Monospace` families.
pub fn build_font_definitions() -> FontDefinitions {
    let mut defs = FontDefinitions::default();
    defs.font_data.insert(
        THAI_FONT_NAME.to_owned(),
        Arc::new(FontData::from_static(THAI_FONT_BYTES)),
    );
    defs.families
        .entry(FontFamily::Proportional)
        .or_default()
        .push(THAI_FONT_NAME.to_owned());
    defs.families
        .entry(FontFamily::Monospace)
        .or_default()
        .push(THAI_FONT_NAME.to_owned());
    defs
}

/// Installs the bundled Thai fallback font into an `egui::Context`.
pub fn install_thai_fonts(ctx: &egui::Context) {
    ctx.set_fonts(build_font_definitions());
}

/// Returns any non-whitespace characters in `text` that lack a glyph in `family`.
pub fn missing_glyphs(ctx: &egui::Context, family: FontFamily, text: &str) -> Vec<char> {
    let font_id = FontId::new(16.0, family);
    ctx.fonts_mut(|fonts| {
        text.chars()
            .filter(|ch| !ch.is_whitespace() && !fonts.has_glyph(&font_id, *ch))
            .collect()
    })
}
