//! WT Test Drive: sets up Ground, Naval, Air and Helicopter test drives as
//! War Thunder user missions. Single portable executable; all state lives in
//! one data folder that Settings → Uninstall removes.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod i18n;
mod images;
mod net;
mod paths;
mod store;
mod theme;
mod widgets;

use eframe::egui;

/// 64×64 window icon drawn in code: orange ring with a crosshair.
fn icon() -> egui::IconData {
    let n = 64usize;
    let mut rgba = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let (dx, dy) = (x as f32 - 31.5, y as f32 - 31.5);
            let r = (dx * dx + dy * dy).sqrt();
            let ring = (24.0..29.0).contains(&r);
            let cross = (dx.abs() < 2.0 || dy.abs() < 2.0) && r < 22.0 && r > 6.0;
            let dot = r < 3.5;
            if ring || cross || dot {
                let i = (y * n + x) * 4;
                rgba[i..i + 4].copy_from_slice(&[240, 130, 40, 255]);
            }
        }
    }
    egui::IconData { rgba, width: n as u32, height: n as u32 }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("WT Test Drive")
            .with_inner_size([1360.0, 860.0])
            .with_min_inner_size([1100.0, 680.0])
            .with_icon(icon()),
        ..Default::default()
    };
    eframe::run_native("WT Test Drive", options, Box::new(|cc| Ok(Box::new(app::WtdApp::new(cc)))))
}
