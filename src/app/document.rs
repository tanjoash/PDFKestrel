use crate::pdf::engine;
use eframe::egui;
use std::{ops::Range, path::PathBuf};

const PAGE_GAP: f32 = 10.0;

pub(super) enum PageRenderState {
    Unrendered,
    Ready(egui::TextureHandle),
    Failed,
}

pub(super) struct Page {
    pub(super) top: f32,
    pub(super) display_size: egui::Vec2,
    pub(super) render_state: PageRenderState,
    pub(super) thumbnail_state: PageRenderState,
}

#[derive(Default)]
pub(super) struct DocumentState {
    file_path: Option<PathBuf>,
    document_id: u64,
    pub(super) pages: Vec<Page>,
    document_size: egui::Vec2,
}

impl Page {
    fn new(info: engine::PageInfo) -> Self {
        let scale = (1000.0 / info.width).min(2000.0 / info.height);
        let size = egui::vec2(info.width * scale, info.height * scale);

        Self {
            top: 0.0,
            display_size: size,
            render_state: PageRenderState::Unrendered,
            thumbnail_state: PageRenderState::Unrendered,
        }
    }

    pub(super) fn bottom(&self) -> f32 {
        self.top + self.display_size.y
    }
}

impl DocumentState {
    pub(super) fn document_id(&self) -> u64 {
        self.document_id
    }

    pub(super) fn document_size(&self) -> egui::Vec2 {
        self.document_size
    }

    pub(super) fn prepare_for_open(&mut self, path: PathBuf) {
        self.document_id += 1;
        self.pages.clear();
        self.document_size = egui::Vec2::ZERO;
        self.file_path = Some(path);
    }

    pub(super) fn load_pages(&mut self, info: Vec<engine::PageInfo>) {
        self.pages = info.into_iter().map(Page::new).collect();
        self.rebuild_page_layout();
    }

    fn rebuild_page_layout(&mut self) {
        let mut offset: f32 = 0.0;
        let mut max_width: f32 = 0.0;

        for page in &mut self.pages {
            page.top = offset;
            offset += page.display_size.y + PAGE_GAP;

            max_width = max_width.max(page.display_size.x);
        }

        let height = self.pages.last().map_or(0.0, Page::bottom);
        self.document_size = egui::Vec2::new(max_width, height);
    }

    pub(super) fn visible_page_range(
        &self,
        viewport_top: f32,
        viewport_bottom: f32,
    ) -> Range<usize> {
        if viewport_top >= viewport_bottom {
            return 0..0;
        }
        let first = self
            .pages
            .partition_point(|page| page.bottom() <= viewport_top);
        let end = self
            .pages
            .partition_point(|page| page.top < viewport_bottom);

        first..end
    }
}
