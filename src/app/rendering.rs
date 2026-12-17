use eframe::egui;
use std::ops::Range;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, SendError, Sender};

use super::PdfKestrelApp;
use super::document::{DocumentState, Page, PageRenderState};
use super::navigation::ScrollDirection;

use crate::pdf::renderer::{self, RenderRequest, RenderResult, RenderTarget};

pub(super) struct RenderingState {
    render_tx: Sender<RenderRequest>,
    render_rx: Receiver<RenderResult>,
    pending_page: Option<usize>,
    cached_pages: Vec<usize>,
    cached_thumbnails: Vec<usize>,
}

impl RenderingState {
    pub(super) fn new(ctx: &egui::Context) -> Self {
        let (render_tx, render_rx) = renderer::start(ctx.clone());

        Self {
            render_tx,
            render_rx,
            pending_page: None,
            cached_pages: Vec::new(),
            cached_thumbnails: Vec::new(),
        }
    }

    pub(super) fn reset_for_document(&mut self) {
        self.cached_pages.clear();
        self.cached_thumbnails.clear();
        self.pending_page = None;
    }

    pub(super) fn try_receive(&self) -> Option<RenderResult> {
        self.render_rx.try_recv().ok()
    }

    pub(super) fn request_open(
        &self,
        document_id: u64,
        path: PathBuf,
    ) -> Result<(), SendError<RenderRequest>> {
        self.render_tx
            .send(RenderRequest::Open { document_id, path })
    }

    pub(super) fn request_thumbnail(&mut self, document_id: u64, index: usize) {
        if self.is_render_pending() {
            return;
        }

        let request = RenderRequest::Render {
            document_id,
            index,
            width: 320,
            height: 640,
            target: RenderTarget::Thumbnail,
        };

        if self.render_tx.send(request).is_ok() {
            self.pending_page = Some(index);
        }
    }

    pub(super) fn is_render_pending(&self) -> bool {
        self.pending_page.is_some()
    }

    fn evict_unused_textures(&mut self, pages: &mut [Page], keep_start: usize, keep_end: usize) {
        self.cached_pages.retain(|&index| {
            if index < keep_start || index > keep_end {
                pages[index].render_state = PageRenderState::Unrendered;
                false
            } else {
                true
            }
        });
    }

    pub(super) fn evict_unused_thumbnails(&mut self, pages: &mut [Page], keep_range: Range<usize>) {
        self.cached_thumbnails.retain(|&index| {
            if keep_range.contains(&index) {
                true
            } else {
                pages[index].thumbnail_state = PageRenderState::Unrendered;
                false
            }
        });
    }

    pub(super) fn schedule_document_render(
        &mut self,
        document: &mut DocumentState,
        scroll_direction: ScrollDirection,
        first_visible: Option<usize>,
        last_visible: Option<usize>,
        render_candidate: Option<usize>,
        ctx: &egui::Context,
    ) {
        if let (Some(first), Some(last)) = (first_visible, last_visible) {
            let keep_start = first.saturating_sub(2);
            let keep_end = last.saturating_add(2);

            self.evict_unused_textures(&mut document.pages, keep_start, keep_end);

            if !self.is_render_pending() {
                let candidate = render_candidate.or_else(|| {
                    let neighbours = match scroll_direction {
                        ScrollDirection::Down => [
                            last.checked_add(1),
                            last.checked_add(2),
                            first.checked_sub(1),
                            first.checked_sub(2),
                        ],
                        ScrollDirection::Up => [
                            first.checked_sub(1),
                            first.checked_sub(2),
                            last.checked_add(1),
                            last.checked_add(2),
                        ],
                    };

                    neighbours.into_iter().flatten().find(|&index| {
                        index < document.pages.len()
                            && matches!(
                                &document.pages[index].render_state,
                                PageRenderState::Unrendered
                            )
                    })
                });

                if let Some(index) = candidate {
                    let density = ctx.pixels_per_point().min(2.0);

                    let max_side = ctx.input(|input| input.max_texture_side) as i32;

                    let width = ((1000.0 * density).round() as i32).min(max_side);

                    let height = ((2000.0 * density).round() as i32).min(max_side);

                    let request = RenderRequest::Render {
                        document_id: document.document_id(),
                        index,
                        width,
                        height,
                        target: RenderTarget::Document,
                    };

                    if self.render_tx.send(request).is_ok() {
                        self.pending_page = Some(index);
                        println!("Requested page {}", index + 1);
                    }
                }
            }
        }
    }

    fn apply_render_result(
        &mut self,
        pages: &mut [Page],
        index: usize,
        target: RenderTarget,
        result: Result<egui::ColorImage, String>,
        ctx: &egui::Context,
    ) {
        self.pending_page = None;

        let prefix = match &target {
            RenderTarget::Document => "pdf_page",
            RenderTarget::Thumbnail => "pdf_thumbnail",
        };

        let state = match result {
            Ok(image) => {
                let texture = ctx.load_texture(
                    format!("{prefix}_{index}"),
                    image,
                    egui::TextureOptions::LINEAR,
                );

                PageRenderState::Ready(texture)
            }

            Err(error) => {
                eprintln!("Rendering failed: {error}");
                PageRenderState::Failed
            }
        };

        match target {
            RenderTarget::Document => {
                if matches!(&state, PageRenderState::Ready(_)) {
                    self.cached_pages.push(index);
                }

                pages[index].render_state = state;
            }

            RenderTarget::Thumbnail => {
                if matches!(&state, PageRenderState::Ready(_)) {
                    self.cached_thumbnails.push(index);
                }

                pages[index].thumbnail_state = state;
            }
        }
    }
}

impl PdfKestrelApp {
    pub(super) fn receive_render_results(&mut self, ctx: &egui::Context) {
        while let Some(response) = self.rendering.try_receive() {
            match response {
                RenderResult::Opened {
                    document_id,
                    result,
                } if document_id == self.document.document_id() => match result {
                    Ok(info) => {
                        self.document.load_pages(info);
                        self.status.clear();

                        if !self.document.pages.is_empty() {
                            self.navigation.navigate_to_document_start();
                        }
                    }

                    Err(error) => {
                        self.status = error;
                    }
                },

                RenderResult::Rendered {
                    document_id,
                    index,
                    target,
                    result,
                } if document_id == self.document.document_id() => {
                    self.rendering.apply_render_result(
                        &mut self.document.pages,
                        index,
                        target,
                        result,
                        ctx,
                    );
                }

                RenderResult::StartupFailed(error) => {
                    self.status = error;
                }

                _ => {}
            }
        }
    }
}
