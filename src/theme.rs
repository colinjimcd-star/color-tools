use eframe::egui::{
    self, Color32, CornerRadius, FontFamily, FontId, Frame, Margin, RichText, Stroke, StrokeKind,
    TextStyle, Vec2,
};

/// 8px-grid spacing and sizing tokens.
pub struct Spacing;

impl Spacing {
    pub const XS: f32 = 4.0;
    pub const SM: f32 = 8.0;
    pub const MD: f32 = 12.0;
    pub const LG: f32 = 16.0;
    pub const CARD_PADDING: f32 = 16.0;
    pub const CARD_ROUNDING: f32 = 8.0;
    pub const CONTROL_ROUNDING: f32 = 6.0;
    pub const BTN_HEIGHT: f32 = 32.0;
    pub const SIDEBAR_W: f32 = 196.0;
    pub const SWATCH_W: f32 = 88.0;
    pub const SWATCH_H: f32 = 56.0;
    pub const ROW_H: f32 = 82.0;
}

/// Semantic color tokens. Widgets read via `ThemeTokens::of(ui.visuals())`.
#[derive(Debug, Clone, Copy)]
pub struct ThemeTokens {
    pub bg_primary: Color32,
    pub bg_secondary: Color32,
    pub bg_elevated: Color32,
    pub text_primary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub border: Color32,
    pub danger: Color32,
    pub success: Color32,
    pub accent_soft: Color32,
    pub on_accent: Color32,
    pub hover_bg: Color32,
}

impl ThemeTokens {
    pub const DARK: Self = Self {
        bg_primary: Color32::from_rgb(22, 24, 29),
        bg_secondary: Color32::from_rgb(28, 31, 38),
        bg_elevated: Color32::from_rgb(33, 37, 46),
        text_primary: Color32::from_rgb(236, 240, 246),
        text_muted: Color32::from_rgb(148, 160, 180),
        accent: Color32::from_rgb(49, 120, 246),
        accent_hover: Color32::from_rgb(74, 140, 255),
        border: Color32::from_rgb(52, 58, 72),
        danger: Color32::from_rgb(248, 113, 113),
        success: Color32::from_rgb(52, 211, 153),
        accent_soft: Color32::from_rgb(34, 47, 70),
        on_accent: Color32::WHITE,
        hover_bg: Color32::from_rgb(42, 47, 58),
    };

    pub const LIGHT: Self = Self {
        bg_primary: Color32::from_rgb(243, 245, 249),
        bg_secondary: Color32::from_rgb(235, 238, 245),
        bg_elevated: Color32::from_rgb(255, 255, 255),
        text_primary: Color32::from_rgb(24, 30, 42),
        text_muted: Color32::from_rgb(100, 112, 132),
        accent: Color32::from_rgb(37, 99, 235),
        accent_hover: Color32::from_rgb(59, 130, 246),
        border: Color32::from_rgb(214, 220, 232),
        danger: Color32::from_rgb(220, 38, 38),
        success: Color32::from_rgb(22, 163, 74),
        accent_soft: Color32::from_rgb(219, 232, 254),
        on_accent: Color32::WHITE,
        hover_bg: Color32::from_rgb(224, 230, 242),
    };

    pub fn of(visuals: &egui::Visuals) -> Self {
        if visuals.dark_mode {
            Self::DARK
        } else {
            Self::LIGHT
        }
    }
}

pub fn build_visuals(dark_mode: bool) -> egui::Visuals {
    let t = if dark_mode {
        ThemeTokens::DARK
    } else {
        ThemeTokens::LIGHT
    };
    let mut v = if dark_mode {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    v.panel_fill = t.bg_primary;
    v.window_fill = t.bg_elevated;
    v.window_stroke = Stroke::new(1.0_f32, t.border);
    v.window_corner_radius = CornerRadius::same(Spacing::CARD_ROUNDING as u8);
    v.extreme_bg_color = t.bg_secondary;
    v.faint_bg_color = t.bg_elevated;
    v.override_text_color = Some(t.text_primary);
    v.selection.bg_fill = t.accent_soft;
    v.selection.stroke = Stroke::new(1.5_f32, t.accent);
    v.hyperlink_color = t.accent;
    v.error_fg_color = t.danger;
    v.warn_fg_color = t.accent_hover;

    let ctrl_r = CornerRadius::same(Spacing::CONTROL_ROUNDING as u8);

    v.widgets.noninteractive.bg_fill = t.bg_elevated;
    v.widgets.noninteractive.weak_bg_fill = t.bg_elevated;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, t.border);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, t.text_primary);
    v.widgets.noninteractive.corner_radius = ctrl_r;

    v.widgets.inactive.bg_fill = t.bg_secondary;
    v.widgets.inactive.weak_bg_fill = t.bg_secondary;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, t.border);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, t.text_primary);
    v.widgets.inactive.corner_radius = ctrl_r;

    v.widgets.hovered.bg_fill = t.hover_bg;
    v.widgets.hovered.weak_bg_fill = t.hover_bg;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, t.accent);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, t.text_primary);
    v.widgets.hovered.corner_radius = ctrl_r;

    v.widgets.active.bg_fill = t.accent;
    v.widgets.active.weak_bg_fill = t.accent;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, t.accent_hover);
    v.widgets.active.fg_stroke = Stroke::new(1.0_f32, t.on_accent);
    v.widgets.active.corner_radius = ctrl_r;

    v.widgets.open.bg_fill = t.hover_bg;
    v.widgets.open.bg_stroke = Stroke::new(1.0_f32, t.accent);
    v.widgets.open.corner_radius = ctrl_r;

    v
}

