#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod color;
mod favorites;
mod image_palette;
mod picker;
mod theme;

use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1080.0, 680.0])
            .with_min_inner_size([800.0, 520.0])
            .with_title("Color Tools"),
        ..Default::default()
    };
    eframe::run_native(
        "Color Tools",
        options,
        Box::new(|cc| Ok(Box::new(app::ColorToolsApp::new(cc)))),
    )
}
