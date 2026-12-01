use crate::settings::{AccentPreset, DensityMode, FontChoice, ThemeMode};
use eframe::egui::{self, Color32, CornerRadius, Shadow, Stroke};
use std::sync::Arc;

/// Win10 (MDL2 + Fluent 1) 全局锁定 0px 纯直角圆角常量
pub const WIN10_RADIUS: CornerRadius = CornerRadius::ZERO;

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub bg_canvas: Color32,
    pub bg_surface: Color32,
    pub bg_control: Color32,
    pub bg_control_alt: Color32,
    pub bg_hover: Color32,
    pub bg_pressed: Color32,
    pub bg_selected: Color32,
    pub bg_nav_selected: Color32,
    pub bg_disabled: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub text_disabled: Color32,
    pub text_on_accent: Color32,
    pub border_subtle: Color32,
    pub border_control: Color32,
    pub border_strong: Color32,
    pub accent_primary: Color32,
    pub accent_hover: Color32,
    pub accent_pressed: Color32,
    pub accent_subtle: Color32,
    pub status_success: Color32,
    pub status_success_bg: Color32,
    pub status_success_border: Color32,
    pub status_warning: Color32,
    pub status_warning_bg: Color32,
    pub status_warning_border: Color32,
    pub status_danger: Color32,
    pub status_danger_btn: Color32,
    pub status_danger_hover: Color32,
    pub status_danger_bg: Color32,
    pub status_danger_border: Color32,
    pub status_info: Color32,
    pub status_info_bg: Color32,
    pub status_info_border: Color32,
}

#[derive(Debug, Clone, Copy)]
pub struct DensityMetrics {
    pub header_pad_x: i8,
    pub header_pad_y: i8,
    pub page_pad: i8,
    pub card_pad: i8,
    pub section_gap: f32,
    pub row_gap: f32,
    pub control_height: f32,
    pub nav_item_height: f32,
    pub body_size: f32,
    pub secondary_size: f32,
    pub caption_size: f32,
    pub h1_size: f32,
    pub h2_size: f32,
    pub h3_size: f32,
}

impl DensityMetrics {
    /// 严格遵循 4px 基础栅格（间距 4 / 8 / 12 / 16 / 20 / 24px），常规控件高度锁定 32px（标准）/ 26px（紧凑）
    pub fn from_mode(mode: DensityMode, font: FontChoice) -> Self {
        let kai_bump = if font == FontChoice::FzGwKai { 1.0 } else { 0.0 };
        match mode {
            DensityMode::Standard => Self {
                header_pad_x: 24,
                header_pad_y: 16,
                page_pad: 20,
                card_pad: 16,
                section_gap: 16.0,
                row_gap: 8.0,
                control_height: 32.0,
                nav_item_height: 36.0,
                body_size: 14.0 + kai_bump,
                secondary_size: 13.0 + kai_bump,
                caption_size: 12.0 + kai_bump,
                h1_size: 24.0 + kai_bump,
                h2_size: 18.0 + kai_bump,
                h3_size: 15.0 + kai_bump,
            },
            DensityMode::Compact => Self {
                header_pad_x: 16,
                header_pad_y: 12,
                page_pad: 12,
                card_pad: 12,
                section_gap: 12.0,
                row_gap: 8.0,
                control_height: 26.0,
                nav_item_height: 30.0,
                body_size: 13.0 + kai_bump,
                secondary_size: 12.0 + kai_bump,
                caption_size: 11.5 + kai_bump,
                h1_size: 20.0 + kai_bump,
                h2_size: 16.0 + kai_bump,
                h3_size: 14.0 + kai_bump,
            },
        }
    }
}