pub fn text_style_subheading() -> TextStyle {
    TextStyle::Name("Subheading".into())
}

pub fn text_style_caption() -> TextStyle {
    TextStyle::Name("Caption".into())
}

/// Apply visuals + style once at init / theme switch. Do not call every frame.
pub fn apply_theme(ctx: &egui::Context, dark_mode: bool) {
    ctx.set_theme(if dark_mode {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });

    let mut style = (*ctx.style()).clone();
    style.text_styles = [
        (
            TextStyle::Heading,
            FontId::new(19.0, FontFamily::Proportional),
        ),
        (
            text_style_subheading(),
            FontId::new(15.5, FontFamily::Proportional),
        ),
        (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
        (
            TextStyle::Button,
            FontId::new(14.0, FontFamily::Proportional),
        ),
        (
            TextStyle::Monospace,
            FontId::new(12.5, FontFamily::Monospace),
        ),
        (
            text_style_caption(),
            FontId::new(12.0, FontFamily::Proportional),
        ),
        (TextStyle::Small, FontId::new(12.0, FontFamily::Proportional)),
    ]
    .into();

    style.spacing.item_spacing = Vec2::new(Spacing::SM, Spacing::SM);
    style.spacing.button_padding = Vec2::new(Spacing::MD, 6.0);
    style.spacing.interact_size = Vec2::new(40.0, 28.0);
    style.spacing.window_margin = Margin::same(16);
    style.spacing.indent = Spacing::LG;
    style.spacing.scroll.bar_width = Spacing::SM;

    let visuals = build_visuals(dark_mode);
    style.visuals = visuals.clone();
    ctx.set_style(style);
    ctx.set_visuals(visuals);
}

pub fn card<R>(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let t = ThemeTokens::of(ui.visuals());
    Frame::NONE
        .fill(t.bg_elevated)
        .stroke(Stroke::new(1.0_f32, t.border))
        .corner_radius(Spacing::CARD_ROUNDING)
        .inner_margin(Spacing::CARD_PADDING)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui)
        })
        .inner
}

