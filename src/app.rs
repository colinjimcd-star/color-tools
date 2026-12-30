use crate::color::{
    contrast_ratio, export_snippets, find_by_query, harmony_from_hex, hsl_label, hsl_to_rgb,
    nearest_all, nearest_cross, parse_hex, rgb_label, rgb_to_hex, rgb_to_hsl, simulate_cvd,
    wcag_pass, ColorEntry, ColorSystem, CvdKind, Library,
};
use crate::favorites::{self, Favorite};
use crate::image_palette;
use crate::picker::{PickEvent, ScreenPicker};
use crate::theme::{self, Spacing, ThemeTokens};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, Frame, Id, Margin, PointerButton, RichText, Sense, Stroke,
    StrokeKind, Vec2, ViewportCommand,
};
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
enum HexField {
    Working,
    Fg,
    Bg,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Series,
    Harmony,
    Match,
    Image,
    Contrast,
    Favorites,
}

impl Page {
    fn title(self) -> &'static str {
        match self {
            Self::Series => "色系",
            Self::Harmony => "配色方案",
            Self::Match => "对色",
            Self::Image => "图片",
            Self::Contrast => "对比度",
            Self::Favorites => "收藏",
        }
    }

    fn nav_sub(self) -> &'static str {
        match self {
            Self::Series => "浏览色卡",
            Self::Harmony => "关系色与色阶",
            Self::Match => "最近官方色号",
            Self::Image => "主色提取",
            Self::Contrast => "WCAG 检测",
            Self::Favorites => "本地方案板",
        }
    }

    fn caption(self) -> &'static str {
        match self {
            Self::Series => "选择色系后浏览色块，点击查看详情。",
            Self::Harmony => "输入 HEX 或拖动 HSL，计算互补 / 类似 / 三元色与明度色阶。",
            Self::Match => "用 HEX、取色或官方色号，按 CIEDE2000 找最近色。",
            Self::Image => "打开图片提取主色，可对到官方色号或送去配色。",
            Self::Contrast => "检测前景与背景的 WCAG 对比度。",
            Self::Favorites => "收藏的色号按分组保存在本机，方便下次使用。",
        }
    }
}

pub struct ColorToolsApp {
    library: Library,
    page: Page,
    system: ColorSystem,
    filter: String,
    detail: Option<ColorEntry>,
    detail_system: String,
    hex_input: String,
    fg_hex: String,
    bg_hex: String,
    copy_until: Option<f64>,
    dark_mode: bool,
    favorites: Vec<Favorite>,
    picker: ScreenPicker,
    pick_target: HexField,
    hsl: (f32, f32, f32),
    hsl_src_hex: Option<String>,
    code_query: String,
    match_from: Option<(ColorSystem, String)>,
    cvd: CvdKind,
    image_tex: Option<egui::TextureHandle>,
    image_name: String,
    image_colors: Vec<ColorEntry>,
    image_error: Option<String>,
    fav_pending: Option<Favorite>,
    fav_pick_move: bool,
    fav_new_group: String,
    fav_create_open: bool,
    fav_delete_open: bool,
    fav_delete_target: Option<String>,
    fav_filter: Option<String>,
    fav_groups: Vec<String>,
    detail_from_fav: bool,
    hex_jump_open: bool,
    hex_jump_input: String,
    hex_jump_focus: bool,
}

