#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod currencies;
mod expr;
mod icon;
mod rates;
mod storage;
mod theme;
mod win_platform;

use app::HuilvjiApp;
use eframe::egui;
use eframe::egui::viewport::WindowLevel;
use storage::DataStore;

const DEFAULT_WIDTH: f32 = 340.0;
const DEFAULT_HEIGHT: f32 = 480.0;

fn main() -> eframe::Result<()> {
    let store = DataStore::resolve();
    let config = store.load_config();

    let icon_size = 64u32;
    let icon_data = egui::IconData {
        rgba: icon::render_icon_rgba(icon_size),
        width: icon_size,
        height: icon_size,
    };

    let init_size = config
        .window_size
        .unwrap_or([DEFAULT_WIDTH, DEFAULT_HEIGHT]);

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("汇率计")
        .with_inner_size(init_size)
        .with_min_inner_size([320.0, 360.0])
        .with_max_inner_size([460.0, 960.0])
        .with_maximize_button(false)
        .with_icon(icon_data)
        .with_window_level(if config.always_on_top {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        });

    if let Some(pos) = config.window_pos {
        viewport = viewport.with_position(pos);
    }

    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "汇率计",
        native_options,
        Box::new(move |cc| Ok(Box::new(HuilvjiApp::new(cc, store, config)))),
    )
}
