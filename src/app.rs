use eframe::egui;
use rfd::FileDialog;

use std::path::PathBuf;

use crate::pdf;

pub struct PdfKestrelApp {
  file_path: Option<PathBuf>,
  page_texture: Option<egui::TextureHandle>,
}

impl PdfKestrelApp {
    pub fn new() -> Self {
        Self {
            file_path: None,
            page_texture: None,
        }
    }
}

impl eframe::App for PdfKestrelApp {
  fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
    ui.heading("PDFKestrel");
    ui.label("A lightweight PDF editor");
    if ui.button("Open PDF").clicked() {
      let selected_file: Option<PathBuf> = FileDialog::new()
        .add_filter("PDF Document", &["pdf"])
        .pick_file();
      if let Some(path) = selected_file {
        match pdf::render_first_page(&path) {
          Ok(image) => {

            self.file_path = Some(path);

            let rgba = image.into_rgba8();

            let size: [usize; 2] = [
                rgba.width() as usize,
                rgba.height() as usize,
            ];

            let color_image: egui::ColorImage =
              egui::ColorImage::from_rgba_unmultiplied(
                  size,
                  rgba.as_raw(),
              );

            let texture: egui::TextureHandle = ui.ctx().load_texture(
              "pdf_page",
              color_image,
              egui::TextureOptions::LINEAR,
            );

            self.page_texture = Some(texture);
          },
          Err(error) => {
            println!("Failed to render into image: {error}")
          }
        }
      }
    }
    if let Some(texture) = &self.page_texture {
      ui.image((texture.id(), texture.resolution_vec2()));
    }
  }
}