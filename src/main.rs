mod app;
mod cli;
mod pdf;

fn main() -> eframe::Result {
    //cli_run

    let app_name: &str = "PDFKestrel";

    let options: eframe::NativeOptions =
        eframe::NativeOptions::default();

    let creator: eframe::AppCreator<'_> =
        Box::new(|_cc| Ok(Box::new(app::PdfKestrelApp::new())));

    eframe::run_native(app_name, options, creator)
}