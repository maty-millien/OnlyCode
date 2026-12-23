use std::mem;

use gpui::{App, Pixels, ScrollStrategy, point};

use super::{FileView, Layout, NUMBER_GAP, SIDE_PADDING};
use crate::{
    code::Metrics,
    diff_view::rows::{Rows, wrapping::Wrapper},
    settings,
};

impl FileView {
    pub fn reload(&mut self, view: Self, cx: &App) {
        let rows = self.layout.map(|layout| view.wrap_lines(layout, cx));
        *self = Self {
            scroll: self.scroll.clone(),
            viewport: mem::take(&mut self.viewport),
            layout: self.layout,
            rows: rows.unwrap_or_default(),
            ..view
        };
    }

    pub fn scroll_to_line(&mut self, line: usize) {
        self.target_line = Some(line);
    }

    pub fn arrange(&mut self, cx: &App) {
        if self.viewport.width() == Pixels::ZERO {
            return;
        }
        let metrics = Metrics::read(cx);
        let wraps_lines = settings::get(cx).wraps_lines;
        let width = wraps_lines.then(|| self.text_width(metrics));
        let layout = Layout { width, metrics };
        if self.layout != Some(layout) {
            let top_line = self.top_line();
            self.rows = self.wrap_lines(layout, cx);
            self.layout = Some(layout);
            self.restore_top_line(top_line, layout);
        }
        if let Some(line) = self.target_line.take() {
            let row = self.rows.row_of(line as f32) as usize;
            self.scroll.scroll_to_item(row, ScrollStrategy::Center);
        }
    }

    fn text_width(&self, metrics: Metrics) -> Pixels {
        let number_width = metrics.number_width(self.file.lines.len());
        (self.viewport.width() - SIDE_PADDING * 2. - number_width - NUMBER_GAP).floor()
    }

    fn wrap_lines(&self, layout: Layout, cx: &App) -> Rows {
        let mut wrapper = Wrapper::new(layout.width, layout.metrics, cx);
        let mut rows = Rows::default();
        for (index, line) in self.file.lines.iter().enumerate() {
            let pieces = wrapper.wrap(line);
            let count = pieces.len();
            rows.push_line(index, pieces, count);
        }
        rows
    }

    fn top_line(&self) -> f32 {
        let top = -self.scroll.0.borrow().base_handle.offset().y;
        let height = self.layout.map(|layout| layout.metrics.line_height);
        height.map_or(0., |height| self.rows.line_at(top / height))
    }

    fn restore_top_line(&self, line: f32, layout: Layout) {
        let handle = &self.scroll.0.borrow().base_handle;
        let top = layout.metrics.line_height * self.rows.row_of(line);
        let left = layout.width.map_or(handle.offset().x, |_| Pixels::ZERO);
        handle.set_offset(point(left, -top));
    }
}
