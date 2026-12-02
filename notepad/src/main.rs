#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod document;
mod search;
mod syntax;
mod transforms;

use app::NotepadApp;
use eframe::egui;
use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let initial_files: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();

    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../../assets/icons/fastNotepad.png"))
        .expect("valid fastNotepad icon");

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1040.0, 720.0])
            .with_min_inner_size([480.0, 320.0])
            .with_decorations(false)
            .with_drag_and_drop(true)
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(
        "fastNotepad",
        options,
        Box::new(move |cc| Ok(Box::new(NotepadApp::new(cc, initial_files)))),
    )
}
