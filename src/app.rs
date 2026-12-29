use crate::settings::{
    AccentPreset, AppSettings, DensityMode, FontChoice, SidebarMode, ThemeMode, load_settings,
    save_settings, settings_path,
};
use crate::charts::{ChartState, LineSeries, bar_chart_body, line_chart_body};
use crate::mcp::McpRuntime;
use crate::system::{
    TrayController, TrayEvent, apply_titlebar_theme, get_autostart_command, is_autostart_enabled,
    load_icon_rgba_for_texture, set_autostart_enabled,
};
use crate::theme::{DensityMetrics, Palette, apply_theme, hex_color, resolve_palette, setup_fonts};
use crate::widgets::{
    ButtonKind, StatusKind, centered_modal, equal_height_card_pair, nav_item, principle_card_row,
    segment_bar, shared_action_button_width, status_badge, status_banner, status_banner_grid,
    styled_button, styled_button_fixed, styled_dropdown, styled_slider, surface_card,
    toggle_switch, toggle_switch_bare, workbench_task_header, workbench_task_row,
};
use eframe::egui::{self, Color32, CornerRadius, RichText, Stroke, Vec2, ViewportCommand};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use serde_json::{Value, json};
use std::sync::mpsc;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Overview,
    Charts,
    Workbench,
    Controls,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveModal {
    None,
    Settings,
    About,
    ConfirmDelete,
}

impl Page {
    fn index(self) -> usize {
        match self {
            Page::Overview => 0,
            Page::Charts => 1,
            Page::Workbench => 2,
            Page::Controls => 3,
        }
    }
    fn title(self) -> &'static str {
        match self {
            Page::Overview => "总览与色板",
            Page::Charts => "统计图",
            Page::Workbench => "典型工具界面",
            Page::Controls => "控件与交互态",
        }
    }

    fn short_title(self) -> &'static str {
        match self {
            Page::Overview => "总览",
            Page::Charts => "图表",
            Page::Workbench => "工作台",
            Page::Controls => "控件",
        }
    }

    fn subtitle(self) -> &'static str {
        match self {
            Page::Overview => "展示「澄明原生工具风」0px 直角语义色板、排版层级与 OpenGL 原生渲染",
            Page::Charts => "演示折线图与条形图：固定六色系列色板、悬停提示、键盘遍历、空 / 错误状态与数据表回退",
            Page::Workbench => "模拟真实 Windows 桌面核查工具工作台：工具栏、列表、详情面板、任务进度与空状态",
            Page::Controls => "完整演示五态按钮、内联校验错误、开关、分段选择、下拉框、滑块及键盘焦点外描边",
        }
    }

    fn id(self) -> &'static str {
        match self {
            Page::Overview => "overview",
            Page::Charts => "charts",
            Page::Workbench => "workbench",
            Page::Controls => "controls",
        }
    }

    fn from_id(value: &str) -> Option<Self> {
        match value {
            "overview" => Some(Page::Overview),
            "charts" => Some(Page::Charts),
            "workbench" => Some(Page::Workbench),
            "controls" => Some(Page::Controls),
            _ => None,
        }
    }
}

fn theme_mode_id(mode: ThemeMode) -> &'static str {
    match mode {
        ThemeMode::System => "system",
        ThemeMode::Light => "light",
        ThemeMode::Dark => "dark",
    }
}

fn density_mode_id(mode: DensityMode) -> &'static str {
    match mode {
        DensityMode::Standard => "standard",
        DensityMode::Compact => "compact",
    }
}

fn accent_preset_id(preset: AccentPreset) -> &'static str {
    match preset {
        AccentPreset::Blue => "blue",
        AccentPreset::Teal => "teal",
        AccentPreset::Indigo => "indigo",
        AccentPreset::Amber => "amber",
    }
}

fn font_choice_id(font: FontChoice) -> &'static str {
    match font {
        FontChoice::FzGwKai => "kai",
        FontChoice::MicrosoftYaHei => "yahei",
    }
}

fn sidebar_mode_id(mode: SidebarMode) -> &'static str {
    match mode {
        SidebarMode::Full => "full",
        SidebarMode::Compact => "compact",
    }
}

fn modal_id(modal: ActiveModal) -> &'static str {
    match modal {
        ActiveModal::None => "none",
        ActiveModal::Settings => "settings",
        ActiveModal::About => "about",
        ActiveModal::ConfirmDelete => "confirm_delete",
    }
}

fn require_bool_arg(args: &Value, key: &str) -> Result<bool, (i64, String)> {
    args.get(key)
        .and_then(Value::as_bool)
        .ok_or_else(|| (-32602, format!("参数 {key} 必须是布尔值。")))
}

fn parse_index_arg(
    value: &Value,
    key: &str,
    max_value: usize,
) -> Result<Option<usize>, (i64, String)> {
    if value.is_null() {
        return Ok(None);
    }
    let number = value
        .as_u64()
        .ok_or_else(|| (-32602, format!("参数 {key} 必须是整数或 null。")))?;
    if number as usize > max_value {
        return Err((-32602, format!("参数 {key} 超出范围 0..={max_value}。")));
    }
    Ok(Some(number as usize))
}

#[derive(Debug, Clone)]
struct SampleTask {
    id: &'static str,
    file_name: &'static str,
    folder: &'static str,
    size: &'static str,
    modified: &'static str,
    status: &'static str,
    kind: StatusKind,
    sha: &'static str,
    note: &'static str,
}

fn initial_tasks() -> Vec<SampleTask> {
    vec![
        SampleTask {
            id: "DOC-001",
            file_name: "2026年度项目验收汇总表.xlsx",
            folder: r"D:\Codex\工作档案\验收材料",
            size: "  1.42 MB",
            modified: "2026-11-24 09:18",
            status: "已通过",
            kind: StatusKind::Success,
            sha: "A8F3-91C2",
            note: "结构与字段校验全部通过，可安全归档。",
        },
        SampleTask {
            id: "DOC-002",
            file_name: "无障碍测试记录_主流程.json",
            folder: r"D:\Codex\UiShowcase\Tests",
            size: " 48.60 KB",
            modified: "2026-11-24 11:04",
            status: "已通过",
            kind: StatusKind::Success,
            sha: "4C19-DE07",
            note: "AccessKit / UI Automation 节点名称、角色与键盘路径全部完整。",
        },
        SampleTask {
            id: "DOC-003",
            file_name: "桌面应用配置备份_旧版.ini",
            folder: r"D:\Codex\归档配置\2025",
            size: " 12.15 KB",
            modified: "2026-11-22 17:40",
            status: "需复核",
            kind: StatusKind::Warning,
            sha: "7B2E-04FA",
            note: "检测到 2 个旧版配置键，建议核对后再执行迁移。",
        },
        SampleTask {
            id: "DOC-004",
            file_name: "扫描件识别缓存_重复副本.pdf",
            folder: r"D:\Codex\临时导入\待清理",
            size: " 18.75 MB",
            modified: "2026-11-20 14:22",
            status: "存在异常",
            kind: StatusKind::Danger,
            sha: "F05D-88B1",
            note: "与归档目录中文件哈希完全一致，且缺少可提取文本层。",
        },
        SampleTask {
            id: "DOC-005",
            file_name: "系统托盘与启动项规范说明.md",
            folder: r"D:\Codex\_specs",
            size: "  8.94 KB",
            modified: "2026-11-25 12:20",
            status: "已通过",
            kind: StatusKind::Success,
            sha: "19EA-6B3C",
            note: "UTF-8 编码正常，标题层级与链接完整。",
        },
    ]
}

pub struct ShowcaseApp {
    settings: AppSettings,
    autostart_enabled: bool,
    autostart_command: String,
    settings_feedback: String,
    settings_has_error: bool,

    page: Page,
    page_switched_at: Option<Instant>,
    page_switch_dir: f32,
    nav_indicator_from_y: Option<f32>,
    nav_indicator_last_y: Option<f32>,
    sidebar_width_dirty: bool,
    modal: ActiveModal,
    modal_opened_at: Option<Instant>,
    last_window_w: f32,
    icon_texture: Option<egui::TextureHandle>,
    hwnd_raw: isize,
    last_dark_applied: Option<bool>,
    exit_requested: bool,

    tray: TrayController,
    tray_rx: mpsc::Receiver<TrayEvent>,
    mcp: McpRuntime,

    // 典型工具界面状态
    tasks: Vec<SampleTask>,
    selected_task_id: Option<String>,
    search_query: String,
    search_focus_requested: bool,
    status_filter: &'static str,
    simulate_empty: bool,
    scanning: bool,
    scan_progress: f32,
    scan_last_tick: Option<Instant>,
    scan_status_text: String,
    confirm_delete_id: Option<String>,

    // 控件演示状态
    demo_path: String,
    demo_toggle_a: bool,
    demo_toggle_b: bool,
    demo_segment: usize,
    demo_slider: f32,
    demo_combo: &'static str,
    demo_feedback: String,

    // 统计图演示状态
    chart_demo_state: usize,
    chart_line_hidden: [bool; 2],
    chart_line_selected: Option<usize>,
    chart_bar_selected: Option<usize>,
    chart_show_table: bool,
    last_window_outer_pos: Option<egui::Pos2>,
    last_window_inner_size: Option<egui::Vec2>,
    last_window_scale: f32,
}

