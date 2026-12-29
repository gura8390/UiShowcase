#![windows_subsystem = "windows"]

mod app;
mod charts;
mod event_loop;
mod mcp;
mod settings;
mod system;
mod theme;
mod widgets;

use app::ShowcaseApp;
use eframe::egui;
use settings::load_settings;
use system::{SingleInstanceGuard, TrayController, load_window_icon};

fn main() -> eframe::Result<()> {
    let Some(_guard) = SingleInstanceGuard::try_acquire() else {
        return Ok(());
    };

    let start_minimized = std::env::args().any(|a| a.eq_ignore_ascii_case("--minimized"));
    let (tray, tray_rx) = TrayController::start();
    let (saved_settings, _) = load_settings();
    let saved_size = saved_settings
        .window_size
        .filter(|size| size[0] >= 820.0 && size[1] >= 540.0)
        .unwrap_or([1180.0, 760.0]);

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("澄明界面展示")
        .with_inner_size(saved_size)
        .with_min_inner_size([820.0, 540.0])
        .with_visible(!start_minimized);

    if let Some([x, y]) = saved_settings.window_pos {
        let scale = saved_settings
            .window_scale
            .unwrap_or_else(system::system_scale_factor);
        if let Some((safe_x, safe_y)) =
            system::sanitize_window_position(x, y, saved_size[0], saved_size[1], scale)
        {
            viewport = viewport.with_position([safe_x, safe_y]);
        }
    }

    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Glow,
        centered: true,
        ..Default::default()
    };

    event_loop::run(
        "澄明界面展示",
        options,
        Box::new(move |cc| Ok(Box::new(ShowcaseApp::new(cc, tray, tray_rx)))),
    )
}