impl ColorToolsApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::install_fonts(&cc.egui_ctx);
        theme::apply_theme(&cc.egui_ctx, true);
        let (favorites, fav_groups) = favorites::load();
        Self {
            library: Library::load(),
            page: Page::Harmony,
            system: ColorSystem::Pantone,
            filter: String::new(),
            detail: None,
            detail_system: String::new(),
            hex_input: "#3B82F6".to_owned(),
            fg_hex: "#111827".to_owned(),
            bg_hex: "#FFFFFF".to_owned(),
            copy_until: None,
            dark_mode: true,
            favorites,
            picker: ScreenPicker::default(),
            pick_target: HexField::Working,
            hsl: rgb_to_hsl([0x3B, 0x82, 0xF6]),
            hsl_src_hex: Some("#3B82F6".to_owned()),
            code_query: String::new(),
            match_from: None,
            cvd: CvdKind::None,
            image_tex: None,
            image_name: String::new(),
            image_colors: Vec::new(),
            image_error: None,
            fav_pending: None,
            fav_pick_move: false,
            fav_new_group: String::new(),
            fav_create_open: false,
            fav_delete_open: false,
            fav_delete_target: None,
            fav_filter: None,
            fav_groups,
            detail_from_fav: false,
            hex_jump_open: false,
            hex_jump_input: String::new(),
            hex_jump_focus: false,
        }
    }

    fn render_ui(&mut self, ctx: &egui::Context) {
        if ctx.style().visuals.dark_mode != self.dark_mode {
            theme::apply_theme(ctx, self.dark_mode);
        }
        self.poll_picker(ctx);
        self.schedule_copy_toast(ctx);
        self.handle_hex_jump_shortcut(ctx);

        let t = ThemeTokens::of(&ctx.style().visuals);
        let body_font = ctx.style().text_styles[&egui::TextStyle::Body].clone();
        let caption_font = ctx.style().text_styles[&theme::text_style_caption()].clone();

        egui::SidePanel::left("nav")
            .exact_width(Spacing::SIDEBAR_W)
            .resizable(false)
            .frame(
                Frame::NONE
                    .fill(t.bg_secondary)
                    .stroke(Stroke::new(1.0_f32, t.border))
                    .inner_margin(Margin::symmetric(12, 16)),
            )
            .show(ctx, |ui| {
                let brand_top = ui.cursor().min;
                ui.label(
                    RichText::new("Color Tools")
                        .text_style(theme::text_style_subheading())
                        .strong()
                        .color(t.text_primary),
                );
                ui.label(
                    RichText::new("色系与配色")
                        .text_style(theme::text_style_caption())
                        .color(t.text_muted),
                );
                let brand_rect = egui::Rect::from_min_max(
                    brand_top,
                    egui::pos2(ui.max_rect().right(), ui.cursor().min.y),
                );
                let brand = ui.interact(brand_rect, Id::new("sidebar_drag"), Sense::click_and_drag());
                if brand.drag_started_by(PointerButton::Primary) {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }
                ui.add_space(Spacing::MD);
                theme::section_header(ui, "导航");

                let footer_h = 48.0;
                let list_h = (ui.available_height() - footer_h).max(80.0);
                egui::ScrollArea::vertical()
                    .max_height(list_h)
                    .show(ui, |ui| {
                        for page in [
                            Page::Series,
                            Page::Harmony,
                            Page::Match,
                            Page::Image,
                            Page::Contrast,
                            Page::Favorites,
                        ] {
                            self.nav_row(
                                ui,
                                page,
                                page.title(),
                                page.nav_sub(),
                                &body_font,
                                &caption_font,
                                t,
                            );
                            ui.add_space(Spacing::XS);
                        }
                    });

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.horizontal(|ui| {
                        if theme_toggle_btn(ui, self.dark_mode) {
                            self.dark_mode = !self.dark_mode;
                            theme::apply_theme(ctx, self.dark_mode);
                        }
                    });
                    ui.add_space(Spacing::XS);
                    let (line, _) =
                        ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
                    ui.painter().hline(
                        line.x_range(),
                        line.center().y,
                        Stroke::new(1.0_f32, t.border),
                    );
                });
            });

        egui::CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(t.bg_primary)
                    .inner_margin(Margin::same(16)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(RichText::new(self.page.title()).color(t.text_primary));
                    if self.picker.is_active() {
                        ui.add_space(Spacing::SM);
                        ui.label(
                            RichText::new("取色中：单击屏幕取色，Esc 取消")
                                .text_style(theme::text_style_caption())
                                .color(t.accent),
                        );
                    }
                    if let Some(until) = self.copy_until {
                        if ctx.input(|i| i.time) < until {
                            ui.add_space(Spacing::SM);
                            ui.label(
                                RichText::new("已复制 HEX")
                                    .text_style(theme::text_style_caption())
                                    .color(t.success),
                            );
                        }
                    }
                    let drag_w = (ui.available_width() - WIN_BTN_W * 3.0).max(8.0);
                    let (_, drag) =
                        ui.allocate_exact_size(Vec2::new(drag_w, WIN_BTN_H), Sense::click_and_drag());
                    if drag.drag_started_by(PointerButton::Primary) {
                        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                    }
                    if drag.double_clicked() {
                        let maxed = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                        ctx.send_viewport_cmd(ViewportCommand::Maximized(!maxed));
                    }
                });
                ui.add(
                    egui::Label::new(
                        RichText::new(self.page.caption())
                        .color(t.text_muted)
                        .text_style(theme::text_style_caption()),
                    )
                    .wrap(),
                );
                ui.add_space(Spacing::MD);
                match self.page {
                    Page::Series => self.ui_series(ui),
                    Page::Harmony => self.ui_harmony(ui, ctx),
                    Page::Match => self.ui_match(ui, ctx),
                    Page::Image => self.ui_image(ui, ctx),
                    Page::Contrast => self.ui_contrast(ui, ctx),
                    Page::Favorites => self.ui_favorites(ui),
                }
            });

        if self.fav_pending.is_none() && !self.hex_jump_open {
            self.ui_detail(ctx);
        }
        self.ui_fav_group_pick(ctx);
        self.ui_fav_group_create(ctx);
        self.ui_fav_group_delete(ctx);
        self.ui_hex_jump(ctx);
        window_chrome(ctx, t);
    }

    fn poll_picker(&mut self, ctx: &egui::Context) {
        if let Some(ev) = self.picker.poll() {
            match ev {
                PickEvent::Picked(rgb) => self.apply_rgb(rgb, "取色"),
                PickEvent::Cancelled => {}
            }
            ctx.request_repaint();
        }
    }

    fn apply_rgb(&mut self, rgb: [u8; 3], system: &str) {
        let hex = rgb_to_hex(rgb);
        match self.pick_target {
            HexField::Working => {
                self.hex_input = hex;
                self.match_from = None;
            }
            HexField::Fg => self.fg_hex = hex,
            HexField::Bg => self.bg_hex = hex,
        }
        self.open_detail(ColorEntry::from_rgb("取色", "", rgb), system);
    }

    fn start_pick(&mut self, ctx: &egui::Context, field: HexField) {
        self.pick_target = field;
        self.picker.start(ctx.clone());
        ctx.request_repaint();
    }

    fn copied(&mut self, ctx: &egui::Context, text: String) {
        ctx.copy_text(text);
        let now = ctx.input(|i| i.time);
        self.copy_until = Some(now + 1.6);
        ctx.request_repaint_after(Duration::from_millis(1600));
    }

    fn open_detail(&mut self, entry: ColorEntry, system: &str) {
        self.detail_system = system.to_owned();
        self.detail = Some(entry);
        self.detail_from_fav = false;
    }

    fn handle_hex_jump_shortcut(&mut self, ctx: &egui::Context) {
        let pressed = ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F));
        if !pressed {
            return;
        }
        self.page = Page::Harmony;
        self.detail = None;
        self.fav_pending = None;
        self.fav_create_open = false;
        self.fav_delete_open = false;
        self.hex_jump_open = true;
        self.hex_jump_input = self.hex_input.clone();
        self.hex_jump_focus = true;
        ctx.request_repaint();
    }

    fn apply_working_hex(&mut self, hex: &str) -> bool {
        let Some(rgb) = parse_hex(hex) else {
            return false;
        };
        self.hex_input = rgb_to_hex(rgb);
        self.hsl = rgb_to_hsl(rgb);
        self.hsl_src_hex = Some(self.hex_input.clone());
        self.match_from = None;
        true
    }

    fn ui_hex_jump(&mut self, ctx: &egui::Context) {
        if !self.hex_jump_open {
            return;
        }
        let t = ThemeTokens::of(&ctx.style().visuals);
        let hex_ok = parse_hex(&self.hex_jump_input).is_some();
        let mut cancel = false;
        let mut confirm = false;
        let modal = egui::Modal::new(egui::Id::new("hex_jump"))
            .backdrop_color(Color32::from_black_alpha(160))
            .frame(
                Frame::NONE
                    .fill(t.bg_elevated)
                    .stroke(Stroke::new(1.0_f32, t.border))
                    .inner_margin(Margin::same(16))
                    .corner_radius(Spacing::CARD_ROUNDING),
            )
            .show(ctx, |ui| {
                ui.set_width(320.0);
                ui.label(
                    RichText::new("输入 HEX")
                        .text_style(theme::text_style_subheading())
                        .strong()
                        .color(t.text_primary),
                );
                ui.label(
                    RichText::new("应用到配色方案，例如 #3B82F6 或 #3bf。")
                        .text_style(theme::text_style_caption())
                        .color(t.text_muted),
                );
                ui.add_space(Spacing::SM);
                let show_err = !hex_ok && !self.hex_jump_input.trim().is_empty();
                let resp = theme::labeled_text_edit(
                    ui,
                    &mut self.hex_jump_input,
                    288.0,
                    "#RRGGBB",
                    show_err,
                );
                if self.hex_jump_focus {
                    resp.request_focus();
                    self.hex_jump_focus = false;
                }
                if resp.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    confirm = true;
                }
                if !hex_ok && !self.hex_jump_input.trim().is_empty() {
                    ui.add_space(Spacing::XS);
                    theme::inline_error(ui, "请输入 #RGB 或 #RRGGBB");
                }
                if hex_ok {
                    if let Some(rgb) = parse_hex(&self.hex_jump_input) {
                        ui.add_space(Spacing::SM);
                        let preview =
                            egui::Rect::from_min_size(ui.cursor().min, Vec2::new(288.0, 28.0));
                        ui.allocate_rect(preview, Sense::hover());
                        ui.painter()
                            .rect_filled(preview, CornerRadius::same(4), Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
                        ui.painter().rect_stroke(
                            preview,
                            CornerRadius::same(4),
                            Stroke::new(1.0_f32, t.border),
                            StrokeKind::Outside,
                        );
                    }
                }
                ui.add_space(Spacing::MD);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::primary_action_button(ui, hex_ok, false, "应用", "应用")
                            .clicked()
                        {
                            confirm = true;
                        }
                        if theme::secondary_button(ui, true, "取消", 72.0).clicked() {
                            cancel = true;
                        }
                    });
                });
            });
        if confirm {
            if self.apply_working_hex(&self.hex_jump_input.clone()) {
                self.hex_jump_open = false;
                self.hex_jump_focus = false;
            }
        } else if cancel || modal.should_close() {
            self.hex_jump_open = false;
            self.hex_jump_focus = false;
        }
    }

    fn hex_pick_row(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, field: HexField) -> bool {
        let picking = self.picker.is_active();
        let mut start = false;
        let mut changed = false;
        let hex_ok;
        {
            let value = match field {
                HexField::Working => &mut self.hex_input,
                HexField::Fg => &mut self.fg_hex,
                HexField::Bg => &mut self.bg_hex,
            };
            hex_ok = parse_hex(value).is_some();
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("HEX")
                        .text_style(theme::text_style_caption())
                        .color(ThemeTokens::of(ui.visuals()).text_muted),
                );
                changed =
                    theme::labeled_text_edit(ui, value, 160.0, "#RRGGBB", !hex_ok).changed();
                if theme::secondary_button(
                    ui,
                    !picking,
                    if picking { "取色中" } else { "取色" },
                    72.0,
                )
                .clicked()
                {
                    start = true;
                }
            });
            if !hex_ok {
                ui.add_space(Spacing::XS);
                theme::inline_error(ui, "请输入 #RGB 或 #RRGGBB");
            }
        }
        if changed && field == HexField::Working {
            self.match_from = None;
        }
        if start {
            self.start_pick(ctx, field);
        }
        hex_ok
    }

    fn hsl_sliders(&mut self, ui: &mut egui::Ui) {
        let Some(rgb) = parse_hex(&self.hex_input) else {
            return;
        };
        if self.hsl_src_hex.as_deref() != Some(self.hex_input.as_str()) {
            self.hsl = rgb_to_hsl(rgb);
            self.hsl_src_hex = Some(self.hex_input.clone());
        }
        let mut h = self.hsl.0;
        let mut s = self.hsl.1 * 100.0;
        let mut l = self.hsl.2 * 100.0;
        ui.add_space(Spacing::SM);
        let mut changed = false;
        changed |= ui
            .add(
                egui::Slider::new(&mut h, 0.0..=360.0)
                    .text("色相")
                    .suffix("°")
                    .step_by(1.0),
            )
            .changed();
        changed |= ui
            .add(
                egui::Slider::new(&mut s, 0.0..=100.0)
                    .text("饱和度")
                    .suffix("%")
                    .step_by(1.0),
            )
            .changed();
        changed |= ui
            .add(
                egui::Slider::new(&mut l, 0.0..=100.0)
                    .text("明度")
                    .suffix("%")
                    .step_by(1.0),
            )
            .changed();
        if changed {
            self.hsl = (h, (s / 100.0).clamp(0.0, 1.0), (l / 100.0).clamp(0.0, 1.0));
            self.hex_input = rgb_to_hex(hsl_to_rgb(self.hsl.0, self.hsl.1, self.hsl.2));
            self.hsl_src_hex = Some(self.hex_input.clone());
            self.match_from = None;
        }
    }

    fn cvd_chips(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new("色盲模拟")
                    .text_style(theme::text_style_caption())
                    .color(ThemeTokens::of(ui.visuals()).text_muted),
            );
            for kind in CvdKind::ALL {
                if chip_toggle(ui, kind.label(), self.cvd == kind) {
                    self.cvd = kind;
                }
            }
        });
    }

    fn schedule_copy_toast(&mut self, ctx: &egui::Context) {
        let Some(until) = self.copy_until else {
            return;
        };
        let now = ctx.input(|i| i.time);
        if now >= until {
            self.copy_until = None;
            return;
        }
        ctx.request_repaint_after(Duration::from_secs_f64((until - now).max(0.016)));
    }

    fn nav_row(
        &mut self,
        ui: &mut egui::Ui,
        page: Page,
        title: &str,
        subtitle: &str,
        body_font: &egui::FontId,
        caption_font: &egui::FontId,
        t: ThemeTokens,
    ) {
        let selected = self.page == page;
        let row_rect = egui::Rect::from_min_size(ui.cursor().min, Vec2::new(ui.available_width(), 48.0));
        let response = ui.allocate_rect(row_rect, Sense::click());
        let hover_t = ui.ctx().animate_bool_with_time(
            response.id.with("hover"),
            response.hovered(),
            0.12,
        );
        let pressed = response.is_pointer_button_down_on();
        let rect = if pressed {
            response.rect.shrink(1.0)
        } else {
            response.rect
        };
        let fill = if selected {
            theme::lerp_color(t.accent_soft, t.hover_bg, hover_t * 0.35)
        } else if pressed {
            t.accent_soft
        } else {
            theme::lerp_color(Color32::TRANSPARENT, t.hover_bg, hover_t)
        };
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(Spacing::CONTROL_ROUNDING as u8),
            fill,
        );
        if selected {
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(Spacing::CONTROL_ROUNDING as u8),
                Stroke::new(1.0_f32, t.accent),
                StrokeKind::Inside,
            );
            let bar = egui::Rect::from_min_size(
                egui::pos2(rect.left() + 3.0, rect.top() + 9.0),
                Vec2::new(3.0, rect.height() - 18.0),
            );
            ui.painter()
                .rect_filled(bar, CornerRadius::same(2), t.accent);
        }
        if response.has_focus() {
            theme::paint_focus_ring(ui, rect, Spacing::CONTROL_ROUNDING);
        }
        let text_left = rect.left() + 14.0;
        ui.painter().text(
            egui::pos2(text_left, rect.top() + 14.0),
            Align2::LEFT_CENTER,
            title,
            body_font.clone(),
            t.text_primary,
        );
        ui.painter().text(
            egui::pos2(text_left, rect.top() + 33.0),
            Align2::LEFT_CENTER,
            subtitle,
            caption_font.clone(),
            t.text_muted,
        );
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if response.clicked() {
            self.page = page;
        }
        ui.add_space(Spacing::XS);
    }
}