pub fn hex_color(c: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

pub fn resolve_palette(theme: ThemeMode, accent: AccentPreset) -> Palette {
    let dark = match theme {
        ThemeMode::Dark => true,
        ThemeMode::Light => false,
        ThemeMode::System => crate::system::is_windows_dark_theme(),
    };

    // Win10 经典系统强调色预设（默认微软蓝 #0078D4）
    let (ac_pri, ac_hov, ac_prs, ac_sub, bg_sel, on_ac) = match (accent, dark) {
        (AccentPreset::Blue, false) => (
            Color32::from_rgb(0x00, 0x78, 0xD4),
            Color32::from_rgb(0x10, 0x6E, 0xBE),
            Color32::from_rgb(0x00, 0x5A, 0x9E),
            Color32::from_rgb(0xE6, 0xF2, 0xFB),
            Color32::from_rgb(0xDA, 0xEC, 0xFA),
            Color32::WHITE,
        ),
        (AccentPreset::Blue, true) => (
            Color32::from_rgb(0x4C, 0xC2, 0xFF),
            Color32::from_rgb(0x66, 0xCC, 0xFF),
            Color32::from_rgb(0x29, 0xA3, 0xE0),
            Color32::from_rgb(0x13, 0x2A, 0x3D),
            Color32::from_rgb(0x18, 0x36, 0x4F),
            Color32::from_rgb(0x11, 0x11, 0x11),
        ),
        (AccentPreset::Teal, false) => (
            Color32::from_rgb(0x00, 0x85, 0x75),
            Color32::from_rgb(0x00, 0x6B, 0x5E),
            Color32::from_rgb(0x00, 0x52, 0x48),
            Color32::from_rgb(0xE6, 0xF5, 0xF3),
            Color32::from_rgb(0xD9, 0xEF, 0xEC),
            Color32::WHITE,
        ),
        (AccentPreset::Teal, true) => (
            Color32::from_rgb(0x2B, 0xB6, 0xA8),
            Color32::from_rgb(0x47, 0xC7, 0xBA),
            Color32::from_rgb(0x1E, 0x96, 0x8A),
            Color32::from_rgb(0x12, 0x2E, 0x2B),
            Color32::from_rgb(0x18, 0x3B, 0x37),
            Color32::from_rgb(0x11, 0x11, 0x11),
        ),
        (AccentPreset::Indigo, false) => (
            Color32::from_rgb(0x6B, 0x69, 0xD6),
            Color32::from_rgb(0x58, 0x56, 0xC2),
            Color32::from_rgb(0x46, 0x44, 0xA8),
            Color32::from_rgb(0xF0, 0xEF, 0xFC),
            Color32::from_rgb(0xE5, 0xE4, 0xFA),
            Color32::WHITE,
        ),
        (AccentPreset::Indigo, true) => (
            Color32::from_rgb(0x8E, 0x8C, 0xD8),
            Color32::from_rgb(0xA3, 0xA1, 0xE3),
            Color32::from_rgb(0x72, 0x70, 0xC4),
            Color32::from_rgb(0x23, 0x22, 0x3D),
            Color32::from_rgb(0x2B, 0x2A, 0x4A),
            Color32::from_rgb(0x11, 0x11, 0x11),
        ),
        (AccentPreset::Amber, false) => (
            Color32::from_rgb(0xD8, 0x3B, 0x01),
            Color32::from_rgb(0xB5, 0x31, 0x00),
            Color32::from_rgb(0x91, 0x27, 0x00),
            Color32::from_rgb(0xFF, 0xF0, 0xE8),
            Color32::from_rgb(0xFD, 0xE4, 0xD8),
            Color32::WHITE,
        ),
        (AccentPreset::Amber, true) => (
            Color32::from_rgb(0xF7, 0x63, 0x0C),
            Color32::from_rgb(0xFF, 0x7D, 0x33),
            Color32::from_rgb(0xD4, 0x52, 0x06),
            Color32::from_rgb(0x36, 0x1D, 0x0F),
            Color32::from_rgb(0x45, 0x25, 0x13),
            Color32::from_rgb(0x11, 0x11, 0x11),
        ),
    };

    if dark {
        Palette {
            dark: true,
            bg_canvas: Color32::from_rgb(0x17, 0x17, 0x17),
            bg_surface: Color32::from_rgb(0x1F, 0x1F, 0x1F),
            bg_control: Color32::from_rgb(0x2B, 0x2B, 0x2B),
            bg_control_alt: Color32::from_rgb(0x33, 0x33, 0x33),
            bg_hover: Color32::from_rgb(0x38, 0x38, 0x38),
            bg_pressed: Color32::from_rgb(0x47, 0x47, 0x47),
            bg_selected: bg_sel,
            bg_nav_selected: Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x18),
            bg_disabled: Color32::from_rgb(0x24, 0x24, 0x24),
            text_primary: Color32::WHITE,
            text_secondary: Color32::from_rgb(0xCC, 0xCC, 0xCC),
            text_muted: Color32::from_rgb(0x99, 0x99, 0x99),
            text_disabled: Color32::from_rgb(0x66, 0x66, 0x66),
            text_on_accent: on_ac,
            border_subtle: Color32::from_rgb(0x33, 0x33, 0x33),
            border_control: Color32::from_rgb(0x59, 0x59, 0x59),
            border_strong: Color32::from_rgb(0x8A, 0x8A, 0x8A),
            accent_primary: ac_pri,
            accent_hover: ac_hov,
            accent_pressed: ac_prs,
            accent_subtle: ac_sub,
            // Win10 语义状态色（深色高对比适配）
            status_success: Color32::from_rgb(0x54, 0xB0, 0x54),
            status_success_bg: Color32::from_rgb(0x1A, 0x2B, 0x1A),
            status_success_border: Color32::from_rgb(0x2E, 0x6B, 0x2E),
            status_warning: Color32::from_rgb(0xFF, 0x8C, 0x00),
            status_warning_bg: Color32::from_rgb(0x33, 0x20, 0x10),
            status_warning_border: Color32::from_rgb(0x7A, 0x42, 0x14),
            status_danger: Color32::from_rgb(0xF1, 0x70, 0x7A),
            status_danger_btn: Color32::from_rgb(0xE8, 0x11, 0x23),
            status_danger_hover: Color32::from_rgb(0xC5, 0x0F, 0x1F),
            status_danger_bg: Color32::from_rgb(0x3B, 0x15, 0x18),
            status_danger_border: Color32::from_rgb(0x7A, 0x24, 0x2B),
            status_info: Color32::from_rgb(0x4C, 0xC2, 0xFF),
            status_info_bg: Color32::from_rgb(0x13, 0x2A, 0x3D),
            status_info_border: Color32::from_rgb(0x1F, 0x54, 0x80),
        }
    } else {
        Palette {
            dark: false,
            bg_canvas: Color32::from_rgb(0xF2, 0xF2, 0xF2),
            bg_surface: Color32::WHITE,
            bg_control: Color32::WHITE,
            bg_control_alt: Color32::from_rgb(0xE6, 0xE6, 0xE6),
            bg_hover: Color32::from_rgb(0xEA, 0xEA, 0xEA),
            bg_pressed: Color32::from_rgb(0xD6, 0xD6, 0xD6),
            bg_selected: bg_sel,
            bg_nav_selected: Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 0x12),
            bg_disabled: Color32::from_rgb(0xF0, 0xF0, 0xF0),
            text_primary: Color32::from_rgb(0x11, 0x11, 0x11),
            text_secondary: Color32::from_rgb(0x4A, 0x4A, 0x4A),
            text_muted: Color32::from_rgb(0x6E, 0x6E, 0x6E),
            text_disabled: Color32::from_rgb(0x9E, 0x9E, 0x9E),
            text_on_accent: on_ac,
            border_subtle: Color32::from_rgb(0xE1, 0xE1, 0xE1),
            border_control: Color32::from_rgb(0xBD, 0xBD, 0xBD),
            border_strong: Color32::from_rgb(0x7A, 0x7A, 0x7A),
            accent_primary: ac_pri,
            accent_hover: ac_hov,
            accent_pressed: ac_prs,
            accent_subtle: ac_sub,
            // 经典微软 Win10 状态语义色（就绪 #107C10、警告 #D83B01、错误 #E81123、信息 #0078D4）
            status_success: Color32::from_rgb(0x10, 0x7C, 0x10),
            status_success_bg: Color32::from_rgb(0xEA, 0xF6, 0xEC),
            status_success_border: Color32::from_rgb(0x9F, 0xD5, 0xA6),
            status_warning: Color32::from_rgb(0xD8, 0x3B, 0x01),
            status_warning_bg: Color32::from_rgb(0xFF, 0xF0, 0xE8),
            status_warning_border: Color32::from_rgb(0xF0, 0xB6, 0x9C),
            status_danger: Color32::from_rgb(0xE8, 0x11, 0x23),
            status_danger_btn: Color32::from_rgb(0xE8, 0x11, 0x23),
            status_danger_hover: Color32::from_rgb(0xC5, 0x0F, 0x1F),
            status_danger_bg: Color32::from_rgb(0xFD, 0xE7, 0xE9),
            status_danger_border: Color32::from_rgb(0xF4, 0xA9, 0xB0),
            status_info: Color32::from_rgb(0x00, 0x78, 0xD4),
            status_info_bg: Color32::from_rgb(0xE6, 0xF2, 0xFB),
            status_info_border: Color32::from_rgb(0x9C, 0xCB, 0xF0),
        }
    }
}

