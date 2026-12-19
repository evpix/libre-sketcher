//! Libre Sketcher — a free 3D sketching application inspired by
//! classic push/pull modelers. Rust + egui (eframe, glow backend).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod camera;
mod icons;
mod math;
mod model;
mod overlay;
mod pick;
mod render;
mod tools;
mod ui;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let icon = crate::icons::app_icon_rgba().map(|(rgba, w, h)| {
        egui::IconData {
            rgba,
            width: w,
            height: h,
        }
    });
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1400.0, 900.0])
            .with_min_inner_size([800.0, 500.0])
            .with_title("Libre Sketcher")
            .with_icon(icon.unwrap_or_default()),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "Libre Sketcher",
        options,
        Box::new(|cc| {
            egui_extras_setup(cc);
            Ok(Box::new(app::App::new(cc)))
        }),
    )
}

/// Nothing extra to set up for now; kept as a hook for fonts/themes.
fn egui_extras_setup(_cc: &eframe::CreationContext<'_>) {}