impl eframe::App for ColorToolsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.render_ui(ctx);
    }
}

impl ColorToolsApp {
    fn ui_series(&mut self, ui: &mut egui::Ui) {
        let t = ThemeTokens::of(ui.visuals());
        theme::section_card(ui, "色系筛选", |ui| {
            ui.horizontal_wrapped(|ui| {
                for sys in ColorSystem::ALL {
                    let on = self.system == sys;
                    if chip_toggle(ui, sys.label(), on) {
                        self.system = sys;
                        self.filter.clear();
                    }
                }
            });
            ui.add_space(Spacing::SM);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("筛选")
                        .text_style(theme::text_style_caption())
                        .color(t.text_muted),
                );
                ui.add(
                    egui::TextEdit::singleline(&mut self.filter)
                        .desired_width(200.0)
                        .hint_text("色号 / 名称")
                        .font(egui::TextStyle::Monospace),
                );
            });
        });
        ui.add_space(Spacing::SM);

        let q = self.filter.trim().to_lowercase();
        let colors: Vec<&ColorEntry> = self
            .library
            .get(self.system)
            .iter()
            .filter(|c| {
                q.is_empty()
                    || c.code.to_lowercase().contains(&q)
                    || c.name.to_lowercase().contains(&q)
            })
            .collect();

        if colors.is_empty() {
            theme::card(ui, |ui| {
                if theme::empty_state(
                    ui,
                    "没有匹配的颜色",
                    "换一个色系，或清除筛选后再试。",
                    Some("清除筛选"),
                ) {
                    self.filter.clear();
                }
            });
            return;
        }

        ui.label(
            RichText::new(format!("{} · {} 色", self.system.label(), colors.len()))
                .text_style(theme::text_style_caption())
                .color(t.text_muted),
        );

        let cols = ((ui.available_width() + Spacing::SM) / (Spacing::SWATCH_W + Spacing::SM)).floor()
            as usize;
        let cols = cols.max(1);
        let rows = colors.len().div_ceil(cols);
        let mut pending: Option<ColorEntry> = None;

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show_rows(ui, Spacing::ROW_H, rows, |ui, row_range| {
                for row in row_range {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = Spacing::SM;
                        for col in 0..cols {
                            let i = row * cols + col;
                            if i >= colors.len() {
                                break;
                            }
                            if color_swatch(ui, colors[i], self.cvd) {
                                pending = Some(colors[i].clone());
                            }
                        }
                    });
                    ui.add_space(Spacing::SM);
                }
            });
        if let Some(entry) = pending {
            self.open_detail(entry, self.system.label());
        }
    }

    fn ui_harmony(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        egui::ScrollArea::vertical()
            .id_salt("harmony_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let mut hex_ok = false;
                theme::section_card(ui, "输入", |ui| {
                    hex_ok = self.hex_pick_row(ui, ctx, HexField::Working);
                    if hex_ok {
                        self.hsl_sliders(ui);
                    }
                    ui.add_space(Spacing::SM);
                    self.cvd_chips(ui);
                });

                if !hex_ok {
                    ui.add_space(Spacing::SM);
                    theme::card(ui, |ui| {
                        theme::empty_state(
                            ui,
                            "等待有效 HEX",
                            "例如 #3B82F6 或 #3bf。",
                            None,
                        );
                    });
                    return;
                }

                let Some(h) = harmony_from_hex(&self.hex_input) else {
                    return;
                };

                ui.add_space(Spacing::SM);
                let cvd = self.cvd;
                harmony_group(
                    ui,
                    "互补色",
                    &h.complementary,
                    &mut self.detail,
                    &mut self.detail_system,
                    "配色",
                    cvd,
                );
                ui.add_space(Spacing::SM);
                harmony_group(
                    ui,
                    "类似色",
                    &h.analogous,
                    &mut self.detail,
                    &mut self.detail_system,
                    "配色",
                    cvd,
                );
                ui.add_space(Spacing::SM);
                harmony_group(
                    ui,
                    "三元色",
                    &h.triadic,
                    &mut self.detail,
                    &mut self.detail_system,
                    "配色",
                    cvd,
                );
                ui.add_space(Spacing::SM);
                theme::section_card(ui, "色阶", |ui| {
                    scale_bar(
                        ui,
                        &h.scale,
                        &mut self.detail,
                        &mut self.detail_system,
                        "配色",
                        cvd,
                    );
                });
            });
    }

    fn ui_detail(&mut self, ctx: &egui::Context) {
        let Some(color) = self.detail.clone() else {
            return;
        };
        let t = ThemeTokens::of(&ctx.style().visuals);
        let modal = egui::Modal::new(egui::Id::new("color_detail"))
            .backdrop_color(Color32::from_black_alpha(160))
            .frame(
                Frame::NONE
                    .fill(t.bg_elevated)
                    .stroke(Stroke::new(1.0_f32, t.border))
                    .inner_margin(Margin::same(16))
                    .corner_radius(Spacing::CARD_ROUNDING),
            )
            .show(ctx, |ui| {
                ui.label(
                    RichText::new("颜色详情")
                        .text_style(theme::text_style_subheading())
                        .strong()
                        .color(t.text_primary),
                );
                ui.add_space(Spacing::SM);
                let preview = egui::Rect::from_min_size(ui.cursor().min, Vec2::new(300.0, 72.0));
                ui.allocate_rect(preview, Sense::hover());
                ui.painter()
                    .rect_filled(preview, CornerRadius::same(6), display_color32(&color, self.cvd));
                ui.painter().rect_stroke(
                    preview,
                    CornerRadius::same(6),
                    Stroke::new(1.0_f32, t.border),
                    StrokeKind::Outside,
                );
                ui.add_space(Spacing::SM);
                kv(ui, "色号", &color.code);
                kv(
                    ui,
                    "名称",
                    if color.name.is_empty() {
                        "—"
                    } else {
                        color.name.as_str()
                    },
                );
                kv(ui, "色系", &self.detail_system);
                ui.horizontal(|ui| {
                    ui.set_width(280.0);
                    ui.label(
                        RichText::new("HEX")
                            .text_style(theme::text_style_caption())
                            .color(t.text_muted),
                    );
                    ui.add_space(Spacing::SM);
                    ui.label(
                        RichText::new(&color.hex)
                            .text_style(egui::TextStyle::Monospace)
                            .color(t.text_primary),
                    );
                    ui.add_space(Spacing::XS);
                    if copy_icon_btn(ui) {
                        self.copied(ctx, color.hex.clone());
                    }
                });
                if let Some(rgb) = color.rgb() {
                    kv(ui, "RGB", &rgb_label(rgb));
                    kv(ui, "HSL", &hsl_label(rgb));
                    ui.add_space(Spacing::SM);
                    ui.label(
                        RichText::new("复制格式")
                            .text_style(theme::text_style_caption())
                            .color(t.text_muted),
                    );
                    ui.horizontal_wrapped(|ui| {
                        for item in export_snippets(&color.hex, rgb) {
                            if theme::secondary_button(ui, true, item.label, 64.0).clicked() {
                                self.copied(ctx, item.text);
                            }
                        }
                    });
                }
                ui.add_space(Spacing::SM);
                let mut close = false;
                let starred =
                    favorites::contains(&self.favorites, &self.detail_system, &color.code);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::secondary_button(ui, true, "关闭", 72.0).clicked() {
                            close = true;
                        }
                        let star_label = if starred { "取消收藏" } else { "收藏" };
                        if theme::primary_action_button(ui, true, false, star_label, star_label)
                            .clicked()
                        {
                            if starred {
                                favorites::remove(
                                    &mut self.favorites,
                                    &self.fav_groups,
                                    &self.detail_system,
                                    &color.code,
                                );
                            } else {
                                self.fav_pending =
                                    Some(Favorite::from_entry(&self.detail_system, &color));
                                self.fav_pick_move = false;
                            }
                        }
                        if self.detail_from_fav && starred {
                            if theme::secondary_button(ui, true, "移动分组", 88.0).clicked() {
                                if let Some(fav) = self
                                    .favorites
                                    .iter()
                                    .find(|f| {
                                        f.system == self.detail_system && f.code == color.code
                                    })
                                    .cloned()
                                {
                                    self.fav_pending = Some(fav);
                                    self.fav_pick_move = true;
                                }
                            }
                        }
                    });
                });
                close
            });
        if modal.should_close() || modal.inner {
            self.detail = None;
        }
    }

    fn ui_match(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        egui::ScrollArea::vertical()
            .id_salt("match_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let mut hex_ok = false;
                theme::section_card(ui, "样品色", |ui| {
                    hex_ok = self.hex_pick_row(ui, ctx, HexField::Working);
                    if hex_ok {
                        if let Some(rgb) = parse_hex(&self.hex_input) {
                            ui.add_space(Spacing::SM);
                            let shown = simulate_cvd(rgb, self.cvd);
                            let (rect, _) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width().min(320.0), 40.0),
                                Sense::hover(),
                            );
                            ui.painter().rect_filled(
                                rect,
                                CornerRadius::same(6),
                                Color32::from_rgb(shown[0], shown[1], shown[2]),
                            );
                        }
                    }
                    ui.add_space(Spacing::SM);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("色号")
                                .text_style(theme::text_style_caption())
                                .color(ThemeTokens::of(ui.visuals()).text_muted),
                        );
                        theme::labeled_text_edit(
                            ui,
                            &mut self.code_query,
                            220.0,
                            "PANTONE / RAL / NCS / Munsell",
                            false,
                        );
                    });
                    if !self.code_query.trim().is_empty() {
                        ui.add_space(Spacing::XS);
                        let hits = find_by_query(&self.library, &self.code_query, 8);
                        if hits.is_empty() {
                            theme::inline_error(ui, "没有匹配的官方色号");
                        } else {
                            let mut picked: Option<(ColorSystem, ColorEntry)> = None;
                            for (sys, entry) in &hits {
                                if code_hit_row(ui, *sys, entry, self.cvd) {
                                    picked = Some((*sys, entry.clone()));
                                }
                            }
                            if let Some((sys, entry)) = picked {
                                self.hex_input = entry.hex.clone();
                                self.match_from = Some((sys, entry.code.clone()));
                                hex_ok = true;
                            }
                        }
                    }
                    ui.add_space(Spacing::SM);
                    self.cvd_chips(ui);
                });
                if !hex_ok {
                    ui.add_space(Spacing::SM);
                    theme::card(ui, |ui| {
                        theme::empty_state(
                            ui,
                            "等待样品",
                            "输入 HEX、取色，或搜索官方色号。",
                            None,
                        );
                    });
                    return;
                }
                let Some(rgb) = parse_hex(&self.hex_input) else {
                    return;
                };
                let from = self.match_from.clone();
                if let Some((sys, code)) = from {
                    ui.add_space(Spacing::SM);
                    theme::section_card(ui, "其他色系", |ui| {
                        ui.label(
                            RichText::new(format!("来自 {}  {}", sys.label(), code))
                                .text_style(theme::text_style_caption())
                                .color(ThemeTokens::of(ui.visuals()).text_muted),
                        );
                        ui.add_space(Spacing::XS);
                        let cross = nearest_cross(&self.library, sys, rgb, 3);
                        for other in ColorSystem::ALL {
                            if other == sys {
                                continue;
                            }
                            ui.add_space(Spacing::XS);
                            ui.label(
                                RichText::new(other.label())
                                    .strong()
                                    .color(ThemeTokens::of(ui.visuals()).text_primary),
                            );
                            for hit in cross.iter().filter(|h| h.system == other) {
                                if match_row(ui, hit, self.cvd) {
                                    self.open_detail(hit.entry.clone(), other.label());
                                }
                            }
                        }
                    });
                }
                let hits = nearest_all(&self.library, rgb, 3);
                for sys in ColorSystem::ALL {
                    ui.add_space(Spacing::SM);
                    theme::section_card(ui, sys.label(), |ui| {
                        for hit in hits.iter().filter(|h| h.system == sys) {
                            if match_row(ui, hit, self.cvd) {
                                self.open_detail(hit.entry.clone(), sys.label());
                            }
                        }
                    });
                }
            });
    }

    fn ui_image(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        egui::ScrollArea::vertical()
            .id_salt("image_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                theme::section_card(ui, "打开", |ui| {
                    ui.horizontal(|ui| {
                        if theme::secondary_button(ui, true, "打开图片", 96.0).clicked() {
                            if let Some(path) = image_palette::pick_path() {
                                match image_palette::load(&path) {
                                    Ok(loaded) => {
                                        self.image_tex = Some(ctx.load_texture(
                                            "image_palette",
                                            loaded.preview,
                                            egui::TextureOptions::LINEAR,
                                        ));
                                        self.image_name = loaded.name;
                                        self.image_colors = loaded.colors;
                                        self.image_error = None;
                                    }
                                    Err(err) => {
                                        self.image_error = Some(err);
                                        self.image_tex = None;
                                        self.image_colors.clear();
                                    }
                                }
                            }
                        }
                        if !self.image_name.is_empty() {
                            ui.label(
                                RichText::new(&self.image_name)
                                    .text_style(theme::text_style_caption())
                                    .color(ThemeTokens::of(ui.visuals()).text_muted),
                            );
                        }
                    });
                    if let Some(err) = &self.image_error {
                        ui.add_space(Spacing::XS);
                        theme::inline_error(ui, err);
                    }
                    ui.add_space(Spacing::SM);
                    self.cvd_chips(ui);
                });

                if let Some(tex) = &self.image_tex {
                    ui.add_space(Spacing::SM);
                    theme::section_card(ui, "预览", |ui| {
                        let max_w = ui.available_width().min(480.0);
                        let size = tex.size_vec2();
                        let scale = (max_w / size.x).min(1.0);
                        ui.image((tex.id(), size * scale));
                    });
                }

                if self.image_colors.is_empty() {
                    ui.add_space(Spacing::SM);
                    theme::card(ui, |ui| {
                        theme::empty_state(
                            ui,
                            "还没有图片",
                            "打开 PNG / JPG / BMP，提取 6 个主色。",
                            None,
                        );
                    });
                    return;
                }

                ui.add_space(Spacing::SM);
                let mut pending: Option<ColorEntry> = None;
                let mut use_as_working: Option<String> = None;
                theme::section_card(ui, "主色", |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::splat(Spacing::SM);
                        for c in &self.image_colors {
                            if color_swatch(ui, c, self.cvd) {
                                pending = Some(c.clone());
                            }
                        }
                    });
                    ui.add_space(Spacing::SM);
                    ui.horizontal_wrapped(|ui| {
                        for c in &self.image_colors {
                            if theme::secondary_button(ui, true, &c.code, 72.0).clicked() {
                                use_as_working = Some(c.hex.clone());
                            }
                        }
                    });
                    ui.label(
                        RichText::new("点色块看详情；点按钮把该色送去配色方案。")
                            .text_style(theme::text_style_caption())
                            .color(ThemeTokens::of(ui.visuals()).text_muted),
                    );
                });
                if let Some(entry) = pending {
                    self.open_detail(entry, "图片");
                }
                if let Some(hex) = use_as_working {
                    self.hex_input = hex;
                    self.page = Page::Harmony;
                }
            });
    }

    fn ui_contrast(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        egui::ScrollArea::vertical()
            .id_salt("contrast_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                theme::section_card(ui, "前景", |ui| {
                    self.hex_pick_row(ui, ctx, HexField::Fg);
                });
                ui.add_space(Spacing::SM);
                theme::section_card(ui, "背景", |ui| {
                    self.hex_pick_row(ui, ctx, HexField::Bg);
                });
                ui.add_space(Spacing::SM);
                let fg = parse_hex(&self.fg_hex);
                let bg = parse_hex(&self.bg_hex);
                let (Some(fg), Some(bg)) = (fg, bg) else {
                    theme::card(ui, |ui| {
                        theme::empty_state(
                            ui,
                            "需要两个有效颜色",
                            "前景和背景都填入 HEX 后再看对比度。",
                            None,
                        );
                    });
                    return;
                };
                let ratio = contrast_ratio(fg, bg);
                let t = ThemeTokens::of(ui.visuals());
                theme::section_card(ui, "预览与结果", |ui| {
                    let preview = egui::Rect::from_min_size(
                        ui.cursor().min,
                        Vec2::new(ui.available_width(), 88.0),
                    );
                    ui.allocate_rect(preview, Sense::hover());
                    ui.painter().rect_filled(
                        preview,
                        CornerRadius::same(8),
                        Color32::from_rgb(bg[0], bg[1], bg[2]),
                    );
                    ui.painter().text(
                        preview.center(),
                        Align2::CENTER_CENTER,
                        "文字 Text 42",
                        ui.style().text_styles[&theme::text_style_subheading()].clone(),
                        Color32::from_rgb(fg[0], fg[1], fg[2]),
                    );
                    ui.add_space(Spacing::SM);
                    ui.label(
                        RichText::new(format!("对比度  {ratio:.2} : 1"))
                            .text_style(theme::text_style_subheading())
                            .strong()
                            .color(t.text_primary),
                    );
                    ui.add_space(Spacing::XS);
                    wcag_line(ui, "正文 AA", wcag_pass(ratio, 4.5), "≥ 4.5");
                    wcag_line(ui, "正文 AAA", wcag_pass(ratio, 7.0), "≥ 7.0");
                    wcag_line(ui, "大号文字 AA", wcag_pass(ratio, 3.0), "≥ 3.0");
                    wcag_line(ui, "大号文字 AAA", wcag_pass(ratio, 4.5), "≥ 4.5");
                    ui.add_space(Spacing::SM);
                    if theme::secondary_button(ui, true, "交换前景/背景", 140.0).clicked() {
                        std::mem::swap(&mut self.fg_hex, &mut self.bg_hex);
                    }
                });
            });
    }

    fn named_fav_groups(&self) -> Vec<String> {
        favorites::named_groups(&self.fav_groups, &self.favorites)
    }

    fn ui_fav_group_pick(&mut self, ctx: &egui::Context) {
        let Some(pending) = self.fav_pending.clone() else {
            return;
        };
        let t = ThemeTokens::of(&ctx.style().visuals);
        let groups = self.named_fav_groups();
        let is_move = self.fav_pick_move;
        let mut cancel = false;
        let mut confirm = false;
        let modal = egui::Modal::new(egui::Id::new("fav_group_pick"))
            .backdrop_color(Color32::from_black_alpha(160))
            .frame(
                Frame::NONE
                    .fill(t.bg_elevated)
                    .stroke(Stroke::new(1.0_f32, t.border))
                    .inner_margin(Margin::same(16))
                    .corner_radius(Spacing::CARD_ROUNDING),
            )
            .show(ctx, |ui| {
                ui.set_width(320.0);
                ui.label(
                    RichText::new(if is_move { "移动分组" } else { "选择分组" })
                        .text_style(theme::text_style_subheading())
                        .strong()
                        .color(t.text_primary),
                );
                ui.label(
                    RichText::new(format!("{}  {}", pending.system, pending.code))
                        .text_style(theme::text_style_caption())
                        .color(t.text_muted),
                );
                ui.add_space(Spacing::SM);
                ui.horizontal_wrapped(|ui| {
                    if chip_toggle(
                        ui,
                        favorites::UNGROUPED,
                        pending.group.trim().is_empty(),
                    ) {
                        if let Some(f) = self.fav_pending.as_mut() {
                            f.group.clear();
                        }
                    }
                    for name in &groups {
                        if chip_toggle(ui, name, pending.group.trim() == name) {
                            if let Some(f) = self.fav_pending.as_mut() {
                                f.group = name.clone();
                            }
                        }
                    }
                });
                ui.add_space(Spacing::MD);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let ok = if is_move { "移动" } else { "加入收藏" };
                        if theme::primary_action_button(ui, true, false, ok, ok).clicked() {
                            confirm = true;
                        }
                        if theme::secondary_button(ui, true, "取消", 72.0).clicked() {
                            cancel = true;
                        }
                    });
                });
            });
        if confirm {
            if let Some(fav) = self.fav_pending.take() {
                if is_move {
                    favorites::set_group(
                        &mut self.favorites,
                        &self.fav_groups,
                        &fav.system,
                        &fav.code,
                        &fav.group,
                    );
                } else {
                    favorites::add(&mut self.favorites, &self.fav_groups, fav);
                }
            }
            self.fav_pick_move = false;
        } else if cancel || modal.should_close() {
            self.fav_pending = None;
            self.fav_pick_move = false;
        }
    }

    fn ui_fav_group_create(&mut self, ctx: &egui::Context) {
        if !self.fav_create_open {
            return;
        }
        let t = ThemeTokens::of(&ctx.style().visuals);
        let mut cancel = false;
        let mut confirm = false;
        let name_ok = {
            let n = self.fav_new_group.trim();
            !n.is_empty()
                && n != favorites::UNGROUPED
                && n != "全部"
                && !self.named_fav_groups().iter().any(|g| g == n)
        };
        let modal = egui::Modal::new(egui::Id::new("fav_group_create"))
            .backdrop_color(Color32::from_black_alpha(160))
            .frame(
                Frame::NONE
                    .fill(t.bg_elevated)
                    .stroke(Stroke::new(1.0_f32, t.border))
                    .inner_margin(Margin::same(16))
                    .corner_radius(Spacing::CARD_ROUNDING),
            )
            .show(ctx, |ui| {
                ui.set_width(320.0);
                ui.label(
                    RichText::new("新建分组")
                        .text_style(theme::text_style_subheading())
                        .strong()
                        .color(t.text_primary),
                );
                ui.add_space(Spacing::SM);
                theme::labeled_text_edit(ui, &mut self.fav_new_group, 288.0, "分组名称", false);
                ui.add_space(Spacing::MD);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if theme::primary_action_button(ui, name_ok, false, "创建", "创建")
                            .clicked()
                        {
                            confirm = true;
                        }
                        if theme::secondary_button(ui, true, "取消", 72.0).clicked() {
                            cancel = true;
                        }
                    });
                });
            });
        if confirm {
            let name = self.fav_new_group.trim().to_owned();
            if favorites::add_group(&mut self.fav_groups, &self.favorites, &name) {
                self.fav_filter = Some(name);
            }
            self.fav_create_open = false;
            self.fav_new_group.clear();
        } else if cancel || modal.should_close() {
            self.fav_create_open = false;
            self.fav_new_group.clear();
        }
    }

    fn ui_fav_group_delete(&mut self, ctx: &egui::Context) {
        if !self.fav_delete_open {
            return;
        }
        let t = ThemeTokens::of(&ctx.style().visuals);
        let groups = self.named_fav_groups();
        let mut cancel = false;
        let mut confirm = false;
        let modal = egui::Modal::new(egui::Id::new("fav_group_delete"))
            .backdrop_color(Color32::from_black_alpha(160))
            .frame(
                Frame::NONE
                    .fill(t.bg_elevated)
                    .stroke(Stroke::new(1.0_f32, t.border))
                    .inner_margin(Margin::same(16))
                    .corner_radius(Spacing::CARD_ROUNDING),
            )
            .show(ctx, |ui| {
                ui.set_width(320.0);
                ui.label(
                    RichText::new("删除分组")
                        .text_style(theme::text_style_subheading())
                        .strong()
                        .color(t.text_primary),
                );
                ui.label(
                    RichText::new("分组内的色号会回到「未分组」。")
                        .text_style(theme::text_style_caption())
                        .color(t.text_muted),
                );
                ui.add_space(Spacing::SM);
                if groups.is_empty() {
                    ui.label(
                        RichText::new("没有可删除的分组")
                            .text_style(theme::text_style_caption())
                            .color(t.text_muted),
                    );
                } else {
                    ui.horizontal_wrapped(|ui| {
                        for name in &groups {
                            let on = self.fav_delete_target.as_deref() == Some(name.as_str());
                            if chip_toggle(ui, name, on) {
                                self.fav_delete_target = Some(name.clone());
                            }
                        }
                    });
                }
                ui.add_space(Spacing::MD);
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let can = self
                            .fav_delete_target
                            .as_ref()
                            .is_some_and(|n| groups.iter().any(|g| g == n));
                        if theme::primary_action_button(ui, can, false, "删除", "删除").clicked()
                        {
                            confirm = true;
                        }
                        if theme::secondary_button(ui, true, "取消", 72.0).clicked() {
                            cancel = true;
                        }
                    });
                });
            });
        if confirm {
            if let Some(name) = self.fav_delete_target.take() {
                favorites::delete_group(&mut self.favorites, &mut self.fav_groups, &name);
                if self.fav_filter.as_deref() == Some(name.as_str()) {
                    self.fav_filter = None;
                }
            }
            self.fav_delete_open = false;
        } else if cancel || modal.should_close() {
            self.fav_delete_open = false;
            self.fav_delete_target = None;
        }
    }

    fn ui_favorites(&mut self, ui: &mut egui::Ui) {
        self.ui_fav_group_bar(ui);
        ui.add_space(Spacing::SM);
        let shown: Vec<(ColorEntry, String)> = self
            .favorites
            .iter()
            .filter(|f| match &self.fav_filter {
                None => true,
                Some(g) if g.is_empty() => f.group.trim().is_empty(),
                Some(g) => f.group.trim() == g,
            })
            .map(|f| (f.to_entry(), f.system.clone()))
            .collect();
        ui.label(
            RichText::new(format!("{} 个收藏", shown.len()))
                .text_style(theme::text_style_caption())
                .color(ThemeTokens::of(ui.visuals()).text_muted),
        );
        if shown.is_empty() {
            theme::card(ui, |ui| {
                let (title, sub) = if self.favorites.is_empty() {
                    ("还没有收藏", "在颜色详情里点「收藏」，色号会保存在本机。")
                } else {
                    ("这个分组是空的", "换一个分组，或先收藏几个颜色。")
                };
                theme::empty_state(ui, title, sub, None);
            });
            return;
        }
        egui::ScrollArea::vertical()
            .id_salt("fav_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let cols = ((ui.available_width() + Spacing::SM)
                    / (Spacing::SWATCH_W + Spacing::SM))
                    .floor() as usize;
                let cols = cols.max(1);
                let rows = shown.len().div_ceil(cols);
                for row in 0..rows {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = Spacing::SM;
                        for col in 0..cols {
                            let i = row * cols + col;
                            if i >= shown.len() {
                                break;
                            }
                            let (entry, sys) = &shown[i];
                            if color_swatch(ui, entry, self.cvd) {
                                self.open_detail(entry.clone(), sys);
                                self.detail_from_fav = true;
                            }
                        }
                    });
                    ui.add_space(Spacing::SM);
                }
            });
    }

    fn ui_fav_group_bar(&mut self, ui: &mut egui::Ui) {
        let groups = self.named_fav_groups();
        let mut create = false;
        let mut delete = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = Spacing::SM;
            ui.set_height(Spacing::BTN_HEIGHT);
            let reserved = Spacing::BTN_HEIGHT * 2.0 + Spacing::SM * 2.0;
            let scroll_w = (ui.available_width() - reserved).max(48.0);
            ui.allocate_ui_with_layout(
                Vec2::new(scroll_w, Spacing::BTN_HEIGHT),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    egui::ScrollArea::horizontal()
                        .id_salt("fav_group_scroll")
                        .auto_shrink([false, false])
                        .scroll_bar_visibility(
                            egui::scroll_area::ScrollBarVisibility::AlwaysHidden,
                        )
                        .drag_to_scroll(true)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = Spacing::SM;
                                if chip_toggle(ui, "全部", self.fav_filter.is_none()) {
                                    self.fav_filter = None;
                                }
                                if chip_toggle(
                                    ui,
                                    favorites::UNGROUPED,
                                    self.fav_filter.as_deref() == Some(""),
                                ) {
                                    self.fav_filter = Some(String::new());
                                }
                                for name in &groups {
                                    if chip_toggle(
                                        ui,
                                        name,
                                        self.fav_filter.as_deref() == Some(name.as_str()),
                                    ) {
                                        self.fav_filter = Some(name.clone());
                                    }
                                }
                            });
                        });
                },
            );
            if icon_btn(ui, "+", true, false) {
                create = true;
            }
            if icon_btn(ui, "−", !groups.is_empty(), true) {
                delete = true;
            }
        });
        if create {
            self.fav_create_open = true;
            self.fav_new_group.clear();
        }
        if delete {
            self.fav_delete_open = true;
            self.fav_delete_target = self
                .fav_filter
                .clone()
                .filter(|g| !g.is_empty())
                .or_else(|| groups.first().cloned());
        }
    }
}

