#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod app;
mod calc;
mod hotkey;
mod indexer;
mod matcher;

use app::FastSearchApp;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../../assets/icons/fastSearch.png"))
        .expect("valid fastSearch icon");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([860.0, 520.0])
            .with_position([16.0, 16.0])
            .with_resizable(false)
            .with_decorations(false)
            .with_always_on_top()
            .with_transparent(true)
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(
        "fastSearch",
        options,
        Box::new(|cc| Ok(Box::new(FastSearchApp::new(cc)))),
    )
}