pub fn setup_fonts(ctx: &egui::Context, choice: FontChoice) {
    let mut fonts = egui::FontDefinitions::default();

    // 静态嵌入方正公文楷体（符合 egui-ui.md）
    fonts.font_data.insert(
        "fzgwkai".to_owned(),
        Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/fonts/FZGWKaiS.ttf"
        ))),
    );

    // 可选加载系统原生微软雅黑 UI 与 Consolas，便于在界面内实时对比效果
    let has_yahei = std::fs::read(r"C:\Windows\Fonts\msyh.ttc")
        .ok()
        .map(|bytes| {
            fonts
                .font_data
                .insert("msyh".to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
        })
        .is_some();

    let has_mono = std::fs::read(r"C:\Windows\Fonts\consola.ttf")
        .ok()
        .map(|bytes| {
            fonts.font_data.insert(
                "consola".to_owned(),
                Arc::new(egui::FontData::from_owned(bytes)),
            );
        })
        .is_some();

    {
        let prop = fonts.families.entry(egui::FontFamily::Proportional).or_default();
        match choice {
            FontChoice::FzGwKai => {
                prop.insert(0, "fzgwkai".to_owned());
                if has_yahei {
                    prop.insert(1, "msyh".to_owned());
                }
            }
            FontChoice::MicrosoftYaHei => {
                if has_yahei {
                    prop.insert(0, "msyh".to_owned());
                } else {
                    prop.insert(0, "fzgwkai".to_owned());
                }
            }
        }
    }
    {
        let mono = fonts.families.entry(egui::FontFamily::Monospace).or_default();
        match choice {
            FontChoice::FzGwKai => {
                mono.insert(0, "fzgwkai".to_owned());
                if has_mono {
                    mono.insert(1, "consola".to_owned());
                }
            }
            FontChoice::MicrosoftYaHei => {
                if has_mono {
                    mono.insert(0, "consola".to_owned());
                }
                if has_yahei {
                    mono.insert(usize::from(has_mono), "msyh".to_owned());
                }
            }
        }
    }

    ctx.set_fonts(fonts);
}

