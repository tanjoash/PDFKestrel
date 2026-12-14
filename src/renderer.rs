use eframe::egui;
use pdfium_render::prelude::*;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use crate::pdf;

pub enum RenderTarget {
    Document,
    Thumbnail,
}
pub enum RenderRequest {
    Open {
        document_id: u64,
        path: PathBuf,
    },
    Render {
        document_id: u64,
        index: usize,
        width: i32,
        height: i32,
        target: RenderTarget,
    },
}

pub enum RenderResult {
    Opened {
        document_id: u64,
        result: Result<Vec<pdf::PageInfo>, String>,
    },
    Rendered {
        document_id: u64,
        index: usize,
        target: RenderTarget,
        result: Result<egui::ColorImage, String>,
    },
    StartupFailed(String),
}

fn render_image(
    document: &PdfDocument<'_>,
    index: usize,
    width: i32,
    height: i32,
) -> Result<egui::ColorImage, PdfiumError> {
    let config = PdfRenderConfig::new()
        .set_target_width(width)
        .set_maximum_height(height);

    let image = pdf::render_page(document, index as PdfPageIndex, &config)?;

    let rgba = image.into_rgba8();

    let size = [rgba.width() as usize, rgba.height() as usize];

    Ok(egui::ColorImage::from_rgba_unmultiplied(
        size,
        rgba.as_raw(),
    ))
}

pub fn start(ctx: egui::Context) -> (Sender<RenderRequest>, Receiver<RenderResult>) {
    let (request_tx, request_rx) = mpsc::channel::<RenderRequest>();
    let (result_tx, result_rx) = mpsc::channel::<RenderResult>();

    thread::spawn(move || {
        let pdfium = match pdf::init_pdfium() {
            Ok(pdfium) => pdfium,
            Err(error) => {
                let _ = result_tx.send(RenderResult::StartupFailed(error.to_string()));
                ctx.request_repaint();
                return;
            }
        };

        let mut document: Option<(u64, PdfDocument<'_>)> = None;

        while let Ok(request) = request_rx.recv() {
            let response = match request {
                RenderRequest::Open { document_id, path } => {
                    document = None;

                    let result = pdfium
                        .load_pdf_from_file(&path, None)
                        .and_then(|pdf_document| {
                            let info = pdf::get_page_info(&pdf_document)?;
                            document = Some((document_id, pdf_document));
                            Ok(info)
                        })
                        .map_err(|error| error.to_string());

                    RenderResult::Opened {
                        document_id,
                        result,
                    }
                }

                RenderRequest::Render {
                    document_id,
                    index,
                    width,
                    height,
                    target,
                } => {
                    let result = match &document {
                        Some((id, pdf_document)) if *id == document_id => {
                            render_image(pdf_document, index, width, height)
                                .map_err(|error| error.to_string())
                        }
                        _ => Err("Document not available".to_string()),
                    };

                    RenderResult::Rendered {
                        document_id,
                        index,
                        target,
                        result,
                    }
                }
            };

            if result_tx.send(response).is_err() {
                break;
            }

            ctx.request_repaint();
        }
    });

    (request_tx, result_rx)
}
