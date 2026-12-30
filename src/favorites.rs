use crate::color::{parse_hex, rgb_to_lab, ColorEntry};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub const UNGROUPED: &str = "未分组";

#[derive(Clone, Serialize, Deserialize)]
pub struct Favorite {
    pub system: String,
    pub code: String,
    pub name: String,
    pub hex: String,
    #[serde(default)]
    pub group: String,
}

impl Favorite {
    pub fn from_entry(system: &str, entry: &ColorEntry) -> Self {
        Self {
            system: system.to_owned(),
            code: entry.code.clone(),
            name: entry.name.clone(),
            hex: entry.hex.clone(),
            group: String::new(),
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

#[derive(Serialize, Deserialize, Default)]
struct Persist {
    #[serde(default)]
    items: Vec<Favorite>,
    #[serde(default)]
    groups: Vec<String>,
}

pub fn load() -> (Vec<Favorite>, Vec<String>) {
    let path = store_path();
    let Ok(text) = fs::read_to_string(&path) else {
        return (Vec::new(), Vec::new());
    };
    if let Ok(items) = serde_json::from_str::<Vec<Favorite>>(&text) {
        return (items.clone(), merge_groups(&[], &items));
    }
    let Ok(p) = serde_json::from_str::<Persist>(&text) else {
        return (Vec::new(), Vec::new());
    };
    let groups = merge_groups(&p.groups, &p.items);
    (p.items, groups)
}

pub fn save(items: &[Favorite], groups: &[String]) {
    let path = store_path();
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let persist = Persist {
        items: items.to_vec(),
        groups: merge_groups(groups, items),
    };
    if let Ok(text) = serde_json::to_string_pretty(&persist) {
        let _ = fs::write(path, text);
    }
}

pub fn contains(items: &[Favorite], system: &str, code: &str) -> bool {
    items.iter().any(|f| f.system == system && f.code == code)
}

pub fn add(items: &mut Vec<Favorite>, groups: &[String], fav: Favorite) {
    if contains(items, &fav.system, &fav.code) {
        return;
    }
    items.push(fav);
    save(items, groups);
}

pub fn remove(items: &mut Vec<Favorite>, groups: &[String], system: &str, code: &str) {
    if let Some(i) = items
        .iter()
        .position(|f| f.system == system && f.code == code)
    {
        items.remove(i);
        save(items, groups);
    }
}

pub fn set_group(
    items: &mut Vec<Favorite>,
    groups: &[String],
    system: &str,
    code: &str,
    group: &str,
) {
    if let Some(f) = items
        .iter_mut()
        .find(|f| f.system == system && f.code == code)
    {
        f.group = group.trim().to_owned();
        save(items, groups);
    }
}

pub fn add_group(groups: &mut Vec<String>, items: &[Favorite], name: &str) -> bool {
    let name = name.trim();
    if name.is_empty() || name == UNGROUPED || name == "全部" {
        return false;
    }
    if groups.iter().any(|g| g == name) {
        return false;
    }
    groups.push(name.to_owned());
    *groups = merge_groups(groups, items);
    save(items, groups);
    true
}

pub fn delete_group(items: &mut Vec<Favorite>, groups: &mut Vec<String>, name: &str) {
    let name = name.trim();
    if name.is_empty() {
        return;
    }
    for f in items.iter_mut() {
        if f.group.trim() == name {
            f.group.clear();
        }
    }
    groups.retain(|g| g != name);
    save(items, groups);
}

/// Named groups: persisted list plus any still referenced by items.
pub fn named_groups(groups: &[String], items: &[Favorite]) -> Vec<String> {
    merge_groups(groups, items)
}

fn merge_groups(groups: &[String], items: &[Favorite]) -> Vec<String> {
    let mut names: Vec<String> = groups
        .iter()
        .map(|g| g.trim().to_owned())
        .filter(|s| !s.is_empty() && s != UNGROUPED && s != "全部")
        .collect();
    for f in items {
        let g = f.group.trim();
        if !g.is_empty() && g != UNGROUPED && g != "全部" && !names.iter().any(|n| n == g) {
            names.push(g.to_owned());
        }
    }
    names.sort();
    names.dedup();
    names
}

fn store_path() -> PathBuf {
    if cfg!(test) {
        return std::env::temp_dir().join("color-tools-test-favorites.json");
    }
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
        .unwrap_or_else(std::env::temp_dir);
    base.join("color-tools").join("favorites.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_group_field_defaults_empty() {
        let raw = r##"[{"system":"RAL","code":"RAL 5015","name":"","hex":"#2874B2"}]"##;
        let items: Vec<Favorite> = serde_json::from_str(raw).unwrap();
        assert_eq!(items[0].group, "");
        assert!(items[0].group.trim().is_empty());
    }

    #[test]
    fn persist_object_roundtrip_keeps_empty_groups() {
        let raw = r##"{"items":[],"groups":["品牌","UI"]}"##;
        let p: Persist = serde_json::from_str(raw).unwrap();
        assert!(p.items.is_empty());
        assert_eq!(merge_groups(&p.groups, &p.items), vec!["UI", "品牌"]);
    }

    #[test]
    fn named_groups_are_unique_and_sorted() {
        let items = vec![
            Favorite {
                system: "A".into(),
                code: "1".into(),
                name: String::new(),
                hex: "#000000".into(),
                group: "品牌".into(),
            },
            Favorite {
                system: "A".into(),
                code: "2".into(),
                name: String::new(),
                hex: "#111111".into(),
                group: String::new(),
            },
            Favorite {
                system: "A".into(),
                code: "3".into(),
                name: String::new(),
                hex: "#222222".into(),
                group: " 品牌 ".into(),
            },
            Favorite {
                system: "A".into(),
                code: "4".into(),
                name: String::new(),
                hex: "#333333".into(),
                group: "UI".into(),
            },
        ];
        assert_eq!(
            named_groups(&["品牌".into()], &items),
            vec!["UI".to_owned(), "品牌".to_owned()]
        );
    }

    #[test]
    fn delete_group_moves_items_to_ungrouped() {
        let mut items = vec![Favorite {
            system: "A".into(),
            code: "1".into(),
            name: String::new(),
            hex: "#000000".into(),
            group: "品牌".into(),
        }];
        let mut groups = vec!["品牌".to_owned(), "UI".to_owned()];
        delete_group(&mut items, &mut groups, "品牌");
        assert_eq!(items[0].group, "");
        assert_eq!(groups, vec!["UI".to_owned()]);
    }
}
