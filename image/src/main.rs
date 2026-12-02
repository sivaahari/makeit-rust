#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod loader;

use app::FastImageApp;
use eframe::egui;
use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let initial_file = std::env::args_os().nth(1).map(PathBuf::from);

    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../../assets/icons/fastImage.png"))
        .expect("valid fastImage icon");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1080.0, 740.0])
            .with_min_inner_size([420.0, 300.0])
            .with_decorations(false)
            .with_drag_and_drop(true)
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(
        "fastImage",
        options,
        Box::new(move |cc| Ok(Box::new(FastImageApp::new(cc, initial_file)))),
    )
}
