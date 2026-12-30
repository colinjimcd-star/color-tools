use crate::color::{dominant_colors, rgb_to_hex, ColorEntry};
use eframe::egui::ColorImage;
use std::path::Path;

pub struct LoadedImage {
    pub name: String,
    pub preview: ColorImage,
    pub colors: Vec<ColorEntry>,
}

pub fn pick_path() -> Option<std::path::PathBuf> {
    rfd::FileDialog::new()
        .add_filter("图片", &["png", "jpg", "jpeg", "bmp"])
        .pick_file()
}

pub fn load(path: &Path) -> Result<LoadedImage, String> {
    let img = image::open(path).map_err(|e| format!("无法打开图片：{e}"))?;
    let name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("image")
        .to_owned();

    let work = img.thumbnail(320, 320).to_rgba8();
    let mut samples = Vec::new();
    let total = work.width() as usize * work.height() as usize;
    let step = (total / 8000).max(1);
    for (i, p) in work.pixels().enumerate() {
        if i % step != 0 || p[3] < 16 {
            continue;
        }
        samples.push([p[0], p[1], p[2]]);
    }
    if samples.is_empty() {
        return Err("图片没有可取样的像素".to_owned());
    }
    let colors = dominant_colors(&samples, 6)
        .into_iter()
        .enumerate()
        .map(|(i, rgb)| ColorEntry::from_rgb(format!("主色{}", i + 1), rgb_to_hex(rgb), rgb))
        .collect();

    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let scale = (480.0 / w as f32).min(280.0 / h as f32).min(1.0);
    let pw = (w as f32 * scale).round().max(1.0) as u32;
    let ph = (h as f32 * scale).round().max(1.0) as u32;
    let preview_buf =
        image::imageops::resize(&rgba, pw, ph, image::imageops::FilterType::Triangle);
    let preview = ColorImage::from_rgba_unmultiplied(
        [pw as usize, ph as usize],
        preview_buf.as_raw(),
    );

    Ok(LoadedImage {
        name,
        preview,
        colors,
    })
}