fn harmony_group(
    ui: &mut egui::Ui,
    title: &str,
    colors: &[ColorEntry],
    detail: &mut Option<ColorEntry>,
    detail_system: &mut String,
    system: &str,
    cvd: CvdKind,
) {
    theme::section_card(ui, title, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(Spacing::SM);
            for c in colors {
                if color_swatch(ui, c, cvd) {
                    *detail = Some(c.clone());
                    *detail_system = system.to_owned();
                }
            }
        });
    });
}

fn scale_bar(
    ui: &mut egui::Ui,
    scale: &[ColorEntry],
    detail: &mut Option<ColorEntry>,
    detail_system: &mut String,
    system: &str,
    cvd: CvdKind,
) {
    let t = ThemeTokens::of(ui.visuals());
    let h = 48.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width().min(640.0), h), Sense::hover());
    let n = scale.len().max(1) as f32;
    let w = rect.width() / n;
    for (i, c) in scale.iter().enumerate() {
        let r = egui::Rect::from_min_size(rect.min + Vec2::new(i as f32 * w, 0.0), Vec2::new(w, h));
        ui.painter().rect_filled(r, 0.0, display_color32(c, cvd));
        let resp = ui
            .interact(r, ui.id().with(("scale", i)), Sense::click())
            .on_hover_text(&c.hex);
        if resp.has_focus() {
            theme::paint_focus_ring(ui, r, 0.0);
        }
        if resp.clicked() {
            *detail = Some(c.clone());
            *detail_system = system.to_owned();
        }
    }
    ui.painter().rect_stroke(
        rect,
        0.0,
        Stroke::new(1.0_f32, t.border),
        StrokeKind::Outside,
    );
}

