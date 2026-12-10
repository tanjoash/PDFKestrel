use image::DynamicImage;
use pdfium_render::prelude::*;
use std::path::{Path, PathBuf};

pub fn render_first_page(file_path: &Path) -> Result<DynamicImage, PdfiumError> {
    let pdfium_library_path: PathBuf = Pdfium::pdfium_platform_library_name_at_path("./");
    let binding: Box<dyn PdfiumLibraryBindings> = Pdfium::bind_to_library(pdfium_library_path)?;
    let pdfium: Pdfium = Pdfium::new(binding);

    let pdf: PdfDocument<'_> = pdfium.load_pdf_from_file(file_path, None)?;

    let page1: PdfPage<'_> = pdf.pages().get(0)?;

    let render_config: PdfRenderConfig = PdfRenderConfig::new()
        .set_target_width(1000)
        .set_maximum_height(2000);

    let render: PdfBitmap<'_> = page1.render_with_config(&render_config)?;

    let image: DynamicImage = render.as_image()?;

    Ok(image)
}
