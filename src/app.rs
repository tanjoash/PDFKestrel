use eframe::egui;
use rfd::FileDialog;

use std::path::PathBuf;

use std::sync::mpsc::{Receiver, Sender};

use crate::menu;
use crate::pdf;
use crate::renderer::{self, RenderRequest, RenderResult};

enum PageRenderState {
    Unrendered,
    Ready(egui::TextureHandle),
    Failed,
}

struct Page {
    display_size: egui::Vec2,
    render_state: PageRenderState,
}

impl Page {
    fn new(info: pdf::PageInfo) -> Self {
        let scale = (1000.0 / info.width).min(2000.0 / info.height);
        let size = egui::vec2(info.width * scale, info.height * scale);

        Self {
            display_size: size,
            render_state: PageRenderState::Unrendered,
        }
    }
}

pub struct PdfKestrelApp {
    _menu: muda::Menu,
    file_path: Option<PathBuf>,
    scroll_to_page: Option<usize>,
    pages: Vec<Page>,
    cached_pages: Vec<usize>,

    render_tx: Sender<RenderRequest>,
    render_rx: Receiver<RenderResult>,
    document_id: u64,
    pending_page: Option<usize>,
    status: String,
}

impl PdfKestrelApp {
    pub fn new(ctx: &egui::Context) -> Self {
        // native menu
        let native_menu = menu::create_menu().expect("Failed to create native menu");

        native_menu.init_for_nsapp();

        let (render_tx, render_rx) = renderer::start(ctx.clone());

        Self {
            _menu: native_menu,
            file_path: None,
            scroll_to_page: None,
            pages: Vec::new(),
            cached_pages: Vec::new(),

            render_tx,
            render_rx,
            document_id: 0,
            pending_page: None,
            status: String::new(),
        }
    }