fn display_color32(color: &ColorEntry, cvd: CvdKind) -> Color32 {
    let Some(rgb) = color.rgb() else {
        return color.color32();
    };
    let [r, g, b] = simulate_cvd(rgb, cvd);
    Color32::from_rgb(r, g, b)
}

fn color_swatch(ui: &mut egui::Ui, color: &ColorEntry, cvd: CvdKind) -> bool {
    let t = ThemeTokens::of(ui.visuals());
    let size = Vec2::new(Spacing::SWATCH_W, Spacing::SWATCH_H + 22.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let hover_t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.12);
    let pressed = resp.is_pointer_button_down_on();
    let paint = if pressed { rect.shrink(1.0) } else { rect };
    let chip = egui::Rect::from_min_size(
        paint.min,
        Vec2::new(paint.width(), Spacing::SWATCH_H - if pressed { 2.0 } else { 0.0 }),
    );
    if ui.is_rect_visible(rect) {
        let bg = theme::lerp_color(Color32::TRANSPARENT, t.hover_bg, hover_t);
        ui.painter()
            .rect_filled(paint, CornerRadius::same(6), bg);
        ui.painter()
            .rect_filled(chip, CornerRadius::same(4), display_color32(color, cvd));
        let stroke_c = theme::lerp_color(t.border, t.accent, hover_t);
        ui.painter().rect_stroke(
            chip,
            CornerRadius::same(4),
            Stroke::new(1.0_f32, stroke_c),
            StrokeKind::Outside,
        );
        ui.painter().text(
            egui::pos2(paint.center().x, chip.bottom() + 4.0),
            Align2::CENTER_TOP,
            &color.code,
            ui.style().text_styles[&theme::text_style_caption()].clone(),
            t.text_muted,
        );
    }
    if resp.has_focus() {
        theme::paint_focus_ring(ui, paint, Spacing::CONTROL_ROUNDING);
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        if color.name.is_empty() {
            resp.clone().on_hover_text(&color.hex);
        } else {
            resp.clone()
                .on_hover_text(format!("{}  {}", color.code, color.name));
        }
    }
    resp.clicked()
}

