use eframe::egui;
pub fn show(ui: &mut egui::Ui) -> bool {
    ui.heading("Server overview");
    ui.label("Collect uptime, memory, disk and load from your remote Linux server.");
    ui.button("Refresh server metrics").clicked()
}
