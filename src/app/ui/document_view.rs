use eframe::egui;

use crate::app::PdfKestrelApp;
use crate::app::document::PageRenderState;

impl PdfKestrelApp {
    pub(in crate::app) fn document_view(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default().show(ui, |ui| {
            let mut scroll_area = egui::ScrollArea::both();

            let requested_page = self.navigation.take_page_request();

            if let Some(index) = requested_page
                && let Some(requested) = self.document.pages.get(index)
            {
                scroll_area = scroll_area.vertical_scroll_offset(requested.top);
            }

            scroll_area.show_viewport(ui, |ui, _viewport| {
                let mut first_visible: Option<usize> = None;
                let mut last_visible: Option<usize> = None;
                let mut render_candidate: Option<usize> = None;
                let mut page_at_center: Option<usize> = None;

                let canvas_width = self.document.document_size().x.max(ui.available_width());
                let (canvas_rect, _) = ui.allocate_exact_size(
                    egui::vec2(canvas_width, self.document.document_size().y),
                    egui::Sense::hover(),
                );

                let viewport_top = ui.clip_rect().min.y - canvas_rect.min.y;
                let viewport_bottom = ui.clip_rect().max.y - canvas_rect.min.y;
                let viewport_center = (viewport_top + viewport_bottom) / 2.0;

                let document_moved = self.navigation.update_scroll_state(viewport_top);

                let visible_range = self
                    .document
                    .visible_page_range(viewport_top, viewport_bottom);

                let start = visible_range.start;

                for (relative_index, page) in self.document.pages[visible_range].iter().enumerate()
                {
                    let index = start + relative_index;

                    let x = canvas_rect.min.x + (canvas_rect.width() - page.display_size.x) / 2.0;

                    let y = canvas_rect.min.y + page.top;

                    let rect = egui::Rect::from_min_size(egui::pos2(x, y), page.display_size);

                    let is_visible = ui.is_rect_visible(rect);

                    if is_visible {
                        first_visible.get_or_insert(index);

                        last_visible = Some(index);

                        if page.top <= viewport_center && viewport_center < page.bottom() {
                            page_at_center = Some(index);
                        }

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
                                    && !self.rendering.is_render_pending() =>
                            {
                                render_candidate = Some(index);
                            }

                            _ => {}
                        }
                    }
                }

                self.navigation.update_active_page_from_scroll(
                    document_moved,
                    requested_page.is_some(),
                    page_at_center,
                    first_visible,
                    ui.ctx(),
                );

                self.navigation.update_sidebar_sync(
                    ui.ctx(),
                    document_moved,
                    requested_page.is_some(),
                );

                self.rendering.schedule_document_render(
                    &mut self.document,
                    self.navigation.scroll_direction(),
                    first_visible,
                    last_visible,
                    render_candidate,
                    ui.ctx(),
                );
            });
        });
    }
}
