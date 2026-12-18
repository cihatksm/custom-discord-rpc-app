#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod rpc;
mod update;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Custom Discord RPC")
            .with_inner_size([560.0, 820.0])
            .with_min_inner_size([440.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Custom Discord RPC",
        options,
        Box::new(|cc| Ok(Box::new(app::RpcApp::new(cc)))),
    )
}
