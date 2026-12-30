use eframe::egui::Color32;
use serde::Deserialize;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColorSystem {
    Pantone,
    Ral,
    Munsell,
    Ncs,
}

impl ColorSystem {
    pub const ALL: [Self; 4] = [Self::Pantone, Self::Ral, Self::Munsell, Self::Ncs];

    pub fn label(self) -> &'static str {
        match self {
            Self::Pantone => "PANTONE",
            Self::Ral => "RAL",
            Self::Munsell => "MUNSELL",
            Self::Ncs => "NCS",
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct ColorEntry {
    pub code: String,
    #[serde(default)]
    pub name: String,
    pub hex: String,
    #[serde(skip)]
    pub lab: [f32; 3],
}

impl ColorEntry {
    pub fn rgb(&self) -> Option<[u8; 3]> {
        parse_hex(&self.hex)
    }

    pub fn color32(&self) -> Color32 {
        match self.rgb() {
            Some([r, g, b]) => Color32::from_rgb(r, g, b),
            None => Color32::GRAY,
        }
    }

    pub fn from_rgb(code: impl Into<String>, name: impl Into<String>, rgb: [u8; 3]) -> Self {
        Self {
            code: code.into(),
            name: name.into(),
            hex: rgb_to_hex(rgb),
            lab: rgb_to_lab(rgb),
        }
    }
}

#[derive(Clone)]
pub struct Library {
    pub pantone: Vec<ColorEntry>,
    pub ral: Vec<ColorEntry>,
    pub munsell: Vec<ColorEntry>,
    pub ncs: Vec<ColorEntry>,
}

impl Library {
    pub fn load() -> Self {
        Self {
            pantone: parse_list(include_str!("../assets/colors/pantone.json")),
            ral: parse_list(include_str!("../assets/colors/ral.json")),
            munsell: parse_list(include_str!("../assets/colors/munsell.json")),
            ncs: parse_list(include_str!("../assets/colors/ncs.json")),
        }
    }

    pub fn get(&self, system: ColorSystem) -> &[ColorEntry] {
        match system {
            ColorSystem::Pantone => &self.pantone,
            ColorSystem::Ral => &self.ral,
            ColorSystem::Munsell => &self.munsell,
            ColorSystem::Ncs => &self.ncs,
        }
    }
}

fn parse_list(json: &str) -> Vec<ColorEntry> {
    let mut list: Vec<ColorEntry> = serde_json::from_str(json).expect("color json");
    for c in &mut list {
        if let Some(rgb) = parse_hex(&c.hex) {
            c.lab = rgb_to_lab(rgb);
        }
    }
    list
}

pub fn rgb_to_lab(rgb: [u8; 3]) -> [f32; 3] {
    let lin = |c: f32| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let r = lin(rgb[0] as f32 / 255.0);
    let g = lin(rgb[1] as f32 / 255.0);
    let b = lin(rgb[2] as f32 / 255.0);
    let x = (0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / 0.95047;
    let y = 0.2126729 * r + 0.7151522 * g + 0.0721750 * b;
    let z = (0.0193339 * r + 0.1191920 * g + 0.9503041 * b) / 1.08883;
    let f = |t: f32| {
        if t > 0.008856 {
            t.cbrt()
        } else {
            7.787 * t + 16.0 / 116.0
        }
    };
    let fx = f(x);
    let fy = f(y);
    let fz = f(z);
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// CIEDE2000 color difference. Same color is ~0.
pub fn ciede2000(lab1: [f32; 3], lab2: [f32; 3]) -> f32 {
    let (l1, a1, b1) = (lab1[0] as f64, lab1[1] as f64, lab1[2] as f64);
    let (l2, a2, b2) = (lab2[0] as f64, lab2[1] as f64, lab2[2] as f64);
    let k_l = 1.0;
    let k_c = 1.0;
    let k_h = 1.0;
    let c1 = (a1 * a1 + b1 * b1).sqrt();
    let c2 = (a2 * a2 + b2 * b2).sqrt();
    let c_bar = (c1 + c2) / 2.0;
    let c_bar7 = c_bar.powi(7);
    let g = 0.5 * (1.0 - (c_bar7 / (c_bar7 + 25.0_f64.powi(7))).sqrt());
    let a1p = (1.0 + g) * a1;
    let a2p = (1.0 + g) * a2;
    let c1p = (a1p * a1p + b1 * b1).sqrt();
    let c2p = (a2p * a2p + b2 * b2).sqrt();
    let h = |a: f64, b: f64| {
        if a == 0.0 && b == 0.0 {
            0.0
        } else {
            let mut h = b.atan2(a).to_degrees();
            if h < 0.0 {
                h += 360.0;
            }
            h
        }
    };
    let h1p = h(a1p, b1);
    let h2p = h(a2p, b2);
    let dl = l2 - l1;
    let dc = c2p - c1p;
    let dh = {
        let diff = h2p - h1p;
        if c1p * c2p == 0.0 {
            0.0
        } else if diff.abs() <= 180.0 {
            diff
        } else if diff > 180.0 {
            diff - 360.0
        } else {
            diff + 360.0
        }
    };
    let dh_p = 2.0 * (c1p * c2p).sqrt() * (dh.to_radians() / 2.0).sin();
    let l_bar = (l1 + l2) / 2.0;
    let c_bar_p = (c1p + c2p) / 2.0;
    let h_bar = if c1p * c2p == 0.0 {
        h1p + h2p
    } else if (h1p - h2p).abs() <= 180.0 {
        (h1p + h2p) / 2.0
    } else if h1p + h2p < 360.0 {
        (h1p + h2p + 360.0) / 2.0
    } else {
        (h1p + h2p - 360.0) / 2.0
    };
    let t = 1.0
        - 0.17 * (h_bar - 30.0).to_radians().cos()
        + 0.24 * (2.0 * h_bar).to_radians().cos()
        + 0.32 * (3.0 * h_bar + 6.0).to_radians().cos()
        - 0.20 * (4.0 * h_bar - 63.0).to_radians().cos();
    let sl = 1.0 + (0.015 * (l_bar - 50.0).powi(2)) / (20.0 + (l_bar - 50.0).powi(2)).sqrt();
    let sc = 1.0 + 0.045 * c_bar_p;
    let sh = 1.0 + 0.015 * c_bar_p * t;
    let dt = 30.0 * (-((h_bar - 275.0) / 25.0).powi(2)).exp();
    let c_bar_p7 = c_bar_p.powi(7);
    let rc = 2.0 * (c_bar_p7 / (c_bar_p7 + 25.0_f64.powi(7))).sqrt();
    let rt = -rc * (2.0 * dt).to_radians().sin();
    let d_e = ((dl / (k_l * sl)).powi(2)
        + (dc / (k_c * sc)).powi(2)
        + (dh_p / (k_h * sh)).powi(2)
        + rt * (dc / (k_c * sc)) * (dh_p / (k_h * sh)))
        .sqrt();
    d_e as f32
}

#[derive(Clone)]
pub struct MatchHit {
    pub system: ColorSystem,
    pub entry: ColorEntry,
    pub delta_e: f32,
}

pub fn nearest_in_system(colors: &[ColorEntry], lab: [f32; 3], n: usize) -> Vec<(ColorEntry, f32)> {
    let mut hits: Vec<(ColorEntry, f32)> = colors
        .iter()
        .map(|c| (c.clone(), ciede2000(lab, c.lab)))
        .collect();
    hits.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    hits.truncate(n.max(1));
    hits
}

pub fn nearest_all(lib: &Library, rgb: [u8; 3], n_per_system: usize) -> Vec<MatchHit> {
    let lab = rgb_to_lab(rgb);
    let mut out = Vec::new();
    for sys in ColorSystem::ALL {
        for (entry, d) in nearest_in_system(lib.get(sys), lab, n_per_system) {
            out.push(MatchHit {
                system: sys,
                entry,
                delta_e: d,
            });
        }
    }
    out
}

/// Nearest official colors in every system except `source`.
pub fn nearest_cross(
    lib: &Library,
    source: ColorSystem,
    rgb: [u8; 3],
    n_per_system: usize,
) -> Vec<MatchHit> {
    nearest_all(lib, rgb, n_per_system)
        .into_iter()
        .filter(|h| h.system != source)
        .collect()
}

/// Search official codes / names. Lower score is a better match.
pub fn find_by_query(lib: &Library, query: &str, limit: usize) -> Vec<(ColorSystem, ColorEntry)> {
    let q = query.trim().to_lowercase();
    if q.is_empty() || limit == 0 {
        return Vec::new();
    }
    let mut scored: Vec<(u8, ColorSystem, ColorEntry)> = Vec::new();
    for sys in ColorSystem::ALL {
        for c in lib.get(sys) {
            let code = c.code.to_lowercase();
            let name = c.name.to_lowercase();
            let score = if code == q {
                0
            } else if code.starts_with(&q) {
                1
            } else if code.contains(&q) {
                2
            } else if !name.is_empty() && name.contains(&q) {
                3
            } else {
                continue;
            };
            scored.push((score, sys, c.clone()));
        }
    }
    scored.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.2.code.cmp(&b.2.code)));
    scored.truncate(limit);
    scored.into_iter().map(|(_, sys, c)| (sys, c)).collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CvdKind {
    None,
    Protanopia,
    Deuteranopia,
    Tritanopia,
}

impl CvdKind {
    pub const ALL: [Self; 4] = [
        Self::None,
        Self::Protanopia,
        Self::Deuteranopia,
        Self::Tritanopia,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "无",
            Self::Protanopia => "红色盲",
            Self::Deuteranopia => "绿色盲",
            Self::Tritanopia => "蓝色盲",
        }
    }
}

/// sRGB matrix simulation (classic daltonize coefficients).
pub fn simulate_cvd(rgb: [u8; 3], kind: CvdKind) -> [u8; 3] {
    let m = match kind {
        CvdKind::None => return rgb,
        CvdKind::Protanopia => [
            [0.567, 0.433, 0.0],
            [0.558, 0.442, 0.0],
            [0.0, 0.242, 0.758],
        ],
        CvdKind::Deuteranopia => [
            [0.625, 0.375, 0.0],
            [0.700, 0.300, 0.0],
            [0.0, 0.300, 0.700],
        ],
        CvdKind::Tritanopia => [
            [0.950, 0.050, 0.0],
            [0.0, 0.433, 0.567],
            [0.0, 0.475, 0.525],
        ],
    };
    let r = rgb[0] as f32 / 255.0;
    let g = rgb[1] as f32 / 255.0;
    let b = rgb[2] as f32 / 255.0;
    let out = |row: [f32; 3]| {
        (row[0] * r + row[1] * g + row[2] * b)
            .clamp(0.0, 1.0)
            .mul_add(255.0, 0.0)
            .round() as u8
    };
    [out(m[0]), out(m[1]), out(m[2])]
}

/// k-means on sampled RGB pixels, largest clusters first.
pub fn dominant_colors(pixels: &[[u8; 3]], k: usize) -> Vec<[u8; 3]> {
    if pixels.is_empty() || k == 0 {
        return Vec::new();
    }
    let k = k.min(pixels.len()).min(8);
    let mut centers: Vec<[f32; 3]> = (0..k)
        .map(|i| {
            let p = pixels[i * (pixels.len() - 1) / (k.max(1) - 1).max(1)];
            [p[0] as f32, p[1] as f32, p[2] as f32]
        })
        .collect();
    if k == 1 {
        centers[0] = [
            pixels[0][0] as f32,
            pixels[0][1] as f32,
            pixels[0][2] as f32,
        ];
    }
    let mut assign = vec![0usize; pixels.len()];
    for _ in 0..12 {
        for (i, p) in pixels.iter().enumerate() {
            let mut best = 0;
            let mut best_d = f32::MAX;
            for (ci, c) in centers.iter().enumerate() {
                let d = (p[0] as f32 - c[0]).powi(2)
                    + (p[1] as f32 - c[1]).powi(2)
                    + (p[2] as f32 - c[2]).powi(2);
                if d < best_d {
                    best_d = d;
                    best = ci;
                }
            }
            assign[i] = best;
        }
        let mut sum = vec![[0.0f32; 3]; k];
        let mut cnt = vec![0u32; k];
        for (i, p) in pixels.iter().enumerate() {
            let a = assign[i];
            sum[a][0] += p[0] as f32;
            sum[a][1] += p[1] as f32;
            sum[a][2] += p[2] as f32;
            cnt[a] += 1;
        }
        for ci in 0..k {
            if cnt[ci] > 0 {
                let n = cnt[ci] as f32;
                centers[ci] = [sum[ci][0] / n, sum[ci][1] / n, sum[ci][2] / n];
            }
        }
    }
    let mut ranked: Vec<(u32, [u8; 3])> = (0..k)
        .map(|ci| {
            let cnt = assign.iter().filter(|a| **a == ci).count() as u32;
            (
                cnt,
                [
                    centers[ci][0].round().clamp(0.0, 255.0) as u8,
                    centers[ci][1].round().clamp(0.0, 255.0) as u8,
                    centers[ci][2].round().clamp(0.0, 255.0) as u8,
                ],
            )
        })
        .filter(|(cnt, _)| *cnt > 0)
        .collect();
    ranked.sort_by(|a, b| b.0.cmp(&a.0));
    let mut out = Vec::new();
    for (_, rgb) in ranked {
        if out.iter().all(|p: &[u8; 3]| {
            (p[0] as i16 - rgb[0] as i16).abs()
                + (p[1] as i16 - rgb[1] as i16).abs()
                + (p[2] as i16 - rgb[2] as i16).abs()
                > 12
        }) {
            out.push(rgb);
        }
    }
    out
}

pub fn relative_luminance(rgb: [u8; 3]) -> f32 {
    let lin = |c: f32| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(rgb[0] as f32 / 255.0)
        + 0.7152 * lin(rgb[1] as f32 / 255.0)
        + 0.0722 * lin(rgb[2] as f32 / 255.0)
}

pub fn contrast_ratio(a: [u8; 3], b: [u8; 3]) -> f32 {
    let (l1, l2) = (relative_luminance(a), relative_luminance(b));
    let (hi, lo) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

pub fn wcag_pass(ratio: f32, min: f32) -> bool {
    ratio + 1e-4 >= min
}

pub struct ExportItem {
    pub label: &'static str,
    pub text: String,
}

pub fn export_snippets(hex: &str, rgb: [u8; 3]) -> Vec<ExportItem> {
    let (r, g, b) = (rgb[0], rgb[1], rgb[2]);
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;
    vec![
        ExportItem {
            label: "HEX",
            text: hex.to_string(),
        },
        ExportItem {
            label: "CSS rgb",
            text: format!("rgb({r}, {g}, {b})"),
        },
        ExportItem {
            label: "CSS",
            text: format!("color: {hex};"),
        },
        ExportItem {
            label: "Swift",
            text: format!("UIColor(red: {rf:.3}, green: {gf:.3}, blue: {bf:.3}, alpha: 1)"),
        },
        ExportItem {
            label: "Android",
            text: format!("Color.parseColor(\"{hex}\")"),
        },
    ]
}

pub fn parse_hex(input: &str) -> Option<[u8; 3]> {
    let s = input.trim().trim_start_matches('#');
    match s.len() {
        3 => {
            let b = s.as_bytes();
            if !b.iter().all(is_hex) {
                return None;
            }
            Some([nibble(b[0]) * 17, nibble(b[1]) * 17, nibble(b[2]) * 17])
        }
        6 => {
            let b = s.as_bytes();
            if !b.iter().all(is_hex) {
                return None;
            }
            Some([
                (nibble(b[0]) << 4) | nibble(b[1]),
                (nibble(b[2]) << 4) | nibble(b[3]),
                (nibble(b[4]) << 4) | nibble(b[5]),
            ])
        }
        _ => None,
    }
}

fn is_hex(b: &u8) -> bool {
    matches!(*b, b'0'..=b'9' | b'a'..=b'f' | b'A'..=b'F')
}

fn nibble(b: u8) -> u8 {
    match b {
        b'0'..=b'9' => b - b'0',
        b'a'..=b'f' => b - b'a' + 10,
        b'A'..=b'F' => b - b'A' + 10,
        _ => 0,
    }
}

pub fn rgb_to_hex(rgb: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
}

/// Returns H in 0..360, S and L in 0..1.
pub fn rgb_to_hsl(rgb: [u8; 3]) -> (f32, f32, f32) {
    let r = rgb[0] as f32 / 255.0;
    let g = rgb[1] as f32 / 255.0;
    let b = rgb[2] as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) / 2.0;
    if (max - min).abs() < f32::EPSILON {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = if (max - r).abs() < f32::EPSILON {
        let v = (g - b) / d + if g < b { 6.0 } else { 0.0 };
        v / 6.0
    } else if (max - g).abs() < f32::EPSILON {
        ((b - r) / d + 2.0) / 6.0
    } else {
        ((r - g) / d + 4.0) / 6.0
    };
    (h * 360.0, s, l)
}

pub fn hsl_to_rgb(h: f32, s: f32, l: f32) -> [u8; 3] {
    let h = ((h % 360.0) + 360.0) % 360.0;
    let s = s.clamp(0.0, 1.0);
    let l = l.clamp(0.0, 1.0);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = h / 60.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r1, g1, b1) = match hp as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    [
        ((r1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b1 + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}

pub fn hsl_label(rgb: [u8; 3]) -> String {
    let (h, s, l) = rgb_to_hsl(rgb);
    format!("{:.0}°, {:.0}%, {:.0}%", h, s * 100.0, l * 100.0)
}

pub fn rgb_label(rgb: [u8; 3]) -> String {
    format!("{}, {}, {}", rgb[0], rgb[1], rgb[2])
}

#[derive(Clone)]
pub struct Harmony {
    pub complementary: Vec<ColorEntry>,
    pub analogous: Vec<ColorEntry>,
    pub triadic: Vec<ColorEntry>,
    pub scale: Vec<ColorEntry>,
}

pub fn harmony_from_hex(input: &str) -> Option<Harmony> {
    let rgb = parse_hex(input)?;
    let (h, s, l) = rgb_to_hsl(rgb);
    let mk = |code: &str, name: &str, hh: f32, ss: f32, ll: f32| {
        ColorEntry::from_rgb(code, name, hsl_to_rgb(hh, ss, ll))
    };
    Some(Harmony {
        complementary: vec![
            ColorEntry::from_rgb("原色", "", rgb),
            mk("互补", "", h + 180.0, s, l),
        ],
        analogous: vec![
            mk("-30°", "", h - 30.0, s, l),
            ColorEntry::from_rgb("原色", "", rgb),
            mk("+30°", "", h + 30.0, s, l),
        ],
        triadic: vec![
            ColorEntry::from_rgb("原色", "", rgb),
            mk("+120°", "", h + 120.0, s, l),
            mk("-120°", "", h + 240.0, s, l),
        ],
        scale: (0..9)
            .map(|i| {
                let li = 0.92 - i as f32 * 0.10;
                mk(&format!("L{:.0}", li * 100.0), "", h, s, li)
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_short_and_long() {
        assert_eq!(parse_hex("#3bf"), Some([0x33, 0xbb, 0xff]));
        assert_eq!(parse_hex("3B82F6"), Some([0x3b, 0x82, 0xf6]));
        assert_eq!(parse_hex("zzz"), None);
    }

    #[test]
    fn roundtrip_gray() {
        let rgb = hsl_to_rgb(0.0, 0.0, 0.5);
        assert!((rgb[0] as i16 - 128).abs() <= 1);
    }

    #[test]
    fn library_has_four_systems() {
        let lib = Library::load();
        assert!(lib.pantone.len() > 3000);
        assert!(lib.ral.len() > 200);
        assert!(lib.ncs.len() > 1900);
        assert!(lib.munsell.len() > 2700);
        assert!(parse_hex(&lib.pantone[0].hex).is_some());
    }

    #[test]
    fn harmony_has_expected_sizes() {
        let h = harmony_from_hex("#3B82F6").unwrap();
        assert_eq!(h.complementary.len(), 2);
        assert_eq!(h.analogous.len(), 3);
        assert_eq!(h.triadic.len(), 3);
        assert_eq!(h.scale.len(), 9);
    }

    #[test]
    fn ciede2000_same_color_is_zero() {
        let lab = rgb_to_lab([59, 130, 246]);
        assert!(ciede2000(lab, lab) < 1e-4);
    }

    #[test]
    fn contrast_black_white() {
        let r = contrast_ratio([0, 0, 0], [255, 255, 255]);
        assert!((r - 21.0).abs() < 0.05);
        assert!(wcag_pass(r, 7.0));
    }

    #[test]
    fn nearest_finds_library_self() {
        let lib = Library::load();
        let sample = &lib.ral[10];
        let rgb = sample.rgb().unwrap();
        let hits = nearest_in_system(&lib.ral, rgb_to_lab(rgb), 1);
        assert_eq!(hits[0].0.code, sample.code);
        assert!(hits[0].1 < 0.5);
    }

    #[test]
    fn find_by_query_hits_official_code() {
        let lib = Library::load();
        let sample = &lib.ral[10];
        let hits = find_by_query(&lib, &sample.code, 8);
        assert!(hits.iter().any(|(sys, c)| *sys == ColorSystem::Ral && c.code == sample.code));
    }

    #[test]
    fn nearest_cross_skips_source_system() {
        let lib = Library::load();
        let sample = &lib.ral[10];
        let rgb = sample.rgb().unwrap();
        let hits = nearest_cross(&lib, ColorSystem::Ral, rgb, 1);
        assert!(hits.iter().all(|h| h.system != ColorSystem::Ral));
        assert_eq!(hits.len(), 3);
    }

    #[test]
    fn cvd_none_is_identity() {
        let rgb = [59, 130, 246];
        assert_eq!(simulate_cvd(rgb, CvdKind::None), rgb);
        let pro = simulate_cvd([255, 0, 0], CvdKind::Protanopia);
        assert!(pro[0] < 255 || pro[1] > 0);
    }

    #[test]
    fn dominant_colors_uniform_image() {
        let pixels = vec![[40, 80, 120]; 64];
        let got = dominant_colors(&pixels, 3);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0], [40, 80, 120]);
    }
}
