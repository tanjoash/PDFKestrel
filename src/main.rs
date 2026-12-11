mod app;
mod menu;
mod pdf;
mod renderer;

fn main() -> eframe::Result {
    let app_name: &str = "PDFKestrel";

    let options: eframe::NativeOptions = eframe::NativeOptions::default();

    let creator: eframe::AppCreator<'_> =
        Box::new(|cc| Ok(Box::new(app::PdfKestrelApp::new(&cc.egui_ctx))));

    eframe::run_native(app_name, options, creator)
}
