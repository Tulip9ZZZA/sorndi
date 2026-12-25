//! Headless glyph-coverage tests proving Thai renders in both egui font families.

use egui::FontFamily;
use sorndi_app::fonts::{install_thai_fonts, missing_glyphs};

const THAI_SAMPLE: &str = "สวัสดีครับ ๑๒๓";

fn run_headless_pass(ctx: &egui::Context) {
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        ui.label(THAI_SAMPLE);
    });
    // Headless test has no renderer to upload texture deltas.
    out.textures_delta.clear();
}

#[test]
fn default_egui_fonts_lack_thai_glyphs() {
    let ctx = egui::Context::default();
    run_headless_pass(&ctx);

    let prop_missing = missing_glyphs(&ctx, FontFamily::Proportional, THAI_SAMPLE);
    let mono_missing = missing_glyphs(&ctx, FontFamily::Monospace, THAI_SAMPLE);

    assert!(
        !prop_missing.is_empty(),
        "expected default egui Proportional font to miss Thai glyphs"
    );
    assert!(
        !mono_missing.is_empty(),
        "expected default egui Monospace font to miss Thai glyphs"
    );
}

#[test]
fn bundled_thai_font_covers_sample_in_both_families() {
    let ctx = egui::Context::default();
    install_thai_fonts(&ctx);
    run_headless_pass(&ctx);

    let prop_missing = missing_glyphs(&ctx, FontFamily::Proportional, THAI_SAMPLE);
    let mono_missing = missing_glyphs(&ctx, FontFamily::Monospace, THAI_SAMPLE);

    assert!(
        prop_missing.is_empty(),
        "missing Thai glyphs in Proportional family: {prop_missing:?}"
    );
    assert!(
        mono_missing.is_empty(),
        "missing Thai glyphs in Monospace family: {mono_missing:?}"
    );
}
