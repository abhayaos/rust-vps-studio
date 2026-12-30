use crate::{core::{connection::Server, ssh}, ui::{sidebar, dashboard}};
use eframe::egui;
use std::sync::mpsc::{self, Receiver};
#[derive(Default)]
pub struct Studio {
    server: Server, page: usize, command: String, output: String,
    pending: Option<Receiver<String>>,
}
impl Studio {
    fn run(&mut self, ctx: &egui::Context, command: String) {
        if self.pending.is_some() { return; }
        let server = self.server.clone(); let ctx = ctx.clone();
        let (tx, rx) = mpsc::channel(); self.pending = Some(rx);
        self.output = "Connecting...".into();
        std::thread::spawn(move || {
            let result = ssh::execute(server, command).unwrap_or_else(|e| format!("Error: {e}"));
            let _ = tx.send(result); ctx.request_repaint();
        });
    }
}
impl eframe::App for Studio {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        ctx.set_visuals(egui::Visuals::dark());
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(output) => { self.output = output; self.pending = None; },
                Err(mpsc::TryRecvError::Disconnected) => { self.output = "Worker disconnected".into(); self.pending = None; },
                _ => {}
            }
        }
        sidebar::show(ctx, &mut self.page);
        egui::CentralPanel::default().show(ctx, |ui| {
            match self.page {
                0 => { if dashboard::show(ui) { self.run(ctx, "uptime; free -h; df -h; cat /proc/loadavg".into()); } },
                1 => {
                    ui.heading("Server connection");
                    for (label, value) in [("Hostname or IP", &mut self.server.host), ("SSH port", &mut self.server.port), ("Username", &mut self.server.user), ("Verified SHA256 host key (colon-separated hex)", &mut self.server.fingerprint)] {
                        ui.label(label); ui.text_edit_singleline(value);
                    }
                    ui.label("Password (not saved)"); ui.add(egui::TextEdit::singleline(&mut self.server.password).password(true));
                    if ui.button("Test connection").clicked() { self.run(ctx, "whoami; hostname".into()); }
                },
                _ => {
                    ui.heading("Remote commands"); ui.text_edit_singleline(&mut self.command);
                    if ui.button("Execute").clicked() && !self.command.trim().is_empty() { self.run(ctx, self.command.clone()); }
                }
            }
            ui.separator(); ui.label(if self.pending.is_some() { "Working..." } else { "Output" });
            egui::ScrollArea::both().show(ui, |ui| { ui.add(egui::TextEdit::multiline(&mut self.output).code_editor().interactive(false).desired_width(f32::INFINITY)); });
        });
    }
}