impl ShowcaseApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        tray: TrayController,
        tray_rx: mpsc::Receiver<TrayEvent>,
    ) -> Self {
        let (settings, load_err) = load_settings();
        setup_fonts(&cc.egui_ctx, settings.font_choice);

        let palette = resolve_palette(settings.theme_mode, settings.accent_preset);
        let metrics = DensityMetrics::from_mode(settings.density_mode, settings.font_choice);
        apply_theme(&cc.egui_ctx, palette, metrics);

        tray.bind_context(cc.egui_ctx.clone());

        let hwnd_raw = cc
            .window_handle()
            .ok()
            .and_then(|h| match h.as_raw() {
                RawWindowHandle::Win32(w) => Some(w.hwnd.get()),
                _ => None,
            })
            .unwrap_or(0);
        apply_titlebar_theme(hwnd_raw, palette.dark);

        let icon_texture = load_icon_rgba_for_texture().map(|(w, h, rgba)| {
            let color_img = egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba);
            cc.egui_ctx
                .load_texture("app_icon", color_img, egui::TextureOptions::LINEAR)
        });

        let tasks = initial_tasks();
        let first_id = tasks.first().map(|t| t.id.to_owned());
        let autostart_enabled = is_autostart_enabled();
        let autostart_command = get_autostart_command();
        let mcp = McpRuntime::start(cc.egui_ctx.clone());

        let (settings_feedback, settings_has_error) = match load_err {
            Some(err) => (err, true),
            None => ("已从本地配置加载真实状态。".to_owned(), false),
        };

        Self {
            settings,
            autostart_enabled,
            autostart_command,
            settings_feedback,
            settings_has_error,
            page: Page::Overview,
            page_switched_at: None,
            page_switch_dir: 1.0,
            nav_indicator_from_y: None,
            nav_indicator_last_y: None,
            sidebar_width_dirty: false,
            modal: ActiveModal::None,
            modal_opened_at: None,
            last_window_w: 0.0,
            icon_texture,
            hwnd_raw,
            last_dark_applied: Some(palette.dark),
            exit_requested: false,
            tray,
            tray_rx,
            mcp,
            tasks,
            selected_task_id: first_id,
            search_query: String::new(),
            search_focus_requested: false,
            status_filter: "全部状态",
            simulate_empty: false,
            scanning: false,
            scan_progress: 0.0,
            scan_last_tick: None,
            scan_status_text: String::new(),
            confirm_delete_id: None,
            demo_path: r"D:\Codex\UiShowcase".to_owned(),
            demo_toggle_a: true,
            demo_toggle_b: false,
            demo_segment: 0,
            demo_slider: 65.0,
            demo_combo: "标准校验（推荐）",
            demo_feedback: "点击下方任意按钮，或按 Tab 键体验统一 2px 键盘焦点外描边。".to_owned(),
            chart_demo_state: 0,
            chart_line_hidden: [false, false],
            chart_line_selected: None,
            chart_bar_selected: None,
            chart_show_table: false,
            last_window_outer_pos: None,
            last_window_inner_size: None,
            last_window_scale: 1.0,
        }
    }

    fn apply_visuals_and_save(&mut self, ctx: &egui::Context, reason: &str, reload_font: bool) {
        if reload_font {
            setup_fonts(ctx, self.settings.font_choice);
        }
        let p = resolve_palette(self.settings.theme_mode, self.settings.accent_preset);
        let m = DensityMetrics::from_mode(self.settings.density_mode, self.settings.font_choice);
        apply_theme(ctx, p, m);
        if self.last_dark_applied != Some(p.dark) {
            apply_titlebar_theme(self.hwnd_raw, p.dark);
            self.last_dark_applied = Some(p.dark);
        }
        match save_settings(&self.settings) {
            Ok(()) => {
                self.settings_feedback = format!("{reason}（已持久化保存至本地配置）");
                self.settings_has_error = false;
            }
            Err(err) => {
                self.settings_feedback = err;
                self.settings_has_error = true;
            }
        }
    }

    fn request_exit(&mut self, ctx: &egui::Context) {
        self.exit_requested = true;
        // 不在 update() 中阻塞等待托盘线程退出；主事件循环关闭后由 on_exit()/Drop 清理托盘图标与线程
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }

    fn switch_page(&mut self, ctx: &egui::Context, next: Page) {
        if self.page == next {
            return;
        }
        self.page_switch_dir = if next.index() > self.page.index() {
            1.0
        } else {
            -1.0
        };
        self.nav_indicator_from_y = self.nav_indicator_last_y;
        self.page = next;
        self.page_switched_at = Some(Instant::now());
        ctx.request_repaint();
    }

    fn page_transition_state(&self, ctx: &egui::Context) -> (f32, egui::Vec2) {
        let duration_ms = crate::theme::motion_duration(150.0);
        if duration_ms <= 0.0 {
            return (1.0, egui::Vec2::ZERO);
        }
        let Some(t0) = self.page_switched_at else {
            return (1.0, egui::Vec2::ZERO);
        };
        // 规范切换式动画：方向性纵向微滑入（±14pt）+ 淡入（150ms ease-out cubic）
        let raw_t = (t0.elapsed().as_secs_f32() / (duration_ms / 1000.0)).clamp(0.0, 1.0);
        if raw_t < 1.0 {
            ctx.request_repaint();
        }
        let ease = 1.0 - (1.0 - raw_t).powi(3);
        let offset = egui::vec2(0.0, (1.0 - ease) * 14.0 * self.page_switch_dir);
        (ease, offset)
    }

    fn open_modal(&mut self, modal: ActiveModal) {
        self.modal = modal;
        self.modal_opened_at = Some(Instant::now());
    }

    fn close_modal(&mut self) {
        self.modal = ActiveModal::None;
        self.modal_opened_at = None;
        self.confirm_delete_id = None;
    }

    fn process_tray_events(&mut self, ctx: &egui::Context) {
        while let Ok(ev) = self.tray_rx.try_recv() {
            match ev {
                TrayEvent::OpenMain => {
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                }
                TrayEvent::OpenSettings => {
                    self.open_modal(ActiveModal::Settings);
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                }
                TrayEvent::ToggleTheme => {
                    let cur = resolve_palette(self.settings.theme_mode, self.settings.accent_preset);
                    self.settings.theme_mode = if cur.dark {
                        ThemeMode::Light
                    } else {
                        ThemeMode::Dark
                    };
                    self.apply_visuals_and_save(ctx, "主题模式已切换", false);
                }
                TrayEvent::Exit => {
                    self.request_exit(ctx);
                }
            }
        }
    }

    fn process_mcp_calls(&mut self, ctx: &egui::Context) {
        let mut quit_after = false;
        while let Ok(job) = self.mcp.rx.try_recv() {
            if job.name == "uishowcase_quit" {
                let payload = json!({ "ok": true, "message": "UiShowcase 正在安全退出。" });
                let _ = job.reply.send(Ok(payload));
                quit_after = true;
                break;
            }
            let result = self.handle_mcp_call(ctx, &job.name, &job.args);
            let _ = job.reply.send(result);
        }
        if quit_after {
            self.request_exit(ctx);
        }
    }

    fn settings_json(&self) -> Value {
        json!({
            "theme_mode": theme_mode_id(self.settings.theme_mode),
            "density_mode": density_mode_id(self.settings.density_mode),
            "accent_preset": accent_preset_id(self.settings.accent_preset),
            "font_choice": font_choice_id(self.settings.font_choice),
            "sidebar_mode": sidebar_mode_id(self.settings.sidebar_mode),
            "close_to_tray": self.settings.close_to_tray,
            "start_minimized_on_autostart": self.settings.start_minimized_on_autostart
        })
    }

    fn status_json(&self) -> Value {
        let palette =
            resolve_palette(self.settings.theme_mode, self.settings.accent_preset);
        json!({
            "app": "UiShowcase",
            "version": env!("CARGO_PKG_VERSION"),
            "page": self.page.id(),
            "page_title": self.page.title(),
            "page_subtitle": self.page.subtitle(),
            "settings": self.settings_json(),
            "effective_dark": palette.dark,
            "autostart_enabled": self.autostart_enabled,
            "autostart_command": self.autostart_command,
            "chart_demo_state": match self.chart_demo_state {
                1 => "empty",
                2 => "error",
                _ => "ready",
            },
            "chart_show_table": self.chart_show_table,
            "chart_line_hidden": self.chart_line_hidden,
            "chart_line_selected": self.chart_line_selected,
            "chart_bar_selected": self.chart_bar_selected,
            "modal": modal_id(self.modal),
            "tray_registered": self.tray.is_registered(),
            "mcp_port": self.mcp.port,
            "mcp_error": self.mcp.error
        })
    }

    fn handle_mcp_call(
        &mut self,
        ctx: &egui::Context,
        name: &str,
        args: &Value,
    ) -> Result<Value, (i64, String)> {
        match name {
            "uishowcase_get_status" => Ok(self.status_json()),
            "uishowcase_list_pages" => {
                let pages = [Page::Overview, Page::Charts, Page::Workbench, Page::Controls]
                    .iter()
                    .map(|page| {
                        json!({
                            "id": page.id(),
                            "title": page.title(),
                            "subtitle": page.subtitle()
                        })
                    })
                    .collect::<Vec<_>>();
                Ok(json!({ "pages": pages }))
            }
            "uishowcase_navigate" => {
                let page_id = args
                    .get("page")
                    .and_then(Value::as_str)
                    .ok_or_else(|| (-32602, "缺少字符串参数 page。".to_owned()))?;
                let Some(target) = Page::from_id(page_id) else {
                    return Err((-32602, format!("未知页面标识：{page_id}")));
                };
                self.switch_page(ctx, target);
                Ok(json!({
                    "ok": true,
                    "page": target.id(),
                    "page_title": target.title()
                }))
            }
            "uishowcase_get_settings" => Ok(self.settings_json()),
            "uishowcase_update_settings" => {
                let mut changed = false;
                let mut reload_font = false;
                let mut sidebar_changed = false;
                if let Some(value) = args.get("theme_mode") {
                    let text = value
                        .as_str()
                        .ok_or_else(|| (-32602, "theme_mode 必须是字符串。".to_owned()))?
                        .to_ascii_lowercase();
                    self.settings.theme_mode = match text.as_str() {
                        "system" => ThemeMode::System,
                        "light" => ThemeMode::Light,
                        "dark" => ThemeMode::Dark,
                        _ => {
                            return Err((-32602, format!("未知主题模式：{text}")));
                        }
                    };
                    changed = true;
                }
                if let Some(value) = args.get("density_mode") {
                    let text = value
                        .as_str()
                        .ok_or_else(|| (-32602, "density_mode 必须是字符串。".to_owned()))?
                        .to_ascii_lowercase();
                    self.settings.density_mode = match text.as_str() {
                        "standard" => DensityMode::Standard,
                        "compact" => DensityMode::Compact,
                        _ => {
                            return Err((-32602, format!("未知界面密度：{text}")));
                        }
                    };
                    changed = true;
                }
                if let Some(value) = args.get("accent_preset") {
                    let text = value
                        .as_str()
                        .ok_or_else(|| (-32602, "accent_preset 必须是字符串。".to_owned()))?
                        .to_ascii_lowercase();
                    self.settings.accent_preset = match text.as_str() {
                        "blue" => AccentPreset::Blue,
                        "teal" => AccentPreset::Teal,
                        "indigo" => AccentPreset::Indigo,
                        "amber" => AccentPreset::Amber,
                        _ => {
                            return Err((-32602, format!("未知强调色预设：{text}")));
                        }
                    };
                    changed = true;
                }
                if let Some(value) = args.get("font_choice") {
                    let text = value
                        .as_str()
                        .ok_or_else(|| (-32602, "font_choice 必须是字符串。".to_owned()))?
                        .to_ascii_lowercase();
                    self.settings.font_choice = match text.as_str() {
                        "kai" | "fz_gw_kai" => FontChoice::FzGwKai,
                        "yahei" | "microsoft_yahei" => FontChoice::MicrosoftYaHei,
                        _ => {
                            return Err((-32602, format!("未知字体选项：{text}")));
                        }
                    };
                    reload_font = true;
                    changed = true;
                }
                if let Some(value) = args.get("sidebar_mode") {
                    let text = value
                        .as_str()
                        .ok_or_else(|| (-32602, "sidebar_mode 必须是字符串。".to_owned()))?
                        .to_ascii_lowercase();
                    self.settings.sidebar_mode = match text.as_str() {
                        "full" => SidebarMode::Full,
                        "compact" => SidebarMode::Compact,
                        _ => {
                            return Err((-32602, format!("未知侧栏模式：{text}")));
                        }
                    };
                    sidebar_changed = true;
                    changed = true;
                }
                if args.get("close_to_tray").is_some() {
                    self.settings.close_to_tray = require_bool_arg(args, "close_to_tray")?;
                    changed = true;
                }
                if args.get("start_minimized_on_autostart").is_some() {
                    self.settings.start_minimized_on_autostart =
                        require_bool_arg(args, "start_minimized_on_autostart")?;
                    changed = true;
                }
                if !changed {
                    return Err((-32602, "未提供任何可更新设置字段。".to_owned()));
                }
                if sidebar_changed {
                    self.sidebar_width_dirty = true;
                }
                self.apply_visuals_and_save(ctx, "MCP 已更新界面设置", reload_font);
                Ok(json!({ "ok": true, "settings": self.settings_json() }))
            }
            "uishowcase_set_autostart" => {
                let enabled = require_bool_arg(args, "enabled")?;
                set_autostart_enabled(
                    enabled,
                    self.settings.start_minimized_on_autostart,
                )
                .map_err(|error| (-32000, error))?;
                self.autostart_enabled = is_autostart_enabled();
                self.autostart_command = get_autostart_command();
                Ok(json!({
                    "ok": true,
                    "autostart_enabled": self.autostart_enabled,
                    "autostart_command": self.autostart_command
                }))
            }
            "uishowcase_set_chart_demo" => {
                let mut changed = false;
                if let Some(value) = args.get("state") {
                    let text = value
                        .as_str()
                        .ok_or_else(|| (-32602, "state 必须是字符串。".to_owned()))?
                        .to_ascii_lowercase();
                    self.chart_demo_state = match text.as_str() {
                        "ready" => 0,
                        "empty" => 1,
                        "error" => 2,
                        _ => {
                            return Err((-32602, format!("未知图表状态：{text}")));
                        }
                    };
                    changed = true;
                }
                if args.get("show_table").is_some() {
                    self.chart_show_table = require_bool_arg(args, "show_table")?;
                    changed = true;
                }
                if let Some(value) = args.get("line_hidden") {
                    let array = value
                        .as_array()
                        .ok_or_else(|| (-32602, "line_hidden 必须是两个布尔值。".to_owned()))?;
                    if array.len() != 2 || !array.iter().all(Value::is_boolean) {
                        return Err((-32602, "line_hidden 必须是两个布尔值。".to_owned()));
                    }
                    self.chart_line_hidden = [
                        array[0].as_bool().unwrap_or(false),
                        array[1].as_bool().unwrap_or(false),
                    ];
                    changed = true;
                }
                if let Some(value) = args.get("line_selected") {
                    self.chart_line_selected = parse_index_arg(value, "line_selected", 11)?;
                    changed = true;
                }
                if let Some(value) = args.get("bar_selected") {
                    self.chart_bar_selected = parse_index_arg(value, "bar_selected", 5)?;
                    changed = true;
                }
                if !changed {
                    return Err((-32602, "未提供任何图表演示字段。".to_owned()));
                }
                Ok(json!({
                    "ok": true,
                    "chart_demo_state": match self.chart_demo_state {
                        1 => "empty",
                        2 => "error",
                        _ => "ready",
                    },
                    "chart_show_table": self.chart_show_table,
                    "chart_line_hidden": self.chart_line_hidden,
                    "chart_line_selected": self.chart_line_selected,
                    "chart_bar_selected": self.chart_bar_selected
                }))
            }
            "uishowcase_open_panel" => {
                let panel = args
                    .get("panel")
                    .and_then(Value::as_str)
                    .ok_or_else(|| (-32602, "缺少字符串参数 panel。".to_owned()))?
                    .to_ascii_lowercase();
                match panel.as_str() {
                    "none" => self.close_modal(),
                    "settings" => self.open_modal(ActiveModal::Settings),
                    "about" => self.open_modal(ActiveModal::About),
                    "confirm_delete" => {
                        let target = self
                            .confirm_delete_id
                            .clone()
                            .or_else(|| self.selected_task_id.clone())
                            .or_else(|| self.tasks.first().map(|task| task.id.to_owned()));
                        self.confirm_delete_id = target;
                        self.open_modal(ActiveModal::ConfirmDelete);
                    }
                    _ => return Err((-32602, format!("未知面板：{panel}"))),
                }
                Ok(json!({ "ok": true, "modal": modal_id(self.modal) }))
            }
            "uishowcase_set_window_visible" => {
                let visible = require_bool_arg(args, "visible")?;
                if visible {
                    ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                } else {
                    ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                }
                Ok(json!({ "ok": true, "visible": visible }))
            }
            other => Err((-32601, format!("未知工具：{other}"))),
        }
    }

    fn tick_scan_if_running(&mut self, ctx: &egui::Context) {
        if !self.scanning {
            return;
        }
        let now = Instant::now();
        let should_step = self
            .scan_last_tick
            .is_none_or(|t| now.duration_since(t) >= Duration::from_millis(160));
        if should_step {
            self.scan_last_tick = Some(now);
            self.scan_progress = (self.scan_progress + 0.1).min(1.0);
            let pct = (self.scan_progress * 100.0).round() as i32;
            if pct >= 100 {
                self.scanning = false;
                self.scan_status_text = format!("已完成核查 · 共 {} 项", self.tasks.len());
            } else {
                self.scan_status_text = format!("正在核查文件哈希（{pct}%）…");
                ctx.request_repaint_after(Duration::from_millis(160));
            }
        } else {
            ctx.request_repaint_after(Duration::from_millis(80));
        }
    }

    fn demo_path_error(&self) -> Option<&'static str> {
        let trimmed = self.demo_path.trim();
        if trimmed.is_empty() {
            return Some("工作目录不能为空，请输入有效的本地文件夹路径。");
        }
        if trimmed
            .chars()
            .any(|c| matches!(c, '<' | '>' | '"' | '|' | '?' | '*'))
        {
            return Some("路径包含非法字符（< > \" | ? *），请修正后再继续。");
        }
        if !trimmed.contains(':') && !trimmed.starts_with(r"\\") {
            return Some(r"请填写完整绝对路径，例如 D:\Codex\UiShowcase。");
        }
        None
    }

    fn render_sidebar(&mut self, ctx: &egui::Context, p: Palette, m: DensityMetrics) {
        let win_w = ctx.viewport_rect().width().max(320.0);
        let auto_compact = win_w < 980.0;
        let prefer_compact = self.settings.sidebar_mode == SidebarMode::Compact;
        let target_w = if prefer_compact || auto_compact {
            84.0
        } else {
            192.0
        };
        let window_resized = (win_w - self.last_window_w).abs() > 1.5;

        let panel = egui::SidePanel::left("main_nav").frame(
            egui::Frame::new()
                .fill(p.bg_canvas)
                .stroke(Stroke::NONE)
                .inner_margin(egui::Margin::symmetric(8, 16)),
        );
        // 窗口尺寸变化时按完整 192pt / 缩略 84pt 对齐，其余帧保持可自由拖动（76..=280pt）
        let panel = if window_resized || self.sidebar_width_dirty {
            self.last_window_w = win_w;
            self.sidebar_width_dirty = false;
            ctx.request_repaint();
            panel.exact_width(target_w).resizable(false)
        } else {
            panel
                .resizable(true)
                .default_width(target_w)
                .width_range(76.0..=280.0)
        };

        panel.show(ctx, |ui| {
            // 右侧 1px 细分隔线
            let panel_rect = ui.max_rect().expand2(egui::vec2(8.0, 16.0));
            ui.painter().line_segment(
                [panel_rect.right_top(), panel_rect.right_bottom()],
                Stroke::new(1.0, p.border_subtle),
            );

            let panel_w = panel_rect.width();
            let full_title_w = [
                Page::Overview,
                Page::Charts,
                Page::Workbench,
                Page::Controls,
            ]
            .iter()
            .map(|pg| {
                ui.painter()
                    .layout_no_wrap(
                        pg.title().to_owned(),
                        egui::FontId::proportional(m.body_size),
                        Color32::WHITE,
                    )
                    .size()
                    .x
            })
            .fold(0.0_f32, f32::max);
            let required_full_w = full_title_w + 18.0 + 8.0 + 16.0;
            let compact = prefer_compact || auto_compact || panel_w < required_full_w;

            // 品牌区（窄栏自动居中紧凑排版，宽栏展示完整标题）
            if compact {
                ui.vertical_centered(|ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    if let Some(tex) = &self.icon_texture {
                        ui.add(egui::Image::new((tex.id(), egui::vec2(26.0, 26.0))));
                    }
                    ui.label(
                        RichText::new("澄明")
                            .size(m.body_size)
                            .color(p.text_primary),
                    );
                });
            } else {
                ui.horizontal(|ui| {
                    if let Some(tex) = &self.icon_texture {
                        ui.add(egui::Image::new((tex.id(), egui::vec2(28.0, 28.0))));
                    }
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(
                            RichText::new("澄明界面展示")
                                .size(m.h3_size + 1.0)
                                .color(p.text_primary),
                        );
                        ui.label(
                            RichText::new("原生工具风")
                                .size(m.caption_size)
                                .color(p.text_muted),
                        );
                    });
                });
            }

            ui.add_space(16.0);

            let mut active_rect: Option<egui::Rect> = None;
            let mut next_page: Option<Page> = None;
            for pg in [Page::Overview, Page::Charts, Page::Workbench, Page::Controls] {
                let display_label = if compact {
                    pg.short_title()
                } else {
                    pg.title()
                };
                let resp = nav_item(
                    ui,
                    p,
                    m,
                    display_label,
                    pg.title(),
                    self.page == pg,
                    compact,
                    false,
                );
                if self.page == pg {
                    active_rect = Some(resp.rect);
                }
                if resp.clicked() {
                    next_page = Some(pg);
                }
                ui.add_space(4.0);
            }

            // 左侧 3px 品牌强调色指示条沿导航项平滑跟滑（140ms ease-out cubic，减少动画时 0ms）
            if let Some(rect) = active_rect {
                let target_y = rect.center().y;
                let duration_ms = crate::theme::motion_duration(140.0);
                let cur_y = if duration_ms <= 0.0 {
                    target_y
                } else if let (Some(from_y), Some(t0)) =
                    (self.nav_indicator_from_y, self.page_switched_at)
                {
                    let raw_t =
                        (t0.elapsed().as_secs_f32() / (duration_ms / 1000.0)).clamp(0.0, 1.0);
                    if raw_t < 1.0 {
                        ctx.request_repaint();
                    }
                    let ease = 1.0 - (1.0 - raw_t).powi(3);
                    egui::lerp(from_y..=target_y, ease)
                } else {
                    target_y
                };
                self.nav_indicator_last_y = Some(cur_y);

                let ind_h = 18.0;
                let ind_rect = egui::Rect::from_min_size(
                    egui::pos2(rect.left() + 4.0, cur_y - ind_h / 2.0),
                    egui::vec2(3.0, ind_h),
                );
                ui.painter()
                    .rect_filled(ind_rect, CornerRadius::ZERO, p.accent_primary);
            }

            if let Some(pg) = next_page {
                self.switch_page(ctx, pg);
            }
        });
    }

    fn render_header(
        &mut self,
        ctx: &egui::Context,
        p: Palette,
        m: DensityMetrics,
        title_opacity: f32,
    ) {
        egui::TopBottomPanel::top("page_header")
            .frame(
                egui::Frame::new()
                    .fill(p.bg_surface)
                    .inner_margin(egui::Margin::symmetric(m.header_pad_x, m.header_pad_y)),
            )
            .show(ctx, |ui| {
                let rect = ui.max_rect().expand2(egui::vec2(
                    f32::from(m.header_pad_x),
                    f32::from(m.header_pad_y),
                ));
                ui.painter().line_segment(
                    [rect.left_bottom(), rect.right_bottom()],
                    Stroke::new(1.0, p.border_subtle),
                );

                let avail_w = ui.available_width();
                let left_max_w = (avail_w - 172.0).max(200.0);
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(left_max_w, 0.0),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            ui.multiply_opacity(title_opacity);
                            ui.set_width(left_max_w);
                            ui.set_max_width(left_max_w);
                            ui.spacing_mut().item_spacing.y = 4.0;
                            ui.label(
                                RichText::new(self.page.title())
                                    .size(m.h1_size)
                                    .color(p.text_primary),
                            );
                            ui.label(
                                RichText::new(self.page.subtitle())
                                    .size(m.secondary_size)
                                    .color(p.text_secondary),
                            );
                        },
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let about_kind = if self.modal == ActiveModal::About {
                            ButtonKind::Primary
                        } else {
                            ButtonKind::Secondary
                        };
                        let settings_kind = if self.modal == ActiveModal::Settings {
                            ButtonKind::Primary
                        } else {
                            ButtonKind::Secondary
                        };
                        let shared_w = shared_action_button_width(
                            ui,
                            m,
                            &[("关于", about_kind), ("设置", settings_kind)],
                        );
                        if styled_button_fixed(ui, p, m, "关于", about_kind, true, shared_w)
                            .clicked()
                        {
                            self.open_modal(ActiveModal::About);
                        }

                        ui.add_space(8.0);

                        if styled_button_fixed(ui, p, m, "设置", settings_kind, true, shared_w)
                            .clicked()
                        {
                            self.open_modal(ActiveModal::Settings);
                        }
                    });
                });
            });
    }

    fn render_overview(&self, ui: &mut egui::Ui, p: Palette, m: DensityMetrics) {
        // 4 个核心原则卡片（统一测高锁定精确等宽等高 + 内容视觉水平与垂直双居中）
        principle_card_row(
            ui,
            p,
            m,
            &[
                (
                    "01 · Win10 纯直角方块",
                    "全局锁定 0px 圆角，控件、卡片与弹窗均以利落直角和 1px 细线分层。",
                ),
                (
                    "02 · 澄明升级色板",
                    "冷瓷灰画布搭配澄明蓝强调色，深浅双主题与 4 组强调色实时联动。",
                ),
                (
                    "03 · 语义双主题",
                    "全界面由语义色板驱动，支持一键切换浅色、深色、强调色与双密度。",
                ),
                (
                    "04 · 居中与无障碍",
                    "全部控件内置精确几何居中与 2px 焦点环，经 AccessKit 暴露无障碍树。",
                ),
            ],
        );

        ui.add_space(m.section_gap);

        // 语义色板卡片
        surface_card(ui, p, m, |ui| {
            let panel_inner_w = ui.available_width();
            ui.set_width(panel_inner_w);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("语义色板（随浅色 / 深色与强调色实时刷新）")
                        .size(m.h2_size)
                        .color(p.text_primary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!(
                            "当前生效：{}",
                            if p.dark { "深色模式" } else { "浅色模式" }
                        ))
                        .size(m.caption_size)
                        .color(p.text_muted),
                    );
                });
            });
            ui.add_space(12.0);

            let tokens: [(&str, &str, Color32, &str); 11] = [
                ("画布底色", "bg_canvas", p.bg_canvas, "窗口外层背景与侧边导航栏"),
                ("表面面板", "bg_surface", p.bg_surface, "主内容卡片、顶栏与列表容器"),
                ("控件底色", "bg_control", p.bg_control, "输入框、下拉框与次按钮默认底色"),
                ("选中底色", "bg_selected", p.bg_selected, "导航选中项与列表高亮行"),
                ("主文本", "text_primary", p.text_primary, "标题、正文与关键数据"),
                ("次要文本", "text_secondary", p.text_secondary, "描述文字、副标题与辅助说明"),
                ("细分隔线", "border_subtle", p.border_subtle, "1px 区域边界与内容分割线"),
                ("主强调色", "accent_primary", p.accent_primary, "主按钮、选中指示条与焦点环"),
                ("成功语义", "status_success", p.status_success, "校验通过、保存成功正向反馈"),
                ("警告语义", "status_warning", p.status_warning, "需人工复核、兼容提示状态"),
                ("错误与危险", "status_danger", p.status_danger, "内联报错、删除等不可逆警示"),
            ];

            let sw_gap = 12.0;
            let cols = ((panel_inner_w + sw_gap) / 260.0).floor().clamp(2.0, 4.0) as usize;
            let sw_w = ((panel_inner_w - sw_gap * (cols as f32 - 1.0)) / cols as f32).floor();
            let sw_inner_w = (sw_w - 24.0).max(160.0);
            let sw_text_w = (sw_inner_w - 38.0).max(110.0);

            for row in tokens.chunks(cols) {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = sw_gap;
                    for &(name, token, color, usage) in row {
                        ui.allocate_ui_with_layout(
                            egui::vec2(sw_w, 0.0),
                            egui::Layout::top_down(egui::Align::LEFT),
                            |ui| {
                                ui.set_width(sw_w);
                                ui.set_max_width(sw_w);
                                egui::Frame::new()
                                    .fill(p.bg_canvas)
                                    .stroke(Stroke::new(1.0, p.border_subtle))
                                    .corner_radius(CornerRadius::ZERO)
                                    .inner_margin(egui::Margin::same(12))
                                    .show(ui, |ui| {
                                        ui.set_width(sw_inner_w);
                                        ui.set_max_width(sw_inner_w);
                                        ui.set_min_height(66.0);
                                        ui.horizontal_top(|ui| {
                                            ui.spacing_mut().item_spacing.x = 10.0;
                                            let (box_rect, _) = ui.allocate_exact_size(
                                                egui::vec2(28.0, 28.0),
                                                egui::Sense::hover(),
                                            );
                                            ui.painter().rect(
                                                box_rect,
                                                CornerRadius::ZERO,
                                                color,
                                                Stroke::new(1.0, p.border_control),
                                                egui::StrokeKind::Inside,
                                            );
                                            ui.allocate_ui_with_layout(
                                                egui::vec2(sw_text_w, 0.0),
                                                egui::Layout::top_down(egui::Align::LEFT),
                                                |ui| {
                                                    ui.set_width(sw_text_w);
                                                    ui.set_max_width(sw_text_w);
                                                    ui.spacing_mut().item_spacing.y = 3.0;
                                                    ui.horizontal(|ui| {
                                                        ui.set_width(sw_text_w);
                                                        ui.label(
                                                            RichText::new(name)
                                                                .size(m.body_size)
                                                                .color(p.text_primary),
                                                        );
                                                        ui.with_layout(
                                                            egui::Layout::right_to_left(
                                                                egui::Align::Center,
                                                            ),
                                                            |ui| {
                                                                ui.label(
                                                                    RichText::new(hex_color(color))
                                                                        .monospace()
                                                                        .size(m.caption_size)
                                                                        .color(p.text_secondary),
                                                                );
                                                            },
                                                        );
                                                    });
                                                    ui.label(
                                                        RichText::new(token)
                                                            .monospace()
                                                            .size(m.caption_size)
                                                            .color(p.accent_primary),
                                                    );
                                                    ui.label(
                                                        RichText::new(usage)
                                                            .size(m.caption_size)
                                                            .color(p.text_muted),
                                                    );
                                                },
                                            );
                                        });
                                    });
                            },
                        );
                    }
                });
                ui.add_space(10.0);
            }
        });

        ui.add_space(m.section_gap);

        // 排版层级 + 数据对齐对照（严格双列等高齐平；窄窗自动堆叠防溢出）
        let pair_gap = 14.0;
        let half_w = ((ui.available_width() - pair_gap) / 2.0).floor().max(290.0);
        let font_choice = self.settings.font_choice;
        equal_height_card_pair(
            ui,
            p,
            m,
            "overview_type_and_data",
            half_w,
            half_w,
            pair_gap,
            |ui| {
                let font_name = match font_choice {
                    FontChoice::FzGwKai => "方正公文楷体（内嵌 TTF · GPU 图集）",
                    FontChoice::MicrosoftYaHei => "微软雅黑 UI（系统字体 · GPU 图集）",
                };
                ui.label(
                    RichText::new(format!("字体层级 · {font_name}"))
                        .size(m.h2_size)
                        .color(p.text_primary),
                );
                ui.add_space(10.0);
                ui.label(
                    RichText::new(format!("H1 页面主标题 · {:.0}pt", m.h1_size))
                        .size(m.h1_size)
                        .color(p.text_primary),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!("H2 分区标题 · {:.0}pt", m.h2_size))
                        .size(m.h2_size)
                        .color(p.text_primary),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new(format!("H3 卡片标题 · {:.0}pt", m.h3_size))
                        .size(m.h3_size)
                        .color(p.text_primary),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new("Body 正文文字：由 egui 按当前屏幕缩放倍率直接生成高分字形图集，点击右上角「设置」可随时切换「楷体 / 雅黑」实时对比。")
                        .size(m.body_size)
                        .color(p.text_primary),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new("Caption 辅助注释与状态栏文字")
                        .size(m.caption_size)
                        .color(p.text_muted),
                );
            },
            |ui| {
                ui.label(
                    RichText::new("数据与路径排版展示")
                        .size(m.h2_size)
                        .color(p.text_primary),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new("数值、哈希、路径与时间戳在列表与日志面板中保持清晰对齐：")
                        .size(m.secondary_size)
                        .color(p.text_secondary),
                );
                ui.add_space(10.0);
                egui::Frame::new()
                    .fill(p.bg_canvas)
                    .stroke(Stroke::new(1.0, p.border_subtle))
                    .corner_radius(CornerRadius::ZERO)
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        egui::ScrollArea::horizontal()
                            .id_salt("overview_mono_scroll")
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        RichText::new("编号       大小        校验摘要    更新时间")
                                            .monospace()
                                            .size(m.secondary_size)
                                            .color(p.text_secondary),
                                    );
                                    ui.separator();
                                    for line in [
                                        "DOC-001      1.42 MB   A8F3-91C2   2026-11-24 09:18",
                                        "DOC-002     48.60 KB   4C19-DE07   2026-11-24 11:04",
                                        "DOC-003     12.15 KB   7B2E-04FA   2026-11-22 17:40",
                                        "DOC-004     18.75 MB   F05D-88B1   2026-11-20 14:22",
                                    ] {
                                        ui.label(
                                            RichText::new(line)
                                                .monospace()
                                                .size(m.secondary_size)
                                                .color(p.text_primary),
                                        );
                                    }
                                });
                            });
                    });
            },
            None::<fn(&mut egui::Ui)>,
        );
    }

    fn render_charts(&mut self, ui: &mut egui::Ui, p: Palette, m: DensityMetrics) {
        const MONTHS: [&str; 12] = [
            "1月", "2月", "3月", "4月", "5月", "6月", "7月", "8月", "9月", "10月", "11月",
            "12月",
        ];
        const LINE_INDEXED: [f64; 12] = [
            94200.0, 98600.0, 101400.0, 105800.0, 108300.0, 111000.0, 112600.0, 116200.0,
            118900.0, 121400.0, 124800.0, 128400.0,
        ];
        const LINE_BUILT: [f64; 12] = [
            92800.0, 97100.0, 100000.0, 104200.0, 106900.0, 109400.0, 111000.0, 114800.0,
            117200.0, 119900.0, 123100.0, 126700.0,
        ];
        const BAR_LABELS: [&str; 6] = ["文档", "图片", "压缩包", "程序", "视频", "其他"];
        const BAR_VALUES: [f64; 6] = [426000.0, 284000.0, 128000.0, 96000.0, 82000.0, 34000.0];
        const PALETTE_NAMES: [&str; 6] = ["澄明蓝", "青瓷绿", "暮山紫", "琥珀金", "玫红", "石墨"];
        const PALETTE_LIGHT: [&str; 6] = [
            "#1F6FEB", "#0E7A6D", "#4F46E5", "#B45309", "#BE3E52", "#5B6B80",
        ];
        const PALETTE_DARK: [&str; 6] = [
            "#5EA6F8", "#46C2B2", "#818CF8", "#F5B041", "#F07A8A", "#98A6B8",
        ];

        surface_card(ui, p, m, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new("统计图状态演示")
                        .size(m.body_size)
                        .color(p.text_primary),
                );
                ui.add_space(8.0);
                let chart_state_options = ["正常", "空状态", "错误"];
                let mut chart_state_label = match self.chart_demo_state {
                    1 => "空状态",
                    2 => "错误",
                    _ => "正常",
                };
                if styled_dropdown(
                    ui,
                    p,
                    m,
                    "chart_demo_state",
                    "统计图状态",
                    &mut chart_state_label,
                    &chart_state_options,
                    124.0,
                ) {
                    self.chart_demo_state = match chart_state_label {
                        "空状态" => 1,
                        "错误" => 2,
                        _ => 0,
                    };
                }
                ui.add_space(8.0);
                let toggle_label = if self.chart_show_table {
                    "返回图表"
                } else {
                    "查看数据表"
                };
                if styled_button(
                    ui,
                    p,
                    m,
                    toggle_label,
                    ButtonKind::Secondary,
                    true,
                    false,
                )
                .clicked()
                {
                    self.chart_show_table = !self.chart_show_table;
                }
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "固定六色 chart_series 色板；0px 直角、水平网格 1px、无阴影。悬停查看数值，Tab 聚焦图表后可用 ←/→/Home/End/Esc 遍历。",
                )
                .size(m.caption_size)
                .color(p.text_secondary),
            );
        });

        ui.add_space(m.section_gap);

        if self.chart_show_table {
            surface_card(ui, p, m, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("数据表回退（可选中复制）")
                        .size(m.h2_size)
                        .color(p.text_primary),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new("折线图与条形图的原始数据表，供核对与复制。")
                        .size(m.secondary_size)
                        .color(p.text_secondary),
                );
                ui.add_space(12.0);
                ui.label(
                    RichText::new("月度索引文件数")
                        .size(m.body_size)
                        .color(p.text_primary),
                );
                ui.add_space(4.0);
                egui::Grid::new("chart_line_data_table")
                    .spacing(Vec2::new(24.0, 6.0))
                    .show(ui, |ui| {
                        for head in ["月份", "索引文件数（份）", "已建立索引（份）"] {
                            ui.label(
                                RichText::new(head)
                                    .size(m.caption_size)
                                    .strong()
                                    .color(p.text_secondary),
                            );
                        }
                        ui.end_row();
                        for i in 0..MONTHS.len() {
                            ui.label(RichText::new(MONTHS[i]).size(m.secondary_size).color(p.text_primary));
                            ui.label(
                                RichText::new(format!("{:.0}", LINE_INDEXED[i]))
                                    .monospace()
                                    .size(m.secondary_size)
                                    .color(p.text_primary),
                            );
                            ui.label(
                                RichText::new(format!("{:.0}", LINE_BUILT[i]))
                                    .monospace()
                                    .size(m.secondary_size)
                                    .color(p.text_primary),
                            );
                            ui.end_row();
                        }
                    });
                ui.add_space(14.0);
                ui.label(
                    RichText::new("分类文件数量")
                        .size(m.body_size)
                        .color(p.text_primary),
                );
                ui.add_space(4.0);
                egui::Grid::new("chart_bar_data_table")
                    .spacing(Vec2::new(24.0, 6.0))
                    .show(ui, |ui| {
                        for head in ["类型", "文件数量（份）"] {
                            ui.label(
                                RichText::new(head)
                                    .size(m.caption_size)
                                    .strong()
                                    .color(p.text_secondary),
                            );
                        }
                        ui.end_row();
                        for i in 0..BAR_LABELS.len() {
                            ui.label(RichText::new(BAR_LABELS[i]).size(m.secondary_size).color(p.text_primary));
                            ui.label(
                                RichText::new(format!("{:.0}", BAR_VALUES[i]))
                                    .monospace()
                                    .size(m.secondary_size)
                                    .color(p.text_primary),
                            );
                            ui.end_row();
                        }
                    });
            });
            return;
        }

        let state = match self.chart_demo_state {
            1 => ChartState::Empty("当前时间范围内没有统计数据，调整筛选范围后重试。"),
            2 => ChartState::Error("数据源读取失败，请检查数据文件后重试。"),
            _ => ChartState::Ready,
        };
        let mut hidden = self.chart_line_hidden;
        let mut line_selected = self.chart_line_selected;
        let mut bar_selected = self.chart_bar_selected;
        let mut line_retry = false;
        let mut bar_retry = false;
        let series = [
            LineSeries {
                name: "索引文件数",
                values: &LINE_INDEXED,
                color: p.chart_series[0],
            },
            LineSeries {
                name: "已建立索引",
                values: &LINE_BUILT,
                color: p.chart_series[1],
            },
        ];
        let pair_gap = 14.0;
        let avail_w = ui.available_width();
        let half_w = ((avail_w - pair_gap) / 2.0).floor().max(300.0);
        equal_height_card_pair(
            ui,
            p,
            m,
            "charts_pair",
            half_w,
            half_w,
            pair_gap,
            |ui| {
                line_retry = line_chart_body(
                    ui,
                    p,
                    m,
                    "月度索引文件数",
                    "近 12 个月 · 全卷统计（Y 轴未从 0 开始）",
                    "统计口径：全部固定卷 · UTC · 截至 2026-12-29",
                    "份",
                    &MONTHS,
                    &series,
                    &mut hidden,
                    &mut line_selected,
                    state,
                );
            },
            |ui| {
                bar_retry = bar_chart_body(
                    ui,
                    p,
                    m,
                    "分类文件数量",
                    "按类型统计 · 按数量降序",
                    "统计口径：当前索引 · 示例数据",
                    "份",
                    "文件数",
                    &BAR_LABELS,
                    &BAR_VALUES,
                    p.chart_series[0],
                    &mut bar_selected,
                    state,
                );
            },
            None::<fn(&mut egui::Ui)>,
        );
        self.chart_line_hidden = hidden;
        self.chart_line_selected = line_selected;
        self.chart_bar_selected = bar_selected;
        if line_retry || bar_retry {
            self.chart_demo_state = 0;
        }

        ui.add_space(m.section_gap);
        surface_card(ui, p, m, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new("图表系列色板（固定令牌，不随品牌强调色切换）")
                    .size(m.body_size)
                    .color(p.text_primary),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(18.0, 8.0);
                let hexes = if p.dark { &PALETTE_DARK } else { &PALETTE_LIGHT };
                for i in 0..p.chart_series.len() {
                    let (rect, _) =
                        ui.allocate_exact_size(Vec2::new(12.0, 12.0), egui::Sense::hover());
                    ui.painter()
                        .rect_filled(rect, CornerRadius::ZERO, p.chart_series[i]);
                    ui.label(
                        RichText::new(format!("{}  {}", PALETTE_NAMES[i], hexes[i]))
                            .size(m.caption_size)
                            .color(p.text_secondary),
                    );
                }
            });
        });
    }

    fn render_workbench(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, p: Palette, m: DensityMetrics) {
        // 顶部工具栏（同一操作区最多 1 个主按钮；窄窗自动拆分为操作行 + 筛选搜索行，杜绝 820px 溢出）
        surface_card(ui, p, m, |ui| {
            let bar_w = ui.available_width();
            ui.set_width(bar_w);
            let mut do_reset = false;
            let mut do_start_scan = false;
            let mut do_cancel_scan = false;
            let mut do_toggle_empty = false;

            let is_scanning = self.scanning;
            let is_empty = self.simulate_empty;
            let mut render_actions = |ui: &mut egui::Ui| {
                let action_w = shared_action_button_width(
                    ui,
                    m,
                    &[
                        ("开始模拟核查", ButtonKind::Primary),
                        ("取消任务", ButtonKind::Secondary),
                        ("恢复示例列表", ButtonKind::Secondary),
                        ("预览空状态", ButtonKind::Secondary),
                        ("重置数据", ButtonKind::Secondary),
                    ],
                );
                if styled_button_fixed(
                    ui,
                    p,
                    m,
                    "开始模拟核查",
                    ButtonKind::Primary,
                    !is_scanning,
                    action_w,
                )
                .clicked()
                {
                    do_start_scan = true;
                }

                if styled_button_fixed(
                    ui,
                    p,
                    m,
                    "取消任务",
                    ButtonKind::Secondary,
                    is_scanning,
                    action_w,
                )
                .clicked()
                {
                    do_cancel_scan = true;
                }

                let empty_btn_label = if is_empty {
                    "恢复示例列表"
                } else {
                    "预览空状态"
                };
                if styled_button_fixed(
                    ui,
                    p,
                    m,
                    empty_btn_label,
                    ButtonKind::Secondary,
                    true,
                    action_w,
                )
                .clicked()
                {
                    do_toggle_empty = true;
                }

                if styled_button_fixed(
                    ui,
                    p,
                    m,
                    "重置数据",
                    ButtonKind::Secondary,
                    true,
                    action_w,
                )
                .clicked()
                {
                    do_reset = true;
                }
            };

            if bar_w >= 760.0 {
                ui.horizontal(|ui| {
                    render_actions(ui);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let search_edit = egui::TextEdit::singleline(&mut self.search_query)
                            .hint_text("搜索文件名、路径或编号…")
                            .vertical_align(egui::Align::Center)
                            .margin(egui::vec2(10.0, 0.0));
                        let resp = ui.add_sized([210.0, m.control_height], search_edit);
                        resp.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::WidgetType::TextEdit,
                                true,
                                "搜索核查记录",
                            )
                        });
                        if self.search_focus_requested {
                            resp.request_focus();
                            self.search_focus_requested = false;
                        }

                        styled_dropdown(
                            ui,
                            p,
                            m,
                            "workbench_status_filter",
                            "按状态筛选",
                            &mut self.status_filter,
                            &["全部状态", "已通过", "需复核", "存在异常"],
                            124.0,
                        );
                    });
                });
            } else {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                    render_actions(ui);
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    styled_dropdown(
                        ui,
                        p,
                        m,
                        "workbench_status_filter",
                        "按状态筛选",
                        &mut self.status_filter,
                        &["全部状态", "已通过", "需复核", "存在异常"],
                        124.0,
                    );
                    let search_w = (bar_w - 136.0).max(140.0);
                    let search_edit = egui::TextEdit::singleline(&mut self.search_query)
                        .hint_text("搜索文件名、路径或编号…")
                        .vertical_align(egui::Align::Center)
                        .margin(egui::vec2(10.0, 0.0));
                    let resp = ui.add_sized([search_w, m.control_height], search_edit);
                    resp.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::WidgetType::TextEdit,
                            true,
                            "搜索核查记录",
                        )
                    });
                    if self.search_focus_requested {
                        resp.request_focus();
                        self.search_focus_requested = false;
                    }
                });
            }

            if do_start_scan {
                self.simulate_empty = false;
                self.scanning = true;
                self.scan_progress = 0.0;
                self.scan_last_tick = Some(Instant::now());
                self.scan_status_text = "正在核查文件哈希（0%）…".to_owned();
                ctx.request_repaint_after(Duration::from_millis(160));
            }
            if do_cancel_scan {
                self.scanning = false;
                self.scan_status_text = format!("已在 {:.0}% 处取消", self.scan_progress * 100.0);
            }
            if do_toggle_empty {
                self.simulate_empty = !self.simulate_empty;
            }
            if do_reset {
                self.tasks = initial_tasks();
                self.selected_task_id = self.tasks.first().map(|t| t.id.to_owned());
                self.search_query.clear();
                self.status_filter = "全部状态";
                self.simulate_empty = false;
                self.scanning = false;
                self.scan_progress = 0.0;
                self.scan_status_text.clear();
            }
        });

        ui.add_space(m.row_gap);

        // 筛选后列表
        let q = self.search_query.trim().to_lowercase();
        let filtered: Vec<SampleTask> = self
            .tasks
            .iter()
            .filter(|t| {
                (self.status_filter == "全部状态" || t.status == self.status_filter)
                    && (q.is_empty()
                        || t.file_name.to_lowercase().contains(&q)
                        || t.folder.to_lowercase().contains(&q)
                        || t.id.to_lowercase().contains(&q))
            })
            .cloned()
            .collect();

        if self
            .selected_task_id
            .as_ref()
            .is_none_or(|id| !filtered.iter().any(|t| t.id == id))
        {
            self.selected_task_id = filtered.first().map(|t| t.id.to_owned());
        }

        // 进度汇总条
        surface_card(ui, p, m, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let danger_count = self
                    .tasks
                    .iter()
                    .filter(|t| t.kind == StatusKind::Danger)
                    .count();
                ui.label(
                    RichText::new(format!(
                        "共 {} 项 · 当前筛选 {} 项 · 异常 {} 项",
                        self.tasks.len(),
                        filtered.len(),
                        danger_count
                    ))
                    .size(m.secondary_size)
                    .color(p.text_secondary),
                );
                // 空闲待机态不显示进度条或占位文案，仅在核查进行中或刚产生进度结果时显示
                if self.scanning || self.scan_progress > 0.0 {
                    // 进度条宽度固定 180pt，先按所有可能状态文案预留固定文字槽，
                    // 进度条位置不随当前文案变化；可用宽度不足时整体左移并截断文字。
                    let status_font = egui::FontId::monospace(m.caption_size);
                    let status_candidates = [
                        self.scan_status_text.clone(),
                        "正在核查文件哈希（100%）…".to_owned(),
                        format!("已完成核查 · 共 {} 项", self.tasks.len()),
                        "已在 100% 处取消".to_owned(),
                    ];
                    let status_text_w = status_candidates
                        .iter()
                        .map(|text| {
                            ui.painter()
                                .layout_no_wrap(text.clone(), status_font.clone(), Color32::WHITE)
                                .size()
                                .x
                        })
                        .fold(0.0_f32, f32::max);
                    let status_slot_w = status_text_w.ceil() + 4.0;
                    let row_available_w = ui.available_width();
                    let max_slot_w = (row_available_w - 180.0 - 10.0).max(80.0);
                    let slot_w = status_slot_w.min(max_slot_w);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.allocate_ui_with_layout(
                            Vec2::new(slot_w, m.control_height),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.set_max_width(slot_w);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&self.scan_status_text)
                                            .monospace()
                                            .size(m.caption_size)
                                            .color(p.text_secondary),
                                    )
                                    .truncate(),
                                );
                            },
                        );
                        ui.add_space(10.0);
                        let bar = egui::ProgressBar::new(self.scan_progress)
                            .desired_width(180.0)
                            .desired_height(8.0)
                            .fill(p.accent_primary);
                        ui.add(bar);
                    });
                }
            });
        });

        ui.add_space(m.row_gap);

        if self.simulate_empty || filtered.is_empty() {
            surface_card(ui, p, m, |ui| {
                ui.set_min_size(egui::vec2(ui.available_width(), 300.0));
                ui.vertical_centered(|ui| {
                    ui.add_space(56.0);
                    let (empty_badge_rect, _) =
                        ui.allocate_exact_size(egui::vec2(52.0, 52.0), egui::Sense::hover());
                    ui.painter()
                        .rect_filled(empty_badge_rect, CornerRadius::ZERO, p.accent_subtle);
                    ui.painter().text(
                        empty_badge_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "空",
                        egui::FontId::proportional(22.0),
                        p.accent_primary,
                    );
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new("当前没有符合条件的核查记录")
                            .size(m.h2_size)
                            .color(p.text_primary),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("当前筛选或搜索条件下没有匹配记录，可恢复示例数据或直接开始一次模拟核查。")
                            .size(m.secondary_size)
                            .color(p.text_secondary),
                    );
                    ui.add_space(16.0);
                    let empty_action_w = shared_action_button_width(
                        ui,
                        m,
                        &[
                            ("恢复示例列表", ButtonKind::Primary),
                            ("开始模拟核查", ButtonKind::Secondary),
                        ],
                    );
                    ui.horizontal(|ui| {
                        let group_w = empty_action_w * 2.0 + 8.0;
                        ui.add_space((ui.available_width() - group_w).max(0.0) / 2.0);
                        if styled_button_fixed(
                            ui,
                            p,
                            m,
                            "恢复示例列表",
                            ButtonKind::Primary,
                            true,
                            empty_action_w,
                        )
                        .clicked()
                        {
                            self.tasks = initial_tasks();
                            self.selected_task_id = self.tasks.first().map(|t| t.id.to_owned());
                            self.search_query.clear();
                            self.status_filter = "全部状态";
                            self.simulate_empty = false;
                        }
                        if styled_button_fixed(
                            ui,
                            p,
                            m,
                            "开始模拟核查",
                            ButtonKind::Secondary,
                            !self.scanning,
                            empty_action_w,
                        )
                        .clicked()
                        {
                            self.simulate_empty = false;
                            self.scanning = true;
                            self.scan_progress = 0.0;
                            self.scan_last_tick = Some(Instant::now());
                            ctx.request_repaint_after(Duration::from_millis(160));
                        }
                    });
                });
            });
            return;
        }

        // 左右分栏：左侧四列核查记录表 + 右侧选中项详情面板（双栏严格等高齐平，底栏按钮贴底对齐）
        let avail_w = ui.available_width();
        let gap = 16.0;
        let right_w = ((avail_w - gap) * 0.36).clamp(280.0, 380.0).floor();
        let left_w = (avail_w - gap - right_w).max(400.0).floor();
        let selected_snapshot = filtered
            .iter()
            .find(|t| self.selected_task_id.as_deref() == Some(t.id))
            .cloned();
        let mut clicked_id: Option<String> = None;
        let mut delete_id: Option<String> = None;

        equal_height_card_pair(
            ui,
            p,
            m,
            "workbench_list_and_detail",
            left_w,
            right_w,
            gap,
            |ui| {
                let inner_w = ui.available_width();
                workbench_task_header(ui, p, m, inner_w);
                ui.add_space(8.0);

                for (idx, item) in filtered.iter().enumerate() {
                    let is_selected = self.selected_task_id.as_deref() == Some(item.id);
                    if workbench_task_row(
                        ui,
                        p,
                        m,
                        inner_w,
                        item.id,
                        item.file_name,
                        item.folder,
                        item.size,
                        item.status,
                        item.kind,
                        is_selected,
                    )
                    .clicked()
                    {
                        clicked_id = Some(item.id.to_owned());
                    }
                    if idx + 1 < filtered.len() {
                        ui.add_space(6.0);
                    }
                }
            },
            |ui| {
                let inner_w = ui.available_width();
                if let Some(sel) = &selected_snapshot {
                    ui.label(
                        RichText::new("选中记录详情")
                            .size(m.caption_size)
                            .color(p.text_muted),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(sel.file_name)
                            .size(m.h2_size)
                            .color(p.text_primary),
                    );
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(8.0);

                    ui.label(RichText::new("记录编号").size(m.caption_size).color(p.text_muted));
                    ui.label(
                        RichText::new(sel.id)
                            .monospace()
                            .size(m.secondary_size)
                            .color(p.text_primary),
                    );
                    ui.add_space(8.0);

                    ui.label(RichText::new("所在目录").size(m.caption_size).color(p.text_muted));
                    ui.label(
                        RichText::new(sel.folder)
                            .monospace()
                            .size(m.secondary_size)
                            .color(p.text_primary),
                    );
                    ui.add_space(8.0);

                    // 文件大小与哈希摘要并排
                    let half = ((inner_w - 12.0) * 0.5).max(90.0);
                    ui.horizontal_top(|ui| {
                        ui.spacing_mut().item_spacing.x = 12.0;
                        ui.allocate_ui_with_layout(
                            egui::vec2(half, 0.0),
                            egui::Layout::top_down(egui::Align::LEFT),
                            |ui| {
                                ui.set_width(half);
                                ui.label(
                                    RichText::new("文件大小")
                                        .size(m.caption_size)
                                        .color(p.text_muted),
                                );
                                ui.label(
                                    RichText::new(sel.size.trim())
                                        .monospace()
                                        .size(m.secondary_size)
                                        .color(p.text_primary),
                                );
                            },
                        );
                        ui.allocate_ui_with_layout(
                            egui::vec2(half, 0.0),
                            egui::Layout::top_down(egui::Align::LEFT),
                            |ui| {
                                ui.set_width(half);
                                ui.label(
                                    RichText::new("哈希摘要")
                                        .size(m.caption_size)
                                        .color(p.text_muted),
                                );
                                ui.label(
                                    RichText::new(sel.sha)
                                        .monospace()
                                        .size(m.secondary_size)
                                        .color(p.text_primary),
                                );
                            },
                        );
                    });
                    ui.add_space(8.0);

                    ui.label(RichText::new("修改时间").size(m.caption_size).color(p.text_muted));
                    ui.label(
                        RichText::new(sel.modified)
                            .monospace()
                            .size(m.secondary_size)
                            .color(p.text_primary),
                    );
                    ui.add_space(10.0);

                    status_banner(
                        ui,
                        p,
                        m,
                        sel.kind,
                        &format!("核查结论：{}", sel.status),
                        sel.note,
                    );
                }
            },
            Some(|ui: &mut egui::Ui| {
                if let Some(sel) = &selected_snapshot {
                    ui.add_space(12.0);
                    ui.separator();
                    ui.add_space(10.0);
                    if styled_button(
                        ui,
                        p,
                        m,
                        "移除选中记录（演示二次确认）",
                        ButtonKind::Danger,
                        true,
                        true,
                    )
                    .clicked()
                    {
                        delete_id = Some(sel.id.to_owned());
                    }
                }
            }),
        );

        if let Some(id) = clicked_id {
            self.selected_task_id = Some(id);
        }
        if let Some(id) = delete_id {
            self.confirm_delete_id = Some(id);
            self.open_modal(ActiveModal::ConfirmDelete);
        }
    }

    fn render_controls(&mut self, ui: &mut egui::Ui, p: Palette, m: DensityMetrics) {
        // 按钮五态
        surface_card(ui, p, m, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new("按钮层级与五态闭环（默认 / 悬停 / 按下 / 禁用 / 键盘焦点）")
                    .size(m.h2_size)
                    .color(p.text_primary),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("同一操作区最多只保留一个主按钮；所有按钮均实现精确几何居中与完整无障碍语义。")
                    .size(m.secondary_size)
                    .color(p.text_secondary),
            );
            ui.add_space(12.0);

            ui.horizontal_wrapped(|ui| {
                let button_specs = [
                    ("主操作按钮", ButtonKind::Primary, true),
                    ("次操作按钮", ButtonKind::Secondary, true),
                    ("危险操作按钮", ButtonKind::Danger, true),
                    ("禁用态主按钮", ButtonKind::Primary, false),
                    ("禁用态次按钮", ButtonKind::Secondary, false),
                ];
                let shared_w = shared_action_button_width(
                    ui,
                    m,
                    &button_specs
                        .iter()
                        .map(|(label, kind, _)| (*label, *kind))
                        .collect::<Vec<_>>(),
                );
                for (label, kind, enabled) in button_specs {
                    if styled_button_fixed(ui, p, m, label, kind, enabled, shared_w).clicked() {
                        self.demo_feedback = format!("已触发「{label}」，交互反馈已更新。");
                    }
                }
            });

            ui.add_space(10.0);
            egui::Frame::new()
                .fill(p.bg_canvas)
                .stroke(Stroke::new(1.0, p.border_subtle))
                .corner_radius(CornerRadius::ZERO)
                .inner_margin(egui::Margin::symmetric(12, 9))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(&self.demo_feedback)
                            .size(m.secondary_size)
                            .color(p.text_secondary),
                    );
                });
        });

        ui.add_space(m.section_gap);

        // 输入与内联错误 + 开关/分段/滑块（严格双列等高齐平；窄窗自动堆叠防溢出）
        let pair_gap = 14.0;
        let avail_w = ui.available_width();
        let half_w = ((avail_w - pair_gap) / 2.0).floor().max(295.0);
        let mut demo_path = self.demo_path.clone();
        let mut demo_combo = self.demo_combo;
        let mut demo_toggle_a = self.demo_toggle_a;
        let mut demo_toggle_b = self.demo_toggle_b;
        let mut demo_segment = self.demo_segment;
        let mut demo_slider = self.demo_slider;
        let mut status_update: Option<String> = None;
        let path_err = self.demo_path_error();

        equal_height_card_pair(
            ui,
            p,
            m,
            "controls_form_and_toggles",
            half_w,
            half_w,
            pair_gap,
            |ui| {
                let inner_w = ui.available_width();
                ui.label(
                    RichText::new("输入框与内联校验错误")
                        .size(m.h2_size)
                        .color(p.text_primary),
                );
                ui.add_space(4.0);
                ui.label(
                    RichText::new("校验错误紧贴控件下方以「[错误] + 中文原因」呈现，不单靠颜色区分。")
                        .size(m.secondary_size)
                        .color(p.text_secondary),
                );
                ui.add_space(12.0);
                ui.label(
                    RichText::new("目标工作目录")
                        .size(m.body_size)
                        .color(p.text_primary),
                );
                ui.add_space(4.0);
                let edit = egui::TextEdit::singleline(&mut demo_path)
                    .hint_text(r"请输入绝对路径，例如 D:\Codex\UiShowcase")
                    .desired_width((inner_w - 22.0).max(140.0))
                    .margin(egui::vec2(10.0, 8.0));
                let resp = ui.add(edit);
                resp.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::WidgetType::TextEdit,
                        true,
                        "目标工作目录",
                    )
                });

                if let Some(err) = path_err {
                    ui.add_space(6.0);
                    status_banner(
                        ui,
                        p,
                        m,
                        StatusKind::Danger,
                        &format!("[错误] {err}"),
                        "",
                    );
                }

                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    let input_action_w = shared_action_button_width(
                        ui,
                        m,
                        &[
                            ("模拟非法输入", ButtonKind::Secondary),
                            ("恢复合法路径", ButtonKind::Secondary),
                        ],
                    );
                    if styled_button_fixed(
                        ui,
                        p,
                        m,
                        "模拟非法输入",
                        ButtonKind::Secondary,
                        true,
                        input_action_w,
                    )
                    .clicked()
                    {
                        demo_path = "invalid*path?".to_owned();
                    }
                    if styled_button_fixed(
                        ui,
                        p,
                        m,
                        "恢复合法路径",
                        ButtonKind::Secondary,
                        true,
                        input_action_w,
                    )
                    .clicked()
                    {
                        demo_path = r"D:\Codex\UiShowcase".to_owned();
                    }
                });

                ui.add_space(14.0);
                ui.label(
                    RichText::new("下拉选择（深浅色弹层全适配）")
                        .size(m.body_size)
                        .color(p.text_primary),
                );
                ui.add_space(4.0);
                styled_dropdown(
                    ui,
                    p,
                    m,
                    "demo_mode_combo",
                    "校验模式",
                    &mut demo_combo,
                    &[
                        "标准校验（推荐）",
                        "严格哈希比对",
                        "仅校验文件名与大小",
                        "快速跳过大文件",
                    ],
                    inner_w,
                );
            },
            |ui| {
                let inner_w = ui.available_width();
                ui.label(
                    RichText::new("开关、分段选择与数值调节")
                        .size(m.h2_size)
                        .color(p.text_primary),
                );
                ui.add_space(12.0);

                if toggle_switch(
                    ui,
                    p,
                    m,
                    &mut demo_toggle_a,
                    "保存配置时自动校验完整性",
                )
                .changed()
                {
                    status_update = Some(format!(
                        "示例开关「保存配置时自动校验完整性」已{}",
                        if demo_toggle_a { "开启" } else { "关闭" }
                    ));
                }
                ui.add_space(10.0);
                if toggle_switch(
                    ui,
                    p,
                    m,
                    &mut demo_toggle_b,
                    "列表中仅展示存在异常的记录",
                )
                .changed()
                {
                    status_update = Some(format!(
                        "示例开关「列表中仅展示存在异常的记录」已{}",
                        if demo_toggle_b { "开启" } else { "关闭" }
                    ));
                }

                ui.add_space(16.0);
                ui.label(
                    RichText::new("分段选择（互斥模式切换）")
                        .size(m.body_size)
                        .color(p.text_primary),
                );
                ui.add_space(6.0);
                segment_bar(
                    ui,
                    p,
                    m,
                    &mut demo_segment,
                    &[(0, "精确匹配"), (1, "模糊检索"), (2, "正则规则")],
                    "匹配模式",
                );

                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    ui.set_width(inner_w);
                    ui.label(
                        RichText::new("并发扫描阈值")
                            .size(m.body_size)
                            .color(p.text_primary),
                    );
                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            ui.label(
                                RichText::new(format!("{:.0}%", demo_slider))
                                    .monospace()
                                    .size(m.body_size)
                                    .color(p.accent_primary),
                            );
                        },
                    );
                });
                ui.add_space(4.0);
                styled_slider(
                    ui,
                    p,
                    &mut demo_slider,
                    10.0,
                    100.0,
                    5.0,
                    inner_w,
                    "并发扫描阈值",
                );
            },
            None::<fn(&mut egui::Ui)>,
        );

        self.demo_path = demo_path;
        self.demo_combo = demo_combo;
        self.demo_toggle_a = demo_toggle_a;
        self.demo_toggle_b = demo_toggle_b;
        self.demo_segment = demo_segment;
        self.demo_slider = demo_slider;
        if let Some(msg) = status_update {
            self.demo_feedback = msg;
        }

        ui.add_space(m.section_gap);

        // 状态反馈四件套（预排测高锁定 4 个框精确等宽等高，左对齐垂直居中）
        surface_card(ui, p, m, |ui| {
            let panel_inner_w = ui.available_width();
            ui.set_width(panel_inner_w);
            ui.label(
                RichText::new("状态反馈四件套（信息 / 成功 / 警告 / 错误）")
                    .size(m.h2_size)
                    .color(p.text_primary),
            );
            ui.add_space(12.0);
            status_banner_grid(
                ui,
                p,
                m,
                &[
                    (
                        StatusKind::Info,
                        "[信息] OpenGL (glow) 按物理像素实时光栅化",
                        "字形图集与屏幕真实缩放倍率 1:1 匹配，100%/125%/150%/200% 均锐利清晰。",
                    ),
                    (
                        StatusKind::Success,
                        "[成功] 本地设置已持久化保存",
                        "重启应用后自动恢复当前字体、主题模式、强调色、界面密度与托盘行为。",
                    ),
                    (
                        StatusKind::Warning,
                        "[警告] 检测到 1 项需人工复核的旧版配置",
                        "警告色与品牌强调色彻底解耦，避免混淆正常高亮与风险提示。",
                    ),
                    (
                        StatusKind::Danger,
                        "[错误] 目标目录不可写或权限不足",
                        "面向用户的系统错误须转换为可理解的简体中文说明与处理建议。",
                    ),
                ],
                panel_inner_w,
            );
        });
    }

    fn render_settings(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, p: Palette, m: DensityMetrics) {
        fn responsive_setting_row(
            ui: &mut egui::Ui,
            p: Palette,
            m: DensityMetrics,
            title: &str,
            desc: &str,
            control_reserve_w: f32,
            add_control: impl FnOnce(&mut egui::Ui),
        ) {
            let avail_w = ui.available_width();
            if avail_w >= control_reserve_w + 260.0 {
                let left_w = (avail_w - control_reserve_w - 20.0).max(200.0);
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(left_w, 0.0),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            ui.set_width(left_w);
                            ui.set_max_width(left_w);
                            ui.label(RichText::new(title).size(m.h3_size).color(p.text_primary));
                            ui.label(RichText::new(desc).size(m.caption_size).color(p.text_muted));
                        },
                    );
                    let right_w = ui.available_width();
                    ui.allocate_ui_with_layout(
                        egui::vec2(right_w, 0.0),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            ui.set_width(right_w);
                            add_control(ui);
                        },
                    );
                });
            } else {
                ui.vertical(|ui| {
                    ui.label(RichText::new(title).size(m.h3_size).color(p.text_primary));
                    ui.label(RichText::new(desc).size(m.caption_size).color(p.text_muted));
                    ui.add_space(6.0);
                    add_control(ui);
                });
            }
        }

        surface_card(ui, p, m, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("外观与字体").size(m.h2_size).color(p.text_primary));
            ui.add_space(14.0);

            // 字体切换
            let mut next_font: Option<FontChoice> = None;
            let cur_font = self.settings.font_choice;
            responsive_setting_row(
                ui,
                p,
                m,
                "界面字体",
                        "默认嵌入方正公文楷体，可一键切微软雅黑 UI 实时对比",
                300.0,
                |ui| {
                    let mut font = cur_font;
                    if segment_bar(
                        ui,
                        p,
                        m,
                        &mut font,
                        &[
                            (FontChoice::FzGwKai, "方正公文楷体"),
                            (FontChoice::MicrosoftYaHei, "微软雅黑 UI"),
                        ],
                        "界面字体",
                    ) {
                        next_font = Some(font);
                    }
                },
            );
            if let Some(font) = next_font {
                self.settings.font_choice = font;
                self.apply_visuals_and_save(ctx, "界面字体已切换", true);
            }

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(10.0);

            // 主题模式
            let mut next_theme: Option<ThemeMode> = None;
            let cur_theme = self.settings.theme_mode;
            responsive_setting_row(
                ui,
                p,
                m,
                "主题模式",
                "支持浅色、深色以及跟随 Windows 系统外观，标题栏联动变色",
                300.0,
                |ui| {
                    let mut mode = cur_theme;
                    if segment_bar(
                        ui,
                        p,
                        m,
                        &mut mode,
                        &[
                            (ThemeMode::System, "跟随系统"),
                            (ThemeMode::Light, "浅色模式"),
                            (ThemeMode::Dark, "深色模式"),
                        ],
                        "主题模式",
                    ) {
                        next_theme = Some(mode);
                    }
                },
            );
            if let Some(mode) = next_theme {
                self.settings.theme_mode = mode;
                self.apply_visuals_and_save(ctx, "主题模式已更新", false);
            }

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(10.0);

            // 强调色
            let mut next_accent: Option<AccentPreset> = None;
            let cur_accent = self.settings.accent_preset;
            responsive_setting_row(
                ui,
                p,
                m,
                "品牌强调色",
                "仅替换 1 组强调色 Token，即可为不同工具建立清晰辨识度",
                300.0,
                |ui| {
                    let mut ac = cur_accent;
                    if segment_bar(
                        ui,
                        p,
                        m,
                        &mut ac,
                        &[
                            (AccentPreset::Blue, "澄明蓝"),
                            (AccentPreset::Teal, "青瓷绿"),
                            (AccentPreset::Indigo, "暮山紫"),
                            (AccentPreset::Amber, "琥珀金"),
                        ],
                        "强调色",
                    ) {
                        next_accent = Some(ac);
                    }
                },
            );
            if let Some(ac) = next_accent {
                self.settings.accent_preset = ac;
                self.apply_visuals_and_save(ctx, "强调色方案已更新", false);
            }

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(10.0);

            // 界面密度
            let mut next_density: Option<DensityMode> = None;
            let cur_density = self.settings.density_mode;
            responsive_setting_row(
                ui,
                p,
                m,
                "界面密度",
                "标准密度舒展从容；紧凑密度适合信息密集的列表与表格工具",
                300.0,
                |ui| {
                    let mut dens = cur_density;
                    if segment_bar(
                        ui,
                        p,
                        m,
                        &mut dens,
                        &[
                            (DensityMode::Standard, "标准密度"),
                            (DensityMode::Compact, "紧凑密度"),
                        ],
                        "界面密度",
                    ) {
                        next_density = Some(dens);
                    }
                },
            );
            if let Some(dens) = next_density {
                self.settings.density_mode = dens;
                self.apply_visuals_and_save(ctx, "界面密度已更新", false);
            }

            ui.add_space(10.0);
            ui.separator();
            ui.add_space(10.0);

            // 启动时侧栏形态
            let mut next_sidebar: Option<SidebarMode> = None;
            let cur_sidebar = self.settings.sidebar_mode;
            responsive_setting_row(
                ui,
                p,
                m,
                "启动时侧栏",
                "默认完整展示完整导航；也可选择缩略为窄栏与短标题，进入软件即生效",
                300.0,
                |ui| {
                    let mut mode = cur_sidebar;
                    if segment_bar(
                        ui,
                        p,
                        m,
                        &mut mode,
                        &[
                            (SidebarMode::Full, "完整展示"),
                            (SidebarMode::Compact, "缩略显示"),
                        ],
                        "启动时侧栏",
                    ) {
                        next_sidebar = Some(mode);
                    }
                },
            );
            if let Some(mode) = next_sidebar {
                self.settings.sidebar_mode = mode;
                self.sidebar_width_dirty = true;
                self.apply_visuals_and_save(ctx, "启动时侧栏形态已保存", false);
            }
        });

        ui.add_space(m.section_gap);

        // 托盘与开机自启
        surface_card(ui, p, m, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("托盘与系统启动").size(m.h2_size).color(p.text_primary));
            ui.add_space(12.0);

            let mut close_changed = false;
            responsive_setting_row(
                ui,
                p,
                m,
                "关闭主窗口时隐藏到系统托盘",
                "通过托盘菜单「退出」或 Ctrl+Q 可彻底关闭应用",
                300.0,
                |ui| {
                    if toggle_switch_bare(
                        ui,
                        p,
                        m,
                        &mut self.settings.close_to_tray,
                        "关闭主窗口时隐藏到系统托盘（通过托盘菜单「退出」可彻底关闭）",
                    )
                    .changed()
                    {
                        close_changed = true;
                    }
                },
            );
            if close_changed {
                self.apply_visuals_and_save(ctx, "关闭窗口行为已保存", false);
            }
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(10.0);

            let mut auto = self.autostart_enabled;
            let mut auto_changed = false;
            responsive_setting_row(
                ui,
                p,
                m,
                "登录时启动",
                "在 Windows 启动文件夹创建或移除快捷方式（不写注册表）",
                300.0,
                |ui| {
                    if toggle_switch_bare(
                        ui,
                        p,
                        m,
                        &mut auto,
                        "登录时启动（在 Windows 启动文件夹创建或移除快捷方式）",
                    )
                    .changed()
                    {
                        auto_changed = true;
                    }
                },
            );
            if auto_changed {
                match set_autostart_enabled(auto, self.settings.start_minimized_on_autostart) {
                    Ok(()) => {
                        self.autostart_enabled = is_autostart_enabled();
                        self.autostart_command = get_autostart_command();
                        let msg = if self.autostart_enabled {
                            "已启用登录时启动"
                        } else {
                            "已停用登录时启动"
                        };
                        self.settings_feedback = msg.to_owned();
                        self.settings_has_error = false;
                    }
                    Err(err) => {
                        self.settings_feedback = err;
                        self.settings_has_error = true;
                    }
                }
            }
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(10.0);

            let mut start_min_changed = false;
            responsive_setting_row(
                ui,
                p,
                m,
                "登录启动时默认隐藏到托盘",
                "随系统启动时自动附带 --minimized 参数驻留后台",
                300.0,
                |ui| {
                    if toggle_switch_bare(
                        ui,
                        p,
                        m,
                        &mut self.settings.start_minimized_on_autostart,
                        "登录启动时默认隐藏到系统托盘（启动参数附带 --minimized）",
                    )
                    .changed()
                    {
                        start_min_changed = true;
                    }
                },
            );
            if start_min_changed {
                self.apply_visuals_and_save(ctx, "登录启动显示行为已保存", false);
                if self.autostart_enabled {
                    let _ = set_autostart_enabled(true, self.settings.start_minimized_on_autostart);
                    self.autostart_command = get_autostart_command();
                }
            }

            ui.add_space(12.0);
            egui::Frame::new()
                .fill(p.bg_canvas)
                .stroke(Stroke::new(1.0, p.border_subtle))
                .corner_radius(CornerRadius::ZERO)
                .inner_margin(egui::Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new("当前启动文件夹快捷方式状态：")
                            .size(m.caption_size)
                            .color(p.text_muted),
                    );
                    ui.label(
                        RichText::new(&self.autostart_command)
                            .monospace()
                            .size(m.secondary_size)
                            .color(p.text_primary),
                    );
                });
        });

        ui.add_space(m.section_gap);

        // 配置路径与重置
        surface_card(ui, p, m, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new("配置文件与恢复默认")
                            .size(m.h2_size)
                            .color(p.text_primary),
                    );
                    ui.label(
                        RichText::new(format!("存储位置：{}", settings_path().display()))
                            .monospace()
                            .size(m.caption_size)
                            .color(p.text_secondary),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if styled_button(ui, p, m, "恢复默认设置", ButtonKind::Secondary, true, false)
                        .clicked()
                    {
                        self.settings = AppSettings::default();
                        self.apply_visuals_and_save(ctx, "已恢复默认外观与窗口设置", true);
                    }
                });
            });
            ui.add_space(10.0);
            status_banner(
                ui,
                p,
                m,
                if self.settings_has_error {
                    StatusKind::Danger
                } else {
                    StatusKind::Info
                },
                &self.settings_feedback,
                "",
            );
        });
    }

    fn render_about(&self, ctx: &egui::Context, ui: &mut egui::Ui, p: Palette, m: DensityMetrics) {
        surface_card(ui, p, m, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                if let Some(tex) = &self.icon_texture {
                    ui.add(egui::Image::new((tex.id(), egui::vec2(56.0, 56.0))));
                }
                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("澄明界面展示")
                                .size(m.h1_size)
                                .color(p.text_primary),
                        );
                        ui.add_space(8.0);
                        status_badge(
                            ui,
                            p,
                            m,
                            &format!("v{}", env!("CARGO_PKG_VERSION")),
                            StatusKind::Info,
                        );
                    });
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("当前为「澄明原生工具风」：0px 纯直角方块、冷瓷灰语义色板与 Win10 式利落边框。基于 Rust + egui（eframe + OpenGL glow 后端 + AccessKit 无障碍桥接）构建，按真实物理像素 1:1 光栅化高分字形图集，原生支持方正公文楷体与微软雅黑 UI 实时切换。")
                            .size(m.body_size)
                            .color(p.text_secondary),
                    );
                });
            });
        });

        ui.add_space(m.section_gap);

        surface_card(ui, p, m, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new("当前渲染与 DPI 环境读数")
                    .size(m.h2_size)
                    .color(p.text_primary),
            );
            ui.add_space(10.0);
            let ppp = ctx.pixels_per_point();
            let rect = ctx.viewport_rect();
            let metrics = format!(
                "渲染后端：Rust + eframe 0.33.3 + OpenGL (glow) + AccessKit\n\
                 当前缩放倍率：{:.0}%（pixels_per_point = {:.2}，物理 DPI = {:.0}）\n\
                 视口逻辑尺寸：{:.0} × {:.0} pt（物理渲染 {:.0} × {:.0} px）\n\
                 系统托盘状态：{}",
                ppp * 100.0,
                ppp,
                ppp * 96.0,
                rect.width(),
                rect.height(),
                rect.width() * ppp,
                rect.height() * ppp,
                if self.tray.is_registered() {
                    "已注册（澄明界面展示）"
                } else {
                    "当前桌面无 Shell_TrayWnd（独立测试桌面）"
                }
            );
            egui::Frame::new()
                .fill(p.bg_surface_nested)
                .stroke(Stroke::new(1.0, p.border_subtle))
                .corner_radius(CornerRadius::ZERO)
                .inner_margin(egui::Margin::same(14))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(
                        RichText::new(metrics)
                            .monospace()
                            .size(m.secondary_size)
                            .color(p.text_primary),
                    );
                });
        });
    }

    fn render_active_modal(&mut self, ctx: &egui::Context, p: Palette, m: DensityMetrics) {
        match self.modal {
            ActiveModal::None => {}
            ActiveModal::Settings => {
                let opened_at = self.modal_opened_at;
                let closed = centered_modal(
                    ctx,
                    p,
                    m,
                    "settings_modal",
                    "主题与设置",
                    opened_at,
                    720.0,
                    620.0,
                    |ui| {
                        self.render_settings(ctx, ui, p, m);
                    },
                    None::<fn(&mut egui::Ui) -> bool>,
                );
                if closed {
                    self.close_modal();
                }
            }
            ActiveModal::About => {
                let opened_at = self.modal_opened_at;
                let closed = centered_modal(
                    ctx,
                    p,
                    m,
                    "about_modal",
                    "关于与环境",
                    opened_at,
                    580.0,
                    440.0,
                    |ui| {
                        self.render_about(ctx, ui, p, m);
                    },
                    None::<fn(&mut egui::Ui) -> bool>,
                );
                if closed {
                    self.close_modal();
                }
            }
            ActiveModal::ConfirmDelete => {
                let Some(target_id) = self.confirm_delete_id.clone() else {
                    self.close_modal();
                    return;
                };
                let target_name = self
                    .tasks
                    .iter()
                    .find(|t| t.id == target_id)
                    .map(|t| t.file_name)
                    .unwrap_or("选中记录")
                    .to_owned();
                let opened_at = self.modal_opened_at;
                let mut action: Option<bool> = None;

                let closed = centered_modal(
                    ctx,
                    p,
                    m,
                    "confirm_delete_modal",
                    "确认移除演示记录",
                    opened_at,
                    440.0,
                    250.0,
                    |ui| {
                        ui.label(
                            RichText::new(format!(
                                "确定要从当前演示列表中移除「{target_name}」吗？\n\n此操作仅影响界面演示数据，不会删除磁盘上的任何真实文件。"
                            ))
                            .size(m.body_size)
                            .color(p.text_secondary),
                        );
                    },
                    Some(|ui: &mut egui::Ui| -> bool {
                        let mut close_clicked = false;
                        let action_w = shared_action_button_width(
                            ui,
                            m,
                            &[
                                ("确认移除", ButtonKind::Danger),
                                ("取消", ButtonKind::Secondary),
                            ],
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if styled_button_fixed(
                                ui,
                                p,
                                m,
                                "确认移除",
                                ButtonKind::Danger,
                                true,
                                action_w,
                            )
                            .clicked()
                            {
                                action = Some(true);
                                close_clicked = true;
                            }
                            ui.add_space(8.0);
                            if styled_button_fixed(
                                ui,
                                p,
                                m,
                                "取消",
                                ButtonKind::Secondary,
                                true,
                                action_w,
                            )
                            .clicked()
                            {
                                action = Some(false);
                                close_clicked = true;
                            }
                        });
                        close_clicked
                    }),
                );

                match action {
                    Some(true) => {
                        self.tasks.retain(|t| t.id != target_id);
                        self.close_modal();
                    }
                    Some(false) => {
                        self.close_modal();
                    }
                    None if closed => {
                        self.close_modal();
                    }
                    None => {}
                }
            }
        }
    }
}

