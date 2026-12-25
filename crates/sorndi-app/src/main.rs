//! Thin eframe/egui desktop shell for SORNDI.

use sorndi_app::{app::SorndiApp, fonts};

fn main() -> eframe::Result {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "SornDi",
        options,
        Box::new(|cc| {
            fonts::install_thai_fonts(&cc.egui_ctx);
            Ok(Box::new(SorndiApp::load_default()))
        }),
    )
}