pub fn apply_theme(ctx: &egui::Context, p: Palette, m: DensityMetrics) {
    let mut style = (*ctx.style()).clone();
    // 统一文本可选规范：所有非交互展示文本均允许鼠标拖动选中与复制
    style.interaction.selectable_labels = true;
    // Win10 4px 基础栅格
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 4.0);
    style.spacing.interact_size = egui::vec2(40.0, m.control_height);
    style.spacing.scroll = egui::style::ScrollStyle::thin();

    let mut v = if p.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    v.panel_fill = p.bg_canvas;
    v.window_fill = p.bg_surface;
    v.extreme_bg_color = p.bg_control;
    v.faint_bg_color = p.bg_control_alt;
    v.window_stroke = Stroke::new(1.0, p.border_control);
    v.window_corner_radius = WIN10_RADIUS;
    v.window_shadow = Shadow::NONE;
    v.popup_shadow = Shadow::NONE;
    v.override_text_color = Some(p.text_primary);

    v.widgets.noninteractive.bg_fill = p.bg_surface;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border_subtle);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text_primary);
    v.widgets.noninteractive.corner_radius = WIN10_RADIUS;

    v.widgets.inactive.bg_fill = p.bg_control;
    v.widgets.inactive.weak_bg_fill = p.bg_control;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border_control);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text_primary);
    v.widgets.inactive.corner_radius = WIN10_RADIUS;

    v.widgets.hovered.bg_fill = p.bg_hover;
    v.widgets.hovered.weak_bg_fill = p.bg_hover;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, p.border_strong);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, p.text_primary);
    v.widgets.hovered.corner_radius = WIN10_RADIUS;
    v.widgets.hovered.expansion = 0.0;

    // Win10 规则：输入框聚焦或控件激活时，边框直接加粗为 2px 强调色实线
    v.widgets.active.bg_fill = p.bg_pressed;
    v.widgets.active.weak_bg_fill = p.bg_pressed;
    v.widgets.active.bg_stroke = Stroke::new(2.0, p.accent_primary);
    v.widgets.active.fg_stroke = Stroke::new(1.0, p.text_primary);
    v.widgets.active.corner_radius = WIN10_RADIUS;
    v.widgets.active.expansion = 0.0;

    v.widgets.open.bg_fill = p.bg_hover;
    v.widgets.open.bg_stroke = Stroke::new(2.0, p.accent_primary);
    v.widgets.open.fg_stroke = Stroke::new(1.0, p.text_primary);
    v.widgets.open.corner_radius = WIN10_RADIUS;

    // 文本选区高对比配色
    v.selection.bg_fill = p.bg_selected;
    v.selection.stroke = Stroke::new(1.5, p.text_primary);

    style.visuals = v;
    ctx.set_style(style);
}
