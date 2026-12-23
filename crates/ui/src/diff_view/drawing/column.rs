use std::{ops::Range, rc::Rc};

use gpui::{App, Pixels, ScrollHandle, SharedString, TextAlign, Window, point, px};

use super::shapes::{Edge, paint_row};
use crate::diff_view::{
    content::Content,
    rows::RowHunk,
    rows::{Row, Rows},
    side::Side,
};
use crate::{code::Metrics, theme};

const NUMBER_PADDING: Pixels = px(8.);
const EMPTY_HEIGHT: Pixels = px(2.);

pub struct Column {
    pub scroll: ScrollHandle,
    pub rows: Rc<Rows>,
    number_width: Pixels,
    metrics: Metrics,
    pub lines: fn(&RowHunk) -> &Range<usize>,
}

impl Column {
    pub fn new(content: &Content, side: Side, metrics: Metrics) -> Self {
        let pane = content.pane(side);
        Self {
            scroll: pane.scroll(),
            rows: content.flow.rows(side).clone(),
            number_width: metrics.number_width(pane.lines.len()),
            metrics,
            lines: match side {
                Side::Old => |hunk| &hunk.old,
                Side::New => |hunk| &hunk.new,
            },
        }
    }

    pub fn width(&self) -> Pixels {
        self.number_width + NUMBER_PADDING * 2.
    }

    pub fn top(&self, hunk: &RowHunk) -> Pixels {
        let rows = (self.lines)(hunk);
        let shift = if rows.is_empty() { 0.5 } else { 0. };
        self.scroll.offset().y + self.metrics.line_height * (rows.start as f32 - shift)
    }

    pub fn y(&self, row: usize) -> Pixels {
        self.scroll.bounds().top() + self.scroll.offset().y + self.metrics.line_height * row as f32
    }

    pub fn edge(&self, hunk: &RowHunk, x: Pixels) -> Edge {
        let rows = (self.lines)(hunk);
        let (top, bottom) = (self.y(rows.start), self.y(rows.end));
        Edge {
            x,
            top,
            bottom: bottom.max(top + EMPTY_HEIGHT),
        }
    }

    pub fn visible_rows(&self) -> Range<usize> {
        let first = -self.scroll.offset().y / self.metrics.line_height;
        let last = first + self.scroll.bounds().size.height / self.metrics.line_height;
        first.max(0.) as usize..(last.ceil() as usize).min(self.rows.len())
    }

    fn is_changed(&self, row: usize, hunks: &[RowHunk]) -> bool {
        let index = hunks.partition_point(|hunk| (self.lines)(hunk).end <= row);
        let hunk = hunks.get(index);
        hunk.is_some_and(|hunk| (self.lines)(hunk).contains(&row))
    }

    pub fn paint_folds(&self, x: Range<Pixels>, window: &mut Window) {
        for row in self.visible_rows() {
            if let Some(Row::Fold(_)) = self.rows.get(row) {
                let edge = Edge {
                    x: x.start,
                    top: self.y(row),
                    bottom: self.y(row + 1),
                };
                paint_row(x.clone(), &edge, theme::hover().into(), window);
            }
        }
    }

    pub fn paint_numbers(
        &self,
        hunks: &[RowHunk],
        left: Pixels,
        window: &mut Window,
        cx: &mut App,
    ) {
        for row in self.visible_rows() {
            let Some(Row::Line { line, piece }) = self.rows.get(row) else {
                continue;
            };
            if piece.range.start > 0 {
                continue;
            }
            let color = if self.is_changed(row, hunks) {
                theme::line_number_on_change()
            } else {
                theme::line_number()
            };
            let text = SharedString::from((line + 1).to_string());
            let mut run = window.text_style().to_run(text.len());
            run.color = color.into();
            let text_system = window.text_system().clone();
            let number = text_system.shape_line(text, self.metrics.font_size, &[run], None);
            let x = left + NUMBER_PADDING + self.number_width - number.width;
            let (origin, height) = (point(x, self.y(row)), self.metrics.line_height);
            number
                .paint(origin, height, TextAlign::Left, None, window, cx)
                .ok();
        }
    }
}
