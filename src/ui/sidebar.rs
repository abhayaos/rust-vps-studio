use eframe::egui;
pub fn show(ctx: &egui::Context, page: &mut usize) {
    egui::SidePanel::left("navigation").default_width(190.0).show(ctx, |ui| {
        ui.heading("VPS STUDIO"); ui.label("Infrastructure workspace"); ui.separator();
        for (i, name) in ["Overview", "Servers", "Commands"].iter().enumerate() {
            ui.selectable_value(page, i, *name);
        }
    });
}
