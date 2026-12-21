#![windows_subsystem = "windows"]

mod actions;
mod app;
mod export;
mod model;
mod network;
mod oui;
mod probe;
mod scanner;
mod store;
mod theme;
mod views;
mod widgets;
#[cfg(windows)]
mod win;

use cpui::{Appearance, Bitmap, Locale, Options};

pub const APP_ICON_PNG: &[u8] = include_bytes!("../icons/app-64.png");

fn main() -> Result<(), cpui::Error> {
    #[cfg(windows)]
    if !win::claim_single_instance() {
        return Ok(());
    }

    let app = app::IpScanApp::new();
    let initial_appearance = match app.cfg.theme.as_str() {
        "light" => Appearance::Light,
        "dark" => Appearance::Dark,
        _ => Appearance::System,
    };

    let mut options = Options::new("IPScan — 原生局域网扫描器")
        .size(1380, 860)
        .min_size(1020, 640)
        .centered()
        .integrated_title_bar(true)
        .appearance(initial_appearance)
        .themes(theme::apple_light_theme(), theme::apple_dark_theme())
        .locale(Locale::zh_cn())
        .app_id("io.ipscan.cpui");

    if let Ok(bmp) = Bitmap::from_png(APP_ICON_PNG) {
        options = options.icon(bmp);
    }

    cpui::run_in_background(options, app)
}