fn icon_btn(ui: &mut egui::Ui, label: &str, enabled: bool, danger: bool) -> bool {
    let t = ThemeTokens::of(ui.visuals());
    let size = Vec2::splat(Spacing::BTN_HEIGHT);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    let hover_t = ui.ctx().animate_bool_with_time(
        resp.id.with("hover"),
        enabled && resp.hovered(),
        0.12,
    );
    let pressed = enabled && resp.is_pointer_button_down_on();
    let paint = if pressed { rect.shrink(1.0) } else { rect };
    let fill = if !enabled {
        t.bg_secondary
    } else {
        theme::lerp_color(t.bg_secondary, t.hover_bg, hover_t)
    };
    let stroke = if !enabled {
        t.border
    } else if danger {
        theme::lerp_color(t.border, t.danger, hover_t.max(0.35))
    } else {
        theme::lerp_color(t.border, t.accent, hover_t)
    };
    ui.painter().rect(
        paint,
        CornerRadius::same(Spacing::CONTROL_ROUNDING as u8),
        fill,
        Stroke::new(1.0_f32, stroke),
        StrokeKind::Inside,
    );
    let font = ui.style().text_styles[&egui::TextStyle::Button].clone();
    let color = if !enabled {
        t.text_muted
    } else if danger {
        t.danger
    } else {
        t.accent
    };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, color);
    ui.painter().galley(
        egui::pos2(
            paint.center().x - galley.size().x * 0.5,
            paint.center().y - galley.size().y * 0.5,
        ),
        galley,
        color,
    );
    if enabled && resp.has_focus() {
        theme::paint_focus_ring(ui, paint, Spacing::CONTROL_ROUNDING);
    }
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    enabled && resp.clicked()
}

