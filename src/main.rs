#![windows_subsystem = "windows"]

use eframe::egui;

#[derive(Default)]
struct VpsStudio;

impl eframe::App for VpsStudio {
    fn update(
        &mut self,
        ctx: &egui::Context,
        _frame: &mut eframe::Frame,
    ) {
        ctx.set_visuals(egui::Visuals::dark());

        egui::SidePanel::left("sidebar")
            .default_width(220.0)
            .show(ctx, |ui| {
                ui.heading("VPS STUDIO");
                ui.separator();

                ui.button("Dashboard").clicked();
                ui.button("Servers").clicked();
                ui.button("SSH Terminal").clicked();
                ui.button("File Explorer").clicked();
                ui.button("Nginx").clicked();
                ui.button("Docker").clicked();
                ui.button("Settings").clicked();
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Server Dashboard");
            ui.separator();
            ui.label("Welcome to VPS Studio");
            ui.label("No servers connected.");
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0]),
        ..Default::default()
    };

    eframe::run_native(
        "VPS Studio",
        options,
        Box::new(|_cc| Ok(Box::new(VpsStudio))),
    )
}