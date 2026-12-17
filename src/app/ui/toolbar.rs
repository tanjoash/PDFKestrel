use eframe::egui;

use crate::app::PdfKestrelApp;

impl PdfKestrelApp {
    pub(in crate::app) fn document_toolbar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("document_toolbar").show(ui, |ui| {
            ui.label("Toolbar");
        });
    }
}