fn chip_toggle(ui: &mut egui::Ui, label: &str, on: bool) -> bool {
    let t = ThemeTokens::of(ui.visuals());
    let font = ui.style().text_styles[&egui::TextStyle::Button].clone();
    let galley = ui.painter().layout_no_wrap(
        label.to_string(),
        font,
        if on { t.accent } else { t.text_primary },
    );
    let size = Vec2::new(galley.size().x + 20.0, Spacing::BTN_HEIGHT);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let hover_t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.12);
    let pressed = resp.is_pointer_button_down_on();
    let paint = if pressed { rect.shrink(1.0) } else { rect };
    let fill = if on {
        t.accent_soft
    } else {
        theme::lerp_color(t.bg_secondary, t.hover_bg, hover_t)
    };
    let stroke = if on {
        t.accent
    } else {
        theme::lerp_color(t.border, t.accent, hover_t)
    };
    ui.painter().rect(
        paint,
        CornerRadius::same(Spacing::CONTROL_ROUNDING as u8),
        fill,
        Stroke::new(1.0_f32, stroke),
        StrokeKind::Inside,
    );
    if resp.has_focus() {
        theme::paint_focus_ring(ui, paint, Spacing::CONTROL_ROUNDING);
    }
    let text_pos = egui::pos2(
        paint.center().x - galley.size().x * 0.5,
        paint.center().y - galley.size().y * 0.5,
    );
    ui.painter().galley(
        text_pos,
        galley,
        if on { t.accent } else { t.text_primary },
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn code_hit_row(ui: &mut egui::Ui, sys: ColorSystem, entry: &ColorEntry, cvd: CvdKind) -> bool {
    let t = ThemeTokens::of(ui.visuals());
    let row = egui::Rect::from_min_size(ui.cursor().min, Vec2::new(ui.available_width(), 40.0));
    let resp = ui.allocate_rect(row, Sense::click());
    let hover_t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.12);
    let fill = theme::lerp_color(Color32::TRANSPARENT, t.hover_bg, hover_t);
    ui.painter()
        .rect_filled(resp.rect, CornerRadius::same(6), fill);
    let sw = egui::Rect::from_min_size(
        egui::pos2(resp.rect.left() + 8.0, resp.rect.top() + 6.0),
        Vec2::splat(28.0),
    );
    ui.painter()
        .rect_filled(sw, CornerRadius::same(4), display_color32(entry, cvd));
    ui.painter().text(
        egui::pos2(sw.right() + 10.0, resp.rect.center().y),
        Align2::LEFT_CENTER,
        format!("{}  {}  {}", sys.label(), entry.code, entry.hex),
        ui.style().text_styles[&theme::text_style_caption()].clone(),
        t.text_primary,
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn match_row(ui: &mut egui::Ui, hit: &crate::color::MatchHit, cvd: CvdKind) -> bool {
    let t = ThemeTokens::of(ui.visuals());
    let row = egui::Rect::from_min_size(ui.cursor().min, Vec2::new(ui.available_width(), 52.0));
    let resp = ui.allocate_rect(row, Sense::click());
    let hover_t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.12);
    let fill = theme::lerp_color(Color32::TRANSPARENT, t.hover_bg, hover_t);
    ui.painter()
        .rect_filled(resp.rect, CornerRadius::same(6), fill);
    let sw = egui::Rect::from_min_size(
        egui::pos2(resp.rect.left() + 8.0, resp.rect.top() + 8.0),
        Vec2::splat(36.0),
    );
    ui.painter()
        .rect_filled(sw, CornerRadius::same(4), display_color32(&hit.entry, cvd));
    ui.painter().text(
        egui::pos2(sw.right() + 10.0, resp.rect.top() + 14.0),
        Align2::LEFT_CENTER,
        &hit.entry.code,
        ui.style().text_styles[&egui::TextStyle::Body].clone(),
        t.text_primary,
    );
    let sub = if hit.entry.name.is_empty() {
        format!("ΔE00  {:.2}  {}", hit.delta_e, hit.entry.hex)
    } else {
        format!("ΔE00  {:.2}  {}  {}", hit.delta_e, hit.entry.hex, hit.entry.name)
    };
    ui.painter().text(
        egui::pos2(sw.right() + 10.0, resp.rect.top() + 34.0),
        Align2::LEFT_CENTER,
        sub,
        ui.style().text_styles[&theme::text_style_caption()].clone(),
        t.text_muted,
    );
    if resp.has_focus() {
        theme::paint_focus_ring(ui, resp.rect, Spacing::CONTROL_ROUNDING);
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn wcag_line(ui: &mut egui::Ui, label: &str, pass: bool, threshold: &str) {
    let t = ThemeTokens::of(ui.visuals());
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).color(t.text_primary));
        ui.label(
            RichText::new(if pass { "通过" } else { "未通过" })
                .color(if pass { t.success } else { t.danger }),
        );
        ui.label(
            RichText::new(threshold)
                .text_style(theme::text_style_caption())
                .color(t.text_muted),
        );
    });
}

fn kv(ui: &mut egui::Ui, k: &str, v: &str) {
    let t = ThemeTokens::of(ui.visuals());
    ui.horizontal(|ui| {
        ui.set_width(280.0);
        ui.label(
            RichText::new(k)
                .text_style(theme::text_style_caption())
                .color(t.text_muted),
        );
        ui.add_space(Spacing::SM);
        ui.label(
            RichText::new(v)
                .text_style(egui::TextStyle::Monospace)
                .color(t.text_primary),
        );
    });
}

fn copy_icon_btn(ui: &mut egui::Ui) -> bool {
    let t = ThemeTokens::of(ui.visuals());
    let font_h = ui.style().text_styles[&egui::TextStyle::Monospace].size;
    let size = Vec2::splat(font_h + 2.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let hover_t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.12);
    let color = theme::lerp_color(t.text_muted, t.accent, hover_t);
    let stroke = Stroke::new(1.0_f32, color);
    let icon = egui::Rect::from_center_size(rect.center(), Vec2::splat(font_h * 0.92));
    let w = icon.width();
    let h = icon.height();
    let back = egui::Rect::from_min_size(
        egui::pos2(icon.min.x + w * 0.28, icon.min.y),
        Vec2::new(w * 0.72, h * 0.72),
    );
    let front = egui::Rect::from_min_size(
        egui::pos2(icon.min.x, icon.min.y + h * 0.28),
        Vec2::new(w * 0.72, h * 0.72),
    );
    let rounding = CornerRadius::same(1);
    ui.painter()
        .rect_stroke(back, rounding, stroke, StrokeKind::Inside);
    ui.painter().rect(
        front,
        rounding,
        t.bg_elevated,
        stroke,
        StrokeKind::Inside,
    );
    if resp.has_focus() {
        theme::paint_focus_ring(ui, rect, 2.0);
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        resp.clone().on_hover_text("复制 HEX");
    }
    resp.clicked()
}

const WIN_BTN_W: f32 = 46.0;
const WIN_BTN_H: f32 = 32.0;

