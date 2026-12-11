use image::DynamicImage;
use pdfium_render::prelude::*;
use std::path::PathBuf;

#[derive(Debug)]
pub struct PageInfo {
    pub width: f32,
    pub height: f32,
}

pub fn init_pdfium() -> Result<Pdfium, PdfiumError> {
    let pdfium_library_path: PathBuf = Pdfium::pdfium_platform_library_name_at_path("./");
    let binding: Box<dyn PdfiumLibraryBindings> = Pdfium::bind_to_library(pdfium_library_path)?;
    let pdfium: Pdfium = Pdfium::new(binding);

    Ok(pdfium)
}

pub fn get_page_info(pdf: &PdfDocument<'_>) -> Result<Vec<PageInfo>, PdfiumError> {
    let mut page_info: Vec<PageInfo> = Vec::new();

    for index in 0..pdf.pages().len() {
        let page = pdf.pages().page_size(index)?;

        let info = PageInfo {
            width: page.width().value,
            height: page.height().value,
        };

        page_info.push(info);
    }

    Ok(page_info)
}

pub fn render_page(
    pdf: &PdfDocument<'_>,
    index: PdfPageIndex,
    render_config: &PdfRenderConfig,
) -> Result<DynamicImage, PdfiumError> {
    let page = pdf.pages().get(index)?;

    let render: PdfBitmap<'_> = page.render_with_config(render_config)?;

    let image: DynamicImage = render.as_image()?;

    Ok(image)
}
