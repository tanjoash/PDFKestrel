use eframe::egui;
use std::time::{Duration, Instant};

const SCROLL_SETTLE_DELAY: Duration = Duration::from_millis(150);

#[derive(Default, Clone, Copy)]
pub(super) enum ScrollDirection {
    Up,
    #[default]
    Down,
}

#[derive(Default)]
pub(super) struct NavigationState {
    scroll_to_page: Option<usize>,
    active_page: Option<usize>,
    previous_scroll_offset: Option<f32>,
    scroll_direction: ScrollDirection,
    scroll_to_thumbnail: Option<usize>,
    previous_sidebar_layout: Option<(f32, f32)>,
    last_document_scroll: Option<Instant>,
}

impl NavigationState {
    pub(super) fn scroll_direction(&self) -> ScrollDirection {
        self.scroll_direction
    }

    pub(super) fn active_page(&self) -> Option<usize> {
        self.active_page
    }

    pub(super) fn take_page_request(&mut self) -> Option<usize> {
        self.scroll_to_page.take()
    }

    fn take_thumbnail_request(&mut self) -> Option<usize> {
        self.scroll_to_thumbnail.take()
    }

    pub(super) fn navigate_to_page(&mut self, index: usize) {
        self.scroll_to_page = Some(index);
        self.active_page = Some(index);
    }

    pub(super) fn navigate_to_document_start(&mut self) {
        self.navigate_to_page(0);
        self.scroll_to_thumbnail = Some(0);
    }

    pub(super) fn resolve_sidebar_offset(&mut self, row_stride: f32) -> Option<f32> {
        if let Some(index) = self.take_thumbnail_request() {
            return Some(index as f32 * row_stride);
        }

        if let Some((old_stride, old_offset)) = self.previous_sidebar_layout {
            if old_stride != row_stride {
                let row_position = old_offset / old_stride;
                let new_offset = row_position * row_stride;

                return Some(new_offset);
            }
        }

        None
    }

    pub(super) fn record_sidebar_layout(&mut self, row_stride: f32, offset: f32) {
        self.previous_sidebar_layout = Some((row_stride, offset));
    }

    pub(super) fn update_scroll_state(&mut self, viewport_top: f32) -> bool {
        if let Some(previous) = self.previous_scroll_offset {
            if viewport_top > previous {
                self.scroll_direction = ScrollDirection::Down;
            } else if viewport_top < previous {
                self.scroll_direction = ScrollDirection::Up;
            }
        }

        let document_moved = self
            .previous_scroll_offset
            .is_some_and(|previous| previous != viewport_top);

        self.previous_scroll_offset = Some(viewport_top);

        document_moved
    }

    pub(super) fn update_active_page_from_scroll(
        &mut self,
        document_moved: bool,
        navigation_requested: bool,
        page_at_center: Option<usize>,
        first_visible: Option<usize>,
        ctx: &egui::Context,
    ) {
        if document_moved && !navigation_requested {
            let current_page = page_at_center.or(first_visible);

            if let Some(index) = current_page {
                if self.active_page != Some(index) {
                    self.active_page = Some(index);
                    ctx.request_repaint();
                }
            }
        }
    }

    pub(super) fn update_sidebar_sync(
        &mut self,
        ctx: &egui::Context,
        document_moved: bool,
        navigation_requested: bool,
    ) {
        if navigation_requested {
            self.last_document_scroll = None;
            return;
        }

        if document_moved {
            self.last_document_scroll = Some(Instant::now());
        }

        if let Some(last_scroll) = self.last_document_scroll {
            let elapsed = last_scroll.elapsed();

            if elapsed >= SCROLL_SETTLE_DELAY {
                self.scroll_to_thumbnail = self.active_page;
                self.last_document_scroll = None;

                ctx.request_repaint();
            } else {
                ctx.request_repaint_after(SCROLL_SETTLE_DELAY - elapsed);
            }
        }
    }
}