    fn welcome_view(&mut self, ui: &mut egui::Ui) {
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

    fn document_view(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("document_toolbar").show(ui, |ui| {
            ui.label("Toolbar");
        });
        egui::Panel::left("page_navigation").show(ui, |ui| {
            ui.heading("Pages");
            ui.label(format!("{} pages", self.pages.len()));
            ui.separator();
            egui::ScrollArea::vertical().show(ui, |ui| {
                for index in 0..self.pages.len() {
                    if ui.button(format!("Page {}", index + 1)).clicked() {
                        self.scroll_to_page = Some(index);
                    };
                }
            });
        });
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::both().show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    let mut first_visible: Option<usize> = None;
                    let mut last_visible: Option<usize> = None;
                    let mut render_candidate: Option<usize> = None;

                    for (index, page) in self.pages.iter().enumerate() {
                        // Reserve space for the page
                        let (rect, response) =
                            ui.allocate_exact_size(page.display_size, egui::Sense::hover());

                        let is_visible = ui.is_rect_visible(rect);

                        if is_visible {
                            first_visible.get_or_insert(index);

                            last_visible = Some(index);

                            ui.painter().rect_filled(rect, 0.0, egui::Color32::WHITE);

                            match &page.render_state {
                                PageRenderState::Ready(texture) => {
                                    ui.painter().image(
                                        texture.id(),
                                        rect,
                                        egui::Rect::from_min_max(
                                            egui::pos2(0.0, 0.0),
                                            egui::pos2(1.0, 1.0),
                                        ),
                                        egui::Color32::WHITE,
                                    );
                                }

                                PageRenderState::Unrendered
                                    if render_candidate.is_none()
                                        && self.pending_page.is_none() =>
                                {
                                    render_candidate = Some(index);
                                }

                                _ => {}
                            }
                        }
                        ui.add_space(10.0);

                        // Existing page navigation
                        if self.scroll_to_page == Some(index) {
                            response.scroll_to_me(Some(egui::Align::TOP));
                            self.scroll_to_page = None;
                        }
                    }

                    if let (Some(first), Some(last)) = (first_visible, last_visible) {
                        let keep_start = first.saturating_sub(2);
                        let keep_end = last.saturating_add(2);

                        self.evict_unused_textures(keep_start, keep_end);

                        if self.pending_page.is_none() {
                            let candidate = render_candidate.or_else(|| {
                                let neighbours = [first.checked_sub(1), last.checked_add(1)];

                                neighbours.into_iter().flatten().find(|&index| {
                                    index < self.pages.len()
                                        && matches!(
                                            &self.pages[index].render_state,
                                            PageRenderState::Unrendered
                                        )
                                })
                            });

                            if let Some(index) = candidate {
                                let density = ui.ctx().pixels_per_point().min(2.0);

                                let max_side =
                                    ui.ctx().input(|input| input.max_texture_side) as i32;

                                let width = ((1000.0 * density).round() as i32).min(max_side);

                                let height = ((2000.0 * density).round() as i32).min(max_side);

                                let request = RenderRequest::Render {
                                    document_id: self.document_id,
                                    index,
                                    width,
                                    height,
                                };

                                if self.render_tx.send(request).is_ok() {
                                    self.pending_page = Some(index);
                                    println!("Requested page {}", index + 1);
                                }
                            }
                        }
                    }
                });
            });
        });
    }

    // open pdf
    fn open_pdf(&mut self, _ctx: &egui::Context) {
        let selected_file = FileDialog::new()
            .add_filter("PDF Document", &["pdf"])
            .pick_file();

        if let Some(path) = selected_file {
            self.document_id += 1;

            self.pages.clear();
            self.cached_pages.clear();
            self.pending_page = None;
            self.scroll_to_page = None;
            self.file_path = Some(path.clone());

            self.status = "Opening PDF...".to_string();

            if let Err(error) = self.render_tx.send(RenderRequest::Open {
                document_id: self.document_id,
                path,
            }) {
                self.status = format!("Renderer unavailable: {error}");
            }
        }
    }

    fn receive_render_results(&mut self, ctx: &egui::Context) {
        while let Ok(response) = self.render_rx.try_recv() {
            match response {
                RenderResult::Opened {
                    document_id,
                    result,
                } if document_id == self.document_id => match result {
                    Ok(info) => {
                        self.pages = info.into_iter().map(Page::new).collect();
                        self.status.clear();

                        if !self.pages.is_empty() {
                            self.scroll_to_page = Some(0);
                        }
                    }
                    Err(error) => {
                        self.status = error;
                    }
                },

                RenderResult::Rendered {
                    document_id,
                    index,
                    result,
                } if document_id == self.document_id => {
                    self.pending_page = None;

                    match result {
                        Ok(image) => {
                            let texture = ctx.load_texture(
                                format!("pdf_page_{index}"),
                                image,
                                egui::TextureOptions::LINEAR,
                            );

                            self.pages[index].render_state = PageRenderState::Ready(texture);
                            self.cached_pages.push(index);
                        }
                        Err(error) => {
                            self.pages[index].render_state = PageRenderState::Failed;
                            eprintln!("Rendering failed: {error}");
                        }
                    }
                }

                RenderResult::StartupFailed(error) => {
                    self.status = error;
                }

                _ => {}
            }
        }
    }

    fn evict_unused_textures(&mut self, keep_start: usize, keep_end: usize) {
        let pages = &mut self.pages;

        self.cached_pages.retain(|&index| {
            if index < keep_start || index > keep_end {
                pages[index].render_state = PageRenderState::Unrendered;
                false
            } else {
                true
            }
        });
    }
}

impl eframe::App for PdfKestrelApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Ok(event) = muda::MenuEvent::receiver().try_recv()
            && event.id().as_ref() == "open_pdf"
        {
            self.open_pdf(ctx);
        }

        self.receive_render_results(ctx);

        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if self.pages.is_empty() {
            self.welcome_view(ui);
        } else {
            self.document_view(ui);
        }
    }
}
