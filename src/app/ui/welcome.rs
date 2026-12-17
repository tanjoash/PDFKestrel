use eframe::egui;

use crate::app::PdfKestrelApp;

impl PdfKestrelApp {
    pub(in crate::app) fn welcome_view(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(80.0);
            ui.heading("PDFKestrel");
            ui.label("A lightweight PDF editor");
            ui.add_space(20.0);
            if ui.button("Open PDF").clicked() {
                self.open_pdf(ui.ctx())
            };
            ui.label("⌘O to open a document");
            ui.label(&self.status);
        });
    }
}
