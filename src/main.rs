#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod color;
mod favorites;
mod image_palette;
mod picker;
mod theme;

use eframe::egui;

fn load_app_icon() -> egui::IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))
        .expect("app icon")
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1080.0, 680.0])
            .with_min_inner_size([800.0, 520.0])
            .with_title("Color Tools")
            .with_decorations(false)
            .with_icon(load_app_icon()),
        ..Default::default()
    };
    eframe::run_native(
        "Color Tools",
        options,
        Box::new(|cc| Ok(Box::new(app::ColorToolsApp::new(cc)))),
    )
}
