use crate::settings::{AccentPreset, DensityMode, FontChoice, ThemeMode};
use eframe::egui::{self, Color32, CornerRadius, Shadow, Stroke};
use std::sync::Arc;

/// 澄明原生工具风：全局 0px 纯直角（Win10 方块观感），所有控件、卡片与弹窗统一使用。
pub const SQUARE_RADIUS: CornerRadius = CornerRadius::ZERO;

/// 统一动效时长入口：毫秒；减少动画时返回 0ms，并硬钳位 <= 200ms。
pub fn motion_duration(requested_ms: f32) -> f32 {
    if crate::system::prefers_reduced_motion() {
        0.0
    } else {
        requested_ms.clamp(0.0, 200.0)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub bg_canvas: Color32,
    pub bg_surface: Color32,
    pub bg_surface_nested: Color32,
    pub bg_control: Color32,
    pub bg_control_alt: Color32,
    pub bg_hover: Color32,
    pub bg_pressed: Color32,
    pub bg_selected: Color32,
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
    pub focus_ring: Color32,
    pub overlay_scrim: Color32,
    /// 图表固定系列色（不随品牌强调色切换，顺序使用）
    pub chart_series: [Color32; 6],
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
    pub fn from_mode(mode: DensityMode, font: FontChoice) -> Self {
        let kai_bump = if font == FontChoice::FzGwKai { 1.0 } else { 0.0 };
        match mode {
            DensityMode::Standard => Self {
                header_pad_x: 24,
                header_pad_y: 14,
                page_pad: 20,
                card_pad: 16,
                section_gap: 16.0,
                row_gap: 10.0,
                control_height: 34.0,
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
                header_pad_y: 10,
                page_pad: 12,
                card_pad: 12,
                section_gap: 10.0,
                row_gap: 8.0,
                control_height: 28.0,
                nav_item_height: 30.0,
                body_size: 13.0 + kai_bump,
                secondary_size: 12.0 + kai_bump,
                caption_size: 11.5 + kai_bump,
                h1_size: 21.0 + kai_bump,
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

    let (ac_pri, ac_hov, ac_prs, ac_sub, bg_sel, on_ac) = match (accent, dark) {
        (AccentPreset::Blue, false) => (
            Color32::from_rgb(0x1F, 0x6F, 0xEB),
            Color32::from_rgb(0x15, 0x57, 0xC0),
            Color32::from_rgb(0x0F, 0x46, 0x99),
            Color32::from_rgb(0xE8, 0xF1, 0xFE),
            Color32::from_rgb(0xE1, 0xEC, 0xFD),
            Color32::WHITE,
        ),
        (AccentPreset::Blue, true) => (
            Color32::from_rgb(0x5E, 0xA6, 0xF8),
            Color32::from_rgb(0x7B, 0xB8, 0xFB),
            Color32::from_rgb(0x3F, 0x8F, 0xE8),
            Color32::from_rgb(0x16, 0x28, 0x3F),
            Color32::from_rgb(0x1B, 0x31, 0x4C),
            Color32::from_rgb(0x08, 0x10, 0x18),
        ),
        (AccentPreset::Teal, false) => (
            Color32::from_rgb(0x0E, 0x7A, 0x6D),
            Color32::from_rgb(0x0B, 0x63, 0x59),
            Color32::from_rgb(0x08, 0x4E, 0x46),
            Color32::from_rgb(0xE7, 0xF6, 0xF3),
            Color32::from_rgb(0xE1, 0xF3, 0xF0),
            Color32::WHITE,
        ),
        (AccentPreset::Teal, true) => (
            Color32::from_rgb(0x46, 0xC2, 0xB2),
            Color32::from_rgb(0x62, 0xCF, 0xC1),
            Color32::from_rgb(0x33, 0xA6, 0x97),
            Color32::from_rgb(0x19, 0x35, 0x32),
            Color32::from_rgb(0x1D, 0x3D, 0x39),
            Color32::from_rgb(0x0B, 0x16, 0x15),
        ),
        (AccentPreset::Indigo, false) => (
            Color32::from_rgb(0x4F, 0x46, 0xE5),
            Color32::from_rgb(0x43, 0x38, 0xCA),
            Color32::from_rgb(0x37, 0x30, 0xA3),
            Color32::from_rgb(0xEE, 0xF0, 0xFE),
            Color32::from_rgb(0xE8, 0xEA, 0xFC),
            Color32::WHITE,
        ),
        (AccentPreset::Indigo, true) => (
            Color32::from_rgb(0x81, 0x8C, 0xF8),
            Color32::from_rgb(0x9C, 0xA5, 0xFA),
            Color32::from_rgb(0x63, 0x66, 0xF1),
            Color32::from_rgb(0x25, 0x26, 0x47),
            Color32::from_rgb(0x2B, 0x2D, 0x54),
            Color32::from_rgb(0x0F, 0x10, 0x20),
        ),
        (AccentPreset::Amber, false) => (
            Color32::from_rgb(0xB4, 0x53, 0x09),
            Color32::from_rgb(0x92, 0x40, 0x0E),
            Color32::from_rgb(0x78, 0x35, 0x0F),
            Color32::from_rgb(0xFE, 0xF5, 0xE7),
            Color32::from_rgb(0xFD, 0xEF, 0xD9),
            Color32::WHITE,
        ),
        (AccentPreset::Amber, true) => (
            Color32::from_rgb(0xF5, 0xB0, 0x41),
            Color32::from_rgb(0xF7, 0xC0, 0x65),
            Color32::from_rgb(0xD9, 0x95, 0x29),
            Color32::from_rgb(0x3B, 0x2D, 0x16),
            Color32::from_rgb(0x42, 0x32, 0x18),
            Color32::from_rgb(0x18, 0x12, 0x07),
        ),
    };

    if dark {
        Palette {
            dark: true,
            bg_canvas: Color32::from_rgb(0x0F, 0x14, 0x1B),
            bg_surface: Color32::from_rgb(0x17, 0x1D, 0x26),
            bg_surface_nested: Color32::from_rgb(0x1C, 0x24, 0x30),
            bg_control: Color32::from_rgb(0x1D, 0x25, 0x31),
            bg_control_alt: Color32::from_rgb(0x13, 0x19, 0x22),
            bg_hover: Color32::from_rgb(0x24, 0x2E, 0x3C),
            bg_pressed: Color32::from_rgb(0x2E, 0x3A, 0x4B),
            bg_selected: bg_sel,
            bg_disabled: Color32::from_rgb(0x14, 0x1A, 0x22),
            text_primary: Color32::from_rgb(0xF2, 0xF5, 0xFA),
            text_secondary: Color32::from_rgb(0xB3, 0xC0, 0xD0),
            text_muted: Color32::from_rgb(0x84, 0x92, 0xA6),
            text_disabled: Color32::from_rgb(0x55, 0x62, 0x74),
            text_on_accent: on_ac,
            border_subtle: Color32::from_rgb(0x23, 0x2C, 0x38),
            border_control: Color32::from_rgb(0x35, 0x41, 0x4F),
            border_strong: Color32::from_rgb(0x5B, 0x6B, 0x80),
            accent_primary: ac_pri,
            accent_hover: ac_hov,
            accent_pressed: ac_prs,
            accent_subtle: ac_sub,
            status_success: Color32::from_rgb(0x5C, 0xC8, 0x64),
            status_success_bg: Color32::from_rgb(0x1B, 0x2E, 0x1E),
            status_success_border: Color32::from_rgb(0x2C, 0x53, 0x32),
            status_warning: Color32::from_rgb(0xF2, 0xB8, 0x4B),
            status_warning_bg: Color32::from_rgb(0x33, 0x29, 0x14),
            status_warning_border: Color32::from_rgb(0x5E, 0x4A, 0x1E),
            status_danger: Color32::from_rgb(0xF1, 0x70, 0x7B),
            status_danger_btn: Color32::from_rgb(0xC4, 0x2B, 0x1C),
            status_danger_hover: Color32::from_rgb(0xD8, 0x3B, 0x2E),
            status_danger_bg: Color32::from_rgb(0x3A, 0x1E, 0x22),
            status_danger_border: Color32::from_rgb(0x69, 0x31, 0x39),
            status_info: Color32::from_rgb(0x5C, 0xB3, 0xFA),
            status_info_bg: Color32::from_rgb(0x1B, 0x2D, 0x40),
            status_info_border: Color32::from_rgb(0x2C, 0x4E, 0x70),
            focus_ring: ac_hov,
            overlay_scrim: Color32::from_rgba_unmultiplied(0, 0, 0, 115),
            chart_series: [
                Color32::from_rgb(0x5E, 0xA6, 0xF8),
                Color32::from_rgb(0x46, 0xC2, 0xB2),
                Color32::from_rgb(0x81, 0x8C, 0xF8),
                Color32::from_rgb(0xF5, 0xB0, 0x41),
                Color32::from_rgb(0xF0, 0x7A, 0x8A),
                Color32::from_rgb(0x98, 0xA6, 0xB8),
            ],
        }
    } else {
        Palette {
            dark: false,
            bg_canvas: Color32::from_rgb(0xEE, 0xF1, 0xF6),
            bg_surface: Color32::WHITE,
            bg_surface_nested: Color32::from_rgb(0xF7, 0xF9, 0xFC),
            bg_control: Color32::WHITE,
            bg_control_alt: Color32::from_rgb(0xF2, 0xF5, 0xF9),
            bg_hover: Color32::from_rgb(0xE9, 0xEE, 0xF5),
            bg_pressed: Color32::from_rgb(0xDC, 0xE4, 0xEF),
            bg_selected: bg_sel,
            bg_disabled: Color32::from_rgb(0xF4, 0xF6, 0xF9),
            text_primary: Color32::from_rgb(0x10, 0x18, 0x28),
            text_secondary: Color32::from_rgb(0x47, 0x54, 0x67),
            text_muted: Color32::from_rgb(0x6B, 0x7A, 0x90),
            text_disabled: Color32::from_rgb(0x98, 0xA2, 0xB3),
            text_on_accent: on_ac,
            border_subtle: Color32::from_rgb(0xE1, 0xE7, 0xF0),
            border_control: Color32::from_rgb(0xCB, 0xD5, 0xE1),
            border_strong: Color32::from_rgb(0x97, 0xA5, 0xB8),
            accent_primary: ac_pri,
            accent_hover: ac_hov,
            accent_pressed: ac_prs,
            accent_subtle: ac_sub,
            status_success: Color32::from_rgb(0x10, 0x7C, 0x10),
            status_success_bg: Color32::from_rgb(0xEA, 0xF6, 0xEC),
            status_success_border: Color32::from_rgb(0xBF, 0xE0, 0xC4),
            status_warning: Color32::from_rgb(0x9D, 0x5D, 0x00),
            status_warning_bg: Color32::from_rgb(0xFF, 0xF4, 0xCE),
            status_warning_border: Color32::from_rgb(0xEE, 0xD2, 0x7B),
            status_danger: Color32::from_rgb(0xC4, 0x2B, 0x1C),
            status_danger_btn: Color32::from_rgb(0xC4, 0x2B, 0x1C),
            status_danger_hover: Color32::from_rgb(0xA4, 0x26, 0x1A),
            status_danger_bg: Color32::from_rgb(0xFD, 0xE7, 0xE9),
            status_danger_border: Color32::from_rgb(0xF1, 0xB8, 0xBD),
            status_info: Color32::from_rgb(0x0F, 0x6C, 0xBD),
            status_info_bg: Color32::from_rgb(0xEB, 0xF4, 0xFC),
            status_info_border: Color32::from_rgb(0xB9, 0xD7, 0xF3),
            focus_ring: ac_pri,
            overlay_scrim: Color32::from_rgba_unmultiplied(0, 0, 0, 115),
            chart_series: [
                Color32::from_rgb(0x1F, 0x6F, 0xEB),
                Color32::from_rgb(0x0E, 0x7A, 0x6D),
                Color32::from_rgb(0x4F, 0x46, 0xE5),
                Color32::from_rgb(0xB4, 0x53, 0x09),
                Color32::from_rgb(0xBE, 0x3E, 0x52),
                Color32::from_rgb(0x5B, 0x6B, 0x80),
            ],
        }
    }
}

pub fn setup_fonts(ctx: &egui::Context, choice: FontChoice) {
    let mut fonts = egui::FontDefinitions::default();

// 静态嵌入方正公文楷体（符合澄明原生工具风）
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
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(14.0, 6.0);
    style.spacing.interact_size = egui::vec2(40.0, m.control_height);
    let mut scroll = egui::style::ScrollStyle::solid();
    scroll.floating = false;
    scroll.bar_width = 6.0;
    scroll.bar_inner_margin = 8.0;
    scroll.bar_outer_margin = 2.0;
    style.spacing.scroll = scroll;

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
    v.window_corner_radius = SQUARE_RADIUS;
    v.window_shadow = Shadow::NONE;
    v.popup_shadow = Shadow::NONE;
    v.override_text_color = Some(p.text_primary);

    v.widgets.noninteractive.bg_fill = p.bg_surface;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border_subtle);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text_primary);
    v.widgets.noninteractive.corner_radius = SQUARE_RADIUS;

    v.widgets.inactive.bg_fill = p.bg_control;
    v.widgets.inactive.weak_bg_fill = p.bg_control;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border_control);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text_primary);
    v.widgets.inactive.corner_radius = SQUARE_RADIUS;

    v.widgets.hovered.bg_fill = p.bg_hover;
    v.widgets.hovered.weak_bg_fill = p.bg_hover;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, p.border_strong);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, p.text_primary);
    v.widgets.hovered.corner_radius = SQUARE_RADIUS;
    v.widgets.hovered.expansion = 0.0;

    v.widgets.active.bg_fill = p.bg_pressed;
    v.widgets.active.weak_bg_fill = p.bg_pressed;
    v.widgets.active.bg_stroke = Stroke::new(1.0, p.accent_primary);
    v.widgets.active.fg_stroke = Stroke::new(1.0, p.text_primary);
    v.widgets.active.corner_radius = SQUARE_RADIUS;
    v.widgets.active.expansion = 0.0;

    v.widgets.open.bg_fill = p.bg_hover;
    v.widgets.open.bg_stroke = Stroke::new(1.0, p.focus_ring);
    v.widgets.open.fg_stroke = Stroke::new(1.0, p.text_primary);
    v.widgets.open.corner_radius = SQUARE_RADIUS;

    // egui 中 selection.stroke.color 为选中文字前景色；采用浅色强调底 + 主文本色，
    // 确保深浅模式下均具备高对比度，并完全规避 egui 0.33.3 折行末字漏改色导致的视觉割裂
    v.selection.bg_fill = p.bg_selected;
    v.selection.stroke = Stroke::new(1.5, p.text_primary);

    style.visuals = v;
    ctx.set_style(style);
}
