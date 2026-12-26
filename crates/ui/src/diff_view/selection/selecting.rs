use gpui::{
    ClipboardItem, Context, MouseDownEvent, MouseMoveEvent, Pixels, Point, TextRun, Window, font,
};

use super::{Selection, TextPoint, word_at};
use crate::diff_view::{DiffView, row_list::TEXT_LEFT, rows::Row, side::Side};
use crate::{code::Metrics, tab_characters, theme};

const AUTO_SCROLL: f32 = 0.5;

#[derive(Clone, Copy, PartialEq)]
pub enum Drag {
    Overview,
    Select(Point<Pixels>),
}

impl DiffView {
    pub(in crate::diff_view) fn start_selection(
        &mut self,
        side: Side,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.menu = None;
        let Some(point) = self.point_at(side, event.position, window, cx) else {
            return;
        };
        self.drag = Some(Drag::Select(event.position));
        let last = self.selection.as_mut().filter(|it| it.side == side);
        if let Some(last) = last.filter(|_| event.modifiers.shift) {
            last.extend(point);
        } else {
            let line = self
                .content()
                .map(|it| it.pane(side).lines[point.line].as_str());
            let range = match event.click_count {
                2 => word_at(line.unwrap_or_default(), point.offset),
                count if count > 2 => 0..line.unwrap_or_default().len(),
                _ => point.offset..point.offset,
            };
            let at = |offset| TextPoint { offset, ..point };
            self.selection = Some(Selection::new(side, at(range.start)..at(range.end)));
        }
        cx.notify();
    }

    pub(in crate::diff_view) fn drag(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.pressed_button.is_none() {
            self.drag = None;
        }
        match self.drag {
            Some(Drag::Overview) => self.scroll_overview(event.position.y, cx),
            Some(Drag::Select(_)) => {
                self.drag = Some(Drag::Select(event.position));
                self.extend_selection(event.position, window, cx);
                cx.notify();
            }
            None => {}
        }
    }

    pub(in crate::diff_view) fn scroll_to_pointer(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(Drag::Select(pointer)) = self.drag else {
            return;
        };
        let top = self.scrolling.viewport.top();
        let step = if pointer.y < top {
            -AUTO_SCROLL
        } else if pointer.y > top + self.scrolling.viewport.height() {
            AUTO_SCROLL
        } else {
            return;
        };
        self.scrolling.scroll_to(self.scrolling.position + step);
        self.extend_selection(pointer, window, cx);
        window.request_animation_frame();
    }

    pub fn copy(&self, cx: &mut Context<Self>) {
        let Some((content, selection)) = self.content().zip(self.selection.as_ref()) else {
            return;
        };
        let source = selection.side.source(&content.diff);
        let ends = selection.ends();
        let lines = (ends.start.line..=ends.end.line).map(|index| {
            let line = &source[index];
            let length = content.pane(selection.side).lines[index].len();
            let range = selection.range_in(selection.side, index, length);
            let range = range.unwrap_or(0..0);
            &line
                [tab_characters::shrink(line, range.start)..tab_characters::shrink(line, range.end)]
        });
        let text = lines.collect::<Vec<_>>().join("\n");
        if !text.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        }
    }

    fn extend_selection(
        &mut self,
        pointer: Point<Pixels>,
        window: &mut Window,
        cx: &Context<Self>,
    ) {
        let Some(side) = self.selection.as_ref().map(|selection| selection.side) else {
            return;
        };
        let point = self.point_at(side, pointer, window, cx);
        if let Some((selection, point)) = self.selection.as_mut().zip(point) {
            selection.extend(point);
        }
    }

    pub(in crate::diff_view) fn point_at(
        &self,
        side: Side,
        pointer: Point<Pixels>,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<TextPoint> {
        let content = self.content()?;
        let (pane, rows) = (content.pane(side), content.flow.rows(side));
        let metrics = Metrics::read(cx);
        let origin = pane.scroll().bounds().origin + pane.scroll().offset();
        let row = ((pointer.y - origin.y) / metrics.line_height).max(0.) as usize;
        let row = row.min(rows.len().checked_sub(1)?);
        let (line, piece) = match rows.get(row)? {
            Row::Line { line, piece } => (*line, piece),
            Row::Fold(index) => {
                let fold = content.flow.folds.get(*index)?;
                let (line, offset) = (fold.lines(side).start, 0);
                return Some(TextPoint { line, offset });
            }
            Row::Filler => {
                let line = rows.line_at(row as f32) as usize;
                let offset = pane.lines[line].len();
                return Some(TextPoint { line, offset });
            }
        };
        let text = pane.lines[line][piece.range.clone()].to_owned();
        let left = origin.x + TEXT_LEFT + metrics.advance(cx) * piece.indent as f32;
        let run = TextRun {
            len: text.len(),
            font: font(theme::CODE_FONT),
            color: theme::text().into(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let system = window.text_system();
        let layout = system.layout_line(&text, metrics.font_size, &[run], None);
        let offset = piece.range.start + layout.closest_index_for_x(pointer.x - left);
        Some(TextPoint { line, offset })
    }
}