impl eframe::App for ShowcaseApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.process_tray_events(ctx);
        self.process_mcp_calls(ctx);
        self.tick_scan_if_running(ctx);
        let window_geometry = ctx.input(|i| {
            let viewport = i.viewport();
            if viewport.minimized.unwrap_or(false)
                || viewport.maximized.unwrap_or(false)
                || viewport.fullscreen.unwrap_or(false)
            {
                None
            } else {
                Some((
                    viewport.outer_rect.map(|rect| rect.min),
                    viewport.inner_rect.map(|rect| rect.size()),
                ))
            }
        });
        if let Some((outer_pos, inner_size)) = window_geometry {
            if let Some(pos) = outer_pos {
                self.last_window_outer_pos = Some(pos);
            }
            if let Some(size) = inner_size {
                self.last_window_inner_size = Some(size);
            }
        }
        self.last_window_scale = ctx.pixels_per_point();

        if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Q)) {
            self.request_exit(ctx);
        }
        if self.modal == ActiveModal::None
            && ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::Comma))
        {
            self.open_modal(ActiveModal::Settings);
        }
        if self.modal == ActiveModal::None
            && ctx.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::F))
        {
            if self.page != Page::Workbench {
                self.switch_page(ctx, Page::Workbench);
            }
            self.search_focus_requested = true;
            ctx.request_repaint();
        }

        if ctx.input(|i| i.viewport().close_requested())
            && self.settings.close_to_tray
            && self.tray.is_registered()
            && !self.exit_requested
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }

        let p = resolve_palette(self.settings.theme_mode, self.settings.accent_preset);
        let m = DensityMetrics::from_mode(self.settings.density_mode, self.settings.font_choice);
        let (page_opacity, page_offset) = self.page_transition_state(ctx);

        self.render_sidebar(ctx, p, m);
        self.render_header(ctx, p, m, page_opacity);

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.bg_canvas)
                    .inner_margin(egui::Margin::same(m.page_pad)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if page_opacity < 1.0 || page_offset != egui::Vec2::ZERO {
                            let shifted = ui.available_rect_before_wrap().translate(page_offset);
                            ui.scope_builder(egui::UiBuilder::new().max_rect(shifted), |ui| {
                                ui.multiply_opacity(page_opacity);
                                match self.page {
            Page::Overview => self.render_overview(ui, p, m),
            Page::Charts => self.render_charts(ui, p, m),
            Page::Workbench => self.render_workbench(ctx, ui, p, m),
            Page::Controls => self.render_controls(ui, p, m),
                                }
                            });
                        } else {
                            match self.page {
                                Page::Overview => self.render_overview(ui, p, m),
                                Page::Charts => self.render_charts(ui, p, m),
                                Page::Workbench => self.render_workbench(ctx, ui, p, m),
                                Page::Controls => self.render_controls(ui, p, m),
                            }
                        }
                    });
            });

        self.render_active_modal(ctx, p, m);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let (Some(pos), Some(size)) = (self.last_window_outer_pos, self.last_window_inner_size) {
            if size.x >= 160.0 && size.y >= 90.0 {
                self.settings.window_pos = Some([pos.x, pos.y]);
                self.settings.window_size = Some([size.x, size.y]);
                self.settings.window_scale = Some(self.last_window_scale);
                let _ = save_settings(&self.settings);
            }
        }
        self.tray.shutdown();
    }
}