pub fn section_header(ui: &mut egui::Ui, title: &str) {
    let t = ThemeTokens::of(ui.visuals());
    ui.label(
        RichText::new(title.to_uppercase())
            .text_style(TextStyle::Small)
            .strong()
            .color(t.text_muted),
    );
    ui.add_space(Spacing::XS);
    let (line_rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().hline(
        line_rect.x_range(),
        line_rect.center().y,
        Stroke::new(1.0_f32, t.border),
    );
    ui.add_space(Spacing::SM);
}

pub fn section_card<R>(
    ui: &mut egui::Ui,
    title: &str,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    card(ui, |ui| {
        section_header(ui, title);
        add_contents(ui)
    })
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 {
        (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8
    };
    Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

fn darken_color(c: Color32, factor: f32) -> Color32 {
    let scale = (1.0 - factor).clamp(0.0, 1.0);
    Color32::from_rgba_unmultiplied(
        (c.r() as f32 * scale).round() as u8,
        (c.g() as f32 * scale).round() as u8,
        (c.b() as f32 * scale).round() as u8,
        c.a(),
    )
}

pub fn paint_focus_ring(ui: &egui::Ui, rect: egui::Rect, rounding: f32) {
    let t = ThemeTokens::of(ui.visuals());
    ui.painter().rect_stroke(
        rect.expand(1.5),
        CornerRadius::same((rounding + 1.5) as u8),
        Stroke::new(2.0_f32, t.accent),
        StrokeKind::Outside,
    );
}

pub fn primary_action_button(
    ui: &mut egui::Ui,
    enabled: bool,
    is_loading: bool,
    idle_label: &str,
    loading_label: &str,
) -> egui::Response {
    let t = ThemeTokens::of(ui.visuals());
    let interactive = enabled && !is_loading;
    let label = if is_loading { loading_label } else { idle_label };
    let font = ui.style().text_styles[&TextStyle::Button].clone();
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, t.on_accent);
    let spinner_space = if is_loading { 22.0 } else { 0.0 };
    let desired_w = (galley.size().x + spinner_space + Spacing::LG * 2.0).max(120.0);
    let desired = Vec2::new(desired_w, Spacing::BTN_HEIGHT);
    let sense = if interactive {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(desired, sense);

    let hover_t = ui.ctx().animate_bool_with_time(
        response.id.with("hover"),
        interactive && response.hovered(),
        0.12,
    );
    let pressed = interactive && response.is_pointer_button_down_on();
    let paint_rect = if pressed { rect.shrink(1.0) } else { rect };
    let fill = if is_loading {
        darken_color(t.accent, 0.15)
    } else if !enabled {
        t.border
    } else if pressed {
        darken_color(t.accent, 0.18)
    } else {
        lerp_color(t.accent, t.accent_hover, hover_t)
    };

    ui.painter().rect_filled(
        paint_rect,
        CornerRadius::same(Spacing::CONTROL_ROUNDING as u8),
        fill,
    );
    if interactive && response.has_focus() {
        paint_focus_ring(ui, paint_rect, Spacing::CONTROL_ROUNDING);
    }
    if interactive && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let content_w = galley.size().x + spinner_space;
    let start_x = paint_rect.center().x - content_w * 0.5;
    if is_loading {
        let spin_rect = egui::Rect::from_center_size(
            egui::pos2(start_x + 7.0, paint_rect.center().y),
            Vec2::splat(14.0),
        );
        egui::Spinner::new()
            .size(14.0)
            .color(t.on_accent)
            .paint_at(ui, spin_rect);
    }
    let text_pos = egui::pos2(
        start_x + spinner_space,
        paint_rect.center().y - galley.size().y * 0.5,
    );
    ui.painter().galley(text_pos, galley, t.on_accent);
    response
}

pub fn secondary_button(
    ui: &mut egui::Ui,
    enabled: bool,
    label: &str,
    min_width: f32,
) -> egui::Response {
    let t = ThemeTokens::of(ui.visuals());
    let font = ui.style().text_styles[&TextStyle::Button].clone();
    let text_color = if enabled { t.text_primary } else { t.text_muted };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, text_color);
    let desired_w = (galley.size().x + Spacing::LG * 2.0).max(min_width);
    let desired = Vec2::new(desired_w, Spacing::BTN_HEIGHT);
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(desired, sense);
    let hover_t = ui.ctx().animate_bool_with_time(
        response.id.with("hover"),
        enabled && response.hovered(),
        0.12,
    );
    let pressed = enabled && response.is_pointer_button_down_on();
    let paint_rect = if pressed { rect.shrink(1.0) } else { rect };
    let fill = if !enabled {
        t.bg_secondary
    } else if pressed {
        darken_color(t.hover_bg, 0.12)
    } else {
        lerp_color(t.bg_secondary, t.hover_bg, hover_t)
    };
    let stroke_color = if enabled {
        lerp_color(t.border, t.accent, hover_t)
    } else {
        t.border
    };
    ui.painter().rect(
        paint_rect,
        CornerRadius::same(Spacing::CONTROL_ROUNDING as u8),
        fill,
        Stroke::new(1.0_f32, stroke_color),
        StrokeKind::Inside,
    );
    if enabled && response.has_focus() {
        paint_focus_ring(ui, paint_rect, Spacing::CONTROL_ROUNDING);
    }
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let text_pos = egui::pos2(
        paint_rect.center().x - galley.size().x * 0.5,
        paint_rect.center().y - galley.size().y * 0.5,
    );
    ui.painter().galley(text_pos, galley, text_color);
    response
}

pub fn labeled_text_edit(
    ui: &mut egui::Ui,
    value: &mut String,
    width: f32,
    hint: &str,
    has_error: bool,
) -> egui::Response {
    let t = ThemeTokens::of(ui.visuals());
    ui.scope(|ui| {
        if has_error {
            let v = ui.visuals_mut();
            let err_stroke = Stroke::new(1.5_f32, t.danger);
            v.widgets.inactive.bg_stroke = err_stroke;
            v.widgets.hovered.bg_stroke = err_stroke;
            v.selection.stroke = err_stroke;
        }
        let resp = ui.add(
            egui::TextEdit::singleline(value)
                .desired_width(width)
                .hint_text(hint)
                .font(TextStyle::Monospace),
        );
        if resp.has_focus() && !has_error {
            paint_focus_ring(ui, resp.rect, Spacing::CONTROL_ROUNDING);
        }
        resp
    })
    .inner
}

pub fn inline_error(ui: &mut egui::Ui, msg: &str) {
    let danger = ui.visuals().error_fg_color;
    ui.add(
        egui::Label::new(
            RichText::new(msg)
                .text_style(text_style_caption())
                .color(danger),
        )
        .wrap(),
    );
}

pub fn empty_state(
    ui: &mut egui::Ui,
    title: &str,
    subtitle: &str,
    action_label: Option<&str>,
) -> bool {
    let t = ThemeTokens::of(ui.visuals());
    let mut clicked = false;
    ui.vertical_centered(|ui| {
        ui.add_space(Spacing::LG);
        ui.label(
            RichText::new(title)
                .text_style(text_style_subheading())
                .strong()
                .color(t.text_primary),
        );
        ui.add_space(Spacing::XS);
        ui.add(
            egui::Label::new(
                RichText::new(subtitle)
                    .text_style(text_style_caption())
                    .color(t.text_muted),
            )
            .wrap(),
        );
        if let Some(btn_label) = action_label {
            ui.add_space(Spacing::MD);
            if secondary_button(ui, true, btn_label, 120.0).clicked() {
                clicked = true;
            }
        }
        ui.add_space(Spacing::LG);
    });
    clicked
}

fn load_first_existing_font(candidates: &[&str]) -> Option<Vec<u8>> {
    candidates.iter().find_map(|path| std::fs::read(path).ok())
}

/// CJK proportional first in Proportional; Latin mono + CJK fallback in Monospace.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    let cjk_prop = [
        r"C:\Windows\Fonts\NotoSansCJKsc-Regular.otf",
        r"C:\Windows\Fonts\NotoSansSC-Regular.ttf",
        r"C:\Windows\Fonts\msyh.ttf",
        r"C:\Windows\Fonts\Deng.ttf",
        r"C:\Windows\Fonts\simhei.ttf",
        r"C:\Windows\Fonts\msyh.ttc",
        "/System/Library/Fonts/PingFang.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    ];
    let mut has_cjk = false;
    if let Some(bytes) = load_first_existing_font(&cjk_prop) {
        fonts
            .font_data
            .insert("cjk_proportional".to_owned(), egui::FontData::from_owned(bytes).into());
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "cjk_proportional".to_owned());
        has_cjk = true;
    }

    let mono_latin = [
        r"C:\Windows\Fonts\CascadiaMono.ttf",
        r"C:\Windows\Fonts\consola.ttf",
        r"C:\Windows\Fonts\lucon.ttf",
    ];
    if let Some(bytes) = load_first_existing_font(&mono_latin) {
        fonts
            .font_data
            .insert("mono_latin".to_owned(), egui::FontData::from_owned(bytes).into());
        fonts
            .families
            .entry(egui::FontFamily::Monospace)
            .or_default()
            .insert(0, "mono_latin".to_owned());
    }

    let cjk_mono = [
        r"C:\Windows\Fonts\SarasaMonoSC-Regular.ttf",
        r"C:\Windows\Fonts\NotoSansMonoCJKsc-Regular.otf",
        r"C:\Windows\Fonts\simhei.ttf",
    ];
    if let Some(bytes) = load_first_existing_font(&cjk_mono) {
        fonts
            .font_data
            .insert("cjk_mono".to_owned(), egui::FontData::from_owned(bytes).into());
        fonts
            .families
            .entry(egui::FontFamily::Monospace)
            .or_default()
            .push("cjk_mono".to_owned());
    } else if has_cjk {
        fonts
            .families
            .entry(egui::FontFamily::Monospace)
            .or_default()
            .push("cjk_proportional".to_owned());
    }

    ctx.set_fonts(fonts);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_theme_sets_visuals_and_8px_style_grid() {
        let ctx = egui::Context::default();
        for dark in [true, false] {
            apply_theme(&ctx, dark);
            let style = ctx.style();
            let expected = if dark {
                ThemeTokens::DARK
            } else {
                ThemeTokens::LIGHT
            };
            assert_eq!(style.visuals.dark_mode, dark);
            assert_eq!(style.visuals.panel_fill, expected.bg_primary);
            assert_eq!(style.visuals.window_fill, expected.bg_elevated);
            assert_eq!(style.visuals.extreme_bg_color, expected.bg_secondary);
            assert_eq!(style.visuals.error_fg_color, expected.danger);
            assert_eq!(style.spacing.item_spacing, Vec2::new(8.0, 8.0));
            assert!(style.spacing.item_spacing.y >= 4.0);

            let heading = style.text_styles[&TextStyle::Heading].size;
            let subheading = style.text_styles[&text_style_subheading()].size;
            let body = style.text_styles[&TextStyle::Body].size;
            let caption = style.text_styles[&text_style_caption()].size;
            let mono = style.text_styles[&TextStyle::Monospace].size;
            assert!((18.0..=20.0).contains(&heading));
            assert!((15.0..=16.0).contains(&subheading));
            assert!((13.0..=14.0).contains(&body));
            assert!((11.0..=12.0).contains(&caption));
            assert!(heading > subheading && subheading > body && body > mono && mono >= caption);
        }
    }
}