fn window_chrome(ctx: &egui::Context, t: ThemeTokens) {
    handle_resize_edges(ctx);
    let screen = ctx.screen_rect();
    ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        Id::new("win_border"),
    ))
    .rect_stroke(
        screen,
        0.0,
        Stroke::new(1.0_f32, t.border),
        StrokeKind::Inside,
    );

    let strip = egui::Rect::from_min_size(
        egui::pos2(screen.max.x - WIN_BTN_W * 3.0, screen.min.y),
        Vec2::new(WIN_BTN_W * 3.0, WIN_BTN_H),
    );
    let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    egui::Area::new(Id::new("win_caption"))
        .fixed_pos(strip.min)
        .order(egui::Order::Foreground)
        .interactable(true)
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            ui.horizontal(|ui| {
                if caption_btn(ui, t, false, CaptionGlyph::Min) {
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
                }
                if caption_btn(
                    ui,
                    t,
                    false,
                    if maximized {
                        CaptionGlyph::Restore
                    } else {
                        CaptionGlyph::Max
                    },
                ) {
                    ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
                }
                if caption_btn(ui, t, true, CaptionGlyph::Close) {
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            });
        });
}

fn handle_resize_edges(ctx: &egui::Context) {
    if ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
        return;
    }
    let Some(pos) = ctx.pointer_hover_pos() else {
        return;
    };
    let rect = ctx.screen_rect();
    let grip = 6.0;
    let left = pos.x <= rect.left() + grip;
    let right = pos.x >= rect.right() - grip;
    let top = pos.y <= rect.top() + grip;
    let bottom = pos.y >= rect.bottom() - grip;
    let dir = match (left, right, top, bottom) {
        (true, false, true, false) => Some(egui::ResizeDirection::NorthWest),
        (false, true, true, false) => Some(egui::ResizeDirection::NorthEast),
        (true, false, false, true) => Some(egui::ResizeDirection::SouthWest),
        (false, true, false, true) => Some(egui::ResizeDirection::SouthEast),
        (true, false, false, false) => Some(egui::ResizeDirection::West),
        (false, true, false, false) => Some(egui::ResizeDirection::East),
        (false, false, true, false) => Some(egui::ResizeDirection::North),
        (false, false, false, true) => Some(egui::ResizeDirection::South),
        _ => None,
    };
    let Some(dir) = dir else {
        return;
    };
    let cursor = match dir {
        egui::ResizeDirection::North | egui::ResizeDirection::South => {
            egui::CursorIcon::ResizeVertical
        }
        egui::ResizeDirection::East | egui::ResizeDirection::West => {
            egui::CursorIcon::ResizeHorizontal
        }
        egui::ResizeDirection::NorthEast | egui::ResizeDirection::SouthWest => {
            egui::CursorIcon::ResizeNeSw
        }
        egui::ResizeDirection::NorthWest | egui::ResizeDirection::SouthEast => {
            egui::CursorIcon::ResizeNwSe
        }
    };
    ctx.set_cursor_icon(cursor);
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
    }
}

#[derive(Clone, Copy)]
enum CaptionGlyph {
    Min,
    Max,
    Restore,
    Close,
}

fn caption_btn(ui: &mut egui::Ui, t: ThemeTokens, is_close: bool, glyph: CaptionGlyph) -> bool {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(WIN_BTN_W, WIN_BTN_H), Sense::click());
    let hover = resp.hovered();
    let fill = if hover && is_close {
        t.danger
    } else if hover {
        t.hover_bg
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, 0.0, fill);
    let color = if hover && is_close {
        Color32::WHITE
    } else {
        t.text_primary
    };
    let c = rect.center();
    let stroke = Stroke::new(1.15_f32, color);
    match glyph {
        CaptionGlyph::Min => {
            ui.painter().line_segment(
                [egui::pos2(c.x - 5.0, c.y), egui::pos2(c.x + 5.0, c.y)],
                stroke,
            );
        }
        CaptionGlyph::Max => {
            let r = egui::Rect::from_center_size(c, Vec2::splat(10.0));
            ui.painter()
                .rect_stroke(r, 0.0, stroke, StrokeKind::Outside);
        }
        CaptionGlyph::Restore => {
            let back = egui::Rect::from_center_size(c + Vec2::new(1.5, -1.5), Vec2::splat(8.0));
            let front = egui::Rect::from_center_size(c + Vec2::new(-1.5, 1.5), Vec2::splat(8.0));
            ui.painter()
                .rect_stroke(back, 0.0, stroke, StrokeKind::Outside);
            ui.painter().rect(
                front,
                0.0,
                if hover { t.hover_bg } else { t.bg_primary },
                stroke,
                StrokeKind::Outside,
            );
        }
        CaptionGlyph::Close => {
            ui.painter().line_segment(
                [
                    egui::pos2(c.x - 4.5, c.y - 4.5),
                    egui::pos2(c.x + 4.5, c.y + 4.5),
                ],
                stroke,
            );
            ui.painter().line_segment(
                [
                    egui::pos2(c.x + 4.5, c.y - 4.5),
                    egui::pos2(c.x - 4.5, c.y + 4.5),
                ],
                stroke,
            );
        }
    }
    if hover {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}

fn theme_toggle_btn(ui: &mut egui::Ui, dark_mode: bool) -> bool {
    let t = ThemeTokens::of(ui.visuals());
    let size = Vec2::splat(Spacing::BTN_HEIGHT);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let hover_t = ui
        .ctx()
        .animate_bool_with_time(resp.id.with("hover"), resp.hovered(), 0.12);
    let pressed = resp.is_pointer_button_down_on();
    let paint = if pressed { rect.shrink(1.0) } else { rect };
    let fill = theme::lerp_color(t.bg_secondary, t.hover_bg, hover_t);
    let stroke = theme::lerp_color(t.border, t.accent, hover_t);
    ui.painter().rect(
        paint,
        CornerRadius::same(Spacing::CONTROL_ROUNDING as u8),
        fill,
        Stroke::new(1.0_f32, stroke),
        StrokeKind::Inside,
    );
    let color = theme::lerp_color(t.text_primary, t.accent, hover_t);
    let c = paint.center();
    if dark_mode {
        ui.painter()
            .circle_stroke(c, 4.5, Stroke::new(1.2_f32, color));
        for i in 0..8 {
            let a = i as f32 * std::f32::consts::PI / 4.0;
            let inner = 6.5;
            let outer = 9.0;
            ui.painter().line_segment(
                [
                    c + inner * Vec2::angled(a),
                    c + outer * Vec2::angled(a),
                ],
                Stroke::new(1.2_f32, color),
            );
        }
    } else {
        ui.painter().circle_filled(c + Vec2::new(-1.2, 0.0), 6.0, color);
        ui.painter()
            .circle_filled(c + Vec2::new(2.2, -1.6), 5.0, fill);
    }
    if resp.has_focus() {
        theme::paint_focus_ring(ui, paint, Spacing::CONTROL_ROUNDING);
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        resp.clone().on_hover_text(if dark_mode {
            "切换浅色"
        } else {
            "切换深色"
        });
    }
    resp.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_does_not_request_continuous_repaint() {
        let ctx = egui::Context::default();
        theme::apply_theme(&ctx, true);
        let mut app = ColorToolsApp {
            library: Library::load(),
            page: Page::Series,
            system: ColorSystem::Ral,
            filter: String::new(),
            detail: None,
            detail_system: String::new(),
            hex_input: "#3B82F6".to_owned(),
            fg_hex: "#111827".to_owned(),
            bg_hex: "#FFFFFF".to_owned(),
            copy_until: None,
            dark_mode: true,
            favorites: Vec::new(),
            picker: ScreenPicker::default(),
            pick_target: HexField::Working,
            hsl: rgb_to_hsl([0x3B, 0x82, 0xF6]),
            hsl_src_hex: Some("#3B82F6".to_owned()),
            code_query: String::new(),
            match_from: None,
            cvd: CvdKind::None,
            image_tex: None,
            image_name: String::new(),
            image_colors: Vec::new(),
            image_error: None,
            fav_pending: None,
            fav_pick_move: false,
            fav_new_group: String::new(),
            fav_create_open: false,
            fav_delete_open: false,
            fav_delete_target: None,
            fav_filter: None,
            fav_groups: Vec::new(),
            detail_from_fav: false,
            hex_jump_open: false,
            hex_jump_input: String::new(),
            hex_jump_focus: false,
        };

        for page in [
            Page::Series,
            Page::Harmony,
            Page::Match,
            Page::Image,
            Page::Contrast,
            Page::Favorites,
        ] {
            app.page = page;
            let mut last_delay = Duration::ZERO;
            let mut last_causes = Vec::new();
            for frame in 0..6 {
                let raw_input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1080.0, 680.0),
                    )),
                    time: Some(frame as f64 * 0.5),
                    ..Default::default()
                };
                let full_output = ctx.run(raw_input, |ctx| {
                    app.render_ui(ctx);
                });
                last_delay = full_output
                    .viewport_output
                    .get(&egui::ViewportId::ROOT)
                    .map(|v| v.repaint_delay)
                    .unwrap_or(Duration::MAX);
                last_causes = ctx.repaint_causes();
            }
            assert_eq!(
                last_delay,
                Duration::MAX,
                "idle leak on {:?}: delay={:?}, causes={:?}",
                page.title(),
                last_delay,
                last_causes
            );
        }
    }
}
