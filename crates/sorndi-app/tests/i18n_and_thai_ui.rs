use sorndi_app::fonts::{install_thai_fonts, missing_glyphs};
use sorndi_app::i18n::{EN_STRINGS, Lang, TH_STRINGS, t};
use std::collections::BTreeSet;

#[test]
fn i18n_en_th_key_parity() {
    let en_keys: BTreeSet<&str> = EN_STRINGS.iter().map(|(k, _)| *k).collect();
    let th_keys: BTreeSet<&str> = TH_STRINGS.iter().map(|(k, _)| *k).collect();
    assert_eq!(
        en_keys, th_keys,
        "EN and TH i18n tables must have identical keys"
    );
    assert_eq!(
        EN_STRINGS.len(),
        en_keys.len(),
        "duplicate keys in EN_STRINGS"
    );
    assert_eq!(
        TH_STRINGS.len(),
        th_keys.len(),
        "duplicate keys in TH_STRINGS"
    );

    for k in &en_keys {
        assert!(!t(Lang::En, k).is_empty(), "empty EN translation for {k}");
        assert!(!t(Lang::Th, k).is_empty(), "empty TH translation for {k}");
    }
}

#[test]
fn all_thai_ui_strings_have_glyphs() {
    let ctx = egui::Context::default();
    install_thai_fonts(&ctx);
    let mut out = ctx.run_ui(egui::RawInput::default(), |_| {});
    out.textures_delta.clear();

    let combined: String = TH_STRINGS
        .iter()
        .map(|(_, v)| *v)
        .collect::<Vec<_>>()
        .join(" ");

    let missing_prop = missing_glyphs(&ctx, egui::FontFamily::Proportional, &combined);
    let missing_mono = missing_glyphs(&ctx, egui::FontFamily::Monospace, &combined);

    assert!(
        missing_prop.is_empty(),
        "Proportional family missing Thai UI glyphs: {missing_prop:?}"
    );
    assert!(
        missing_mono.is_empty(),
        "Monospace family missing Thai UI glyphs: {missing_mono:?}"
    );
}
