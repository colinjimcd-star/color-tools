use crate::color::{parse_hex, rgb_to_lab, ColorEntry};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Serialize, Deserialize)]
pub struct Favorite {
    pub system: String,
    pub code: String,
    pub name: String,
    pub hex: String,
}

impl Favorite {
    pub fn from_entry(system: &str, entry: &ColorEntry) -> Self {
        Self {
            system: system.to_owned(),
            code: entry.code.clone(),
            name: entry.name.clone(),
            hex: entry.hex.clone(),
        }
    }

    pub fn to_entry(&self) -> ColorEntry {
        let rgb = parse_hex(&self.hex).unwrap_or([128, 128, 128]);
        ColorEntry {
            code: self.code.clone(),
            name: self.name.clone(),
            hex: self.hex.clone(),
            lab: rgb_to_lab(rgb),
        }
    }

}

pub fn load() -> Vec<Favorite> {
    let path = store_path();
    let Ok(text) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    serde_json::from_str(&text).unwrap_or_default()
}

pub fn save(items: &[Favorite]) {
    let path = store_path();
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Ok(text) = serde_json::to_string_pretty(items) {
        let _ = fs::write(path, text);
    }
}

pub fn contains(items: &[Favorite], system: &str, code: &str) -> bool {
    items
        .iter()
        .any(|f| f.system == system && f.code == code)
}

pub fn toggle(items: &mut Vec<Favorite>, fav: Favorite) {
    if let Some(i) = items
        .iter()
        .position(|f| f.system == fav.system && f.code == fav.code)
    {
        items.remove(i);
    } else {
        items.push(fav);
    }
    save(items);
}

fn store_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
        .unwrap_or_else(std::env::temp_dir);
    base.join("color-tools").join("favorites.json")
}
