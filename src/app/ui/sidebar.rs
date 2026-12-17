use crate::app::PdfKestrelApp;
use crate::app::document::{Page, PageRenderState};
use eframe::egui;

const THUMBNAIL_CACHE_MARGIN: usize = 12;

impl PdfKestrelApp {
    pub(in crate::app) fn page_navigation(&mut self, ui: &mut egui::Ui) -> Option<usize> {
        let mut thumbnail_candidate: Option<usize> = None;

        egui::Panel::left("page_navigation")
            .resizable(true)
            .default_size(180.0)
            .min_size(100.0)
            .max_size(320.0)
            .show(ui, |ui| {
                ui.heading("Pages");
                ui.label(format!("{} pages", self.document.pages.len()));
                ui.separator();

                let row_height: f32 = ui.available_width() * 1.4 + 24.0;
                let total_rows: usize = self.document.pages.len();

                let row_stride = row_height + ui.spacing().item_spacing.y;

                let mut scroll_area = egui::ScrollArea::vertical();

                if let Some(offset) = self.navigation.resolve_sidebar_offset(row_stride) {
                    scroll_area = scroll_area.vertical_scroll_offset(offset);
                };

                let output = scroll_area.show_rows(ui, row_height, total_rows, |ui, row_range| {
                    let keep_start = row_range.start.saturating_sub(THUMBNAIL_CACHE_MARGIN);

                    let keep_end = row_range
                        .end
                        .saturating_add(THUMBNAIL_CACHE_MARGIN)
                        .min(total_rows);

                    self.rendering
                        .evict_unused_thumbnails(&mut self.document.pages, keep_start..keep_end);

                    for index in row_range {
                        let selected: bool = self.navigation.active_page() == Some(index);

                        let response = Self::thumbnail_row(
                            ui,
                            &self.document.pages[index],
                            index,
                            row_height,
                            selected,
                        );

                        if response.clicked() {
                            self.navigation.navigate_to_page(index);
                            ui.ctx().request_repaint();
                        }

                        if thumbnail_candidate.is_none()
                            && ui.is_rect_visible(response.rect)
                            && matches!(
                                &self.document.pages[index].thumbnail_state,
                                PageRenderState::Unrendered
                            )
                        {
                            thumbnail_candidate = Some(index);
                        }
                    }
                });

                self.navigation
                    .record_sidebar_layout(row_stride, output.state.clamped_offset().y);
            });

        thumbnail_candidate
    }

    fn thumbnail_row(
        ui: &mut egui::Ui,
        page: &Page,
        index: usize,
        row_height: f32,
        selected: bool,
    ) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), row_height),
            egui::Sense::click(),
        );

        if selected {
            ui.painter()
                .rect_filled(rect, 4.0, ui.visuals().selection.bg_fill);
        }

        let mut preview_bounds = rect.shrink(6.0);
        preview_bounds.max.y -= 20.0;

        let scale = (preview_bounds.width() / page.display_size.x)
            .min(preview_bounds.height() / page.display_size.y);

        let thumbnail_size = page.display_size * scale;

        let thumbnail_rect = egui::Rect::from_center_size(preview_bounds.center(), thumbnail_size);

        ui.painter()
            .rect_filled(thumbnail_rect, 0.0, egui::Color32::WHITE);

        let texture = match (&page.thumbnail_state, &page.render_state) {
            (PageRenderState::Ready(texture), _) => Some(texture),
            (_, PageRenderState::Ready(texture)) => Some(texture),
            _ => None,
        };

        if let Some(texture) = texture {
            ui.painter().image(
                texture.id(),
                thumbnail_rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        }
        ui.painter().text(
            egui::pos2(rect.center().x, rect.bottom() - 6.0),
            egui::Align2::CENTER_BOTTOM,
            format!("{}", index + 1),
            egui::FontId::proportional(14.0),
            ui.visuals().text_color(),
        );

        response
    }
}
