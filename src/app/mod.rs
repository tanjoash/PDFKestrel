mod document;
mod navigation;
mod rendering;
mod ui;

use eframe::egui;
use rfd::FileDialog;

use self::document::DocumentState;
use self::navigation::NavigationState;
use self::rendering::RenderingState;

use crate::menu;

pub struct PdfKestrelApp {
    document: DocumentState,
    navigation: NavigationState,
    rendering: RenderingState,

    _menu: muda::Menu,
    status: String,
}

impl PdfKestrelApp {
    pub fn new(ctx: &egui::Context) -> Self {
        let native_menu = menu::create_menu().expect("Failed to create native menu");

        native_menu.init_for_nsapp();

        Self {
            document: DocumentState::default(),
            navigation: NavigationState::default(),
            rendering: RenderingState::new(ctx),

            _menu: native_menu,
            status: String::new(),
        }
    }

    fn open_pdf(&mut self, _ctx: &egui::Context) {
        let selected_file = FileDialog::new()
            .add_filter("PDF Document", &["pdf"])
            .pick_file();

        if let Some(path) = selected_file {
            self.document.prepare_for_open(path.clone());
            self.navigation = NavigationState::default();
            self.rendering.reset_for_document();

            self.status = "Opening PDF...".to_string();

            if let Err(error) = self
                .rendering
                .request_open(self.document.document_id(), path)
            {
                self.status = format!("Renderer unavailable: {error}");
            }
        }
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
        if self.document.pages.is_empty() {
            self.welcome_view(ui);
        } else {
            self.document_toolbar(ui);

            let thumbnail_candidate = self.page_navigation(ui);

            self.document_view(ui);

            if let Some(index) = thumbnail_candidate {
                self.rendering
                    .request_thumbnail(self.document.document_id(), index);
            }
        }
    }
}
