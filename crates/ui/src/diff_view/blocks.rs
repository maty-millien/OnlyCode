use std::{ops::Range, rc::Rc};

use gpui::{
    App, Bounds, ContentMask, Hsla, IntoElement, PathBuilder, Pixels, ScrollHandle, SharedString,
    Styled, TextAlign, Window, canvas, fill, point, px,
};
use project::Hunk;

use super::Content;
use crate::{
    code::{self, FONT_SIZE, LINE_HEIGHT},
    theme,
};

const CONNECTOR_WIDTH: Pixels = px(24.);
const NUMBER_PADDING: Pixels = px(8.);
const EMPTY_HEIGHT: Pixels = px(2.);
const CURVE: f32 = 0.3;

struct Column {
    scroll: ScrollHandle,
    line_count: usize,
    number_width: Pixels,
    lines: fn(&Hunk) -> &Range<usize>,
}

pub struct Blocks {
    hunks: Rc<[Hunk]>,
    old: Column,
    new: Column,
}

struct Edge {
    x: Pixels,
    top: Pixels,
    bottom: Pixels,
}

impl Column {
    fn width(&self) -> Pixels {
        self.number_width + NUMBER_PADDING * 2.
    }

    fn y(&self, line: usize) -> Pixels {
        self.scroll.bounds().top() + self.scroll.offset().y + LINE_HEIGHT * line as f32
    }

    fn edge(&self, hunk: &Hunk, x: Pixels) -> Edge {
        let lines = (self.lines)(hunk);
        let (top, bottom) = (self.y(lines.start), self.y(lines.end));
        Edge {
            x,
            top,
            bottom: bottom.max(top + EMPTY_HEIGHT),
        }
    }

    fn visible_lines(&self) -> Range<usize> {
        let first = -self.scroll.offset().y / LINE_HEIGHT;
        let last = first + self.scroll.bounds().size.height / LINE_HEIGHT;
        first.max(0.) as usize..(last.ceil() as usize).min(self.line_count)
    }
}

impl Blocks {
    pub fn new(content: &Content) -> Self {
        let column = |pane: &super::Pane, lines| Column {
            scroll: pane.scroll(),
            line_count: pane.lines.len(),
            number_width: code::number_width(pane.lines.len()),
            lines,
        };
        Self {
            hunks: content.hunks.clone(),
            old: column(&content.old, |hunk| &hunk.old.lines),
            new: column(&content.new, |hunk| &hunk.new.lines),
        }
    }

    pub fn gutter_width(&self) -> Pixels {
        self.old.width() + CONNECTOR_WIDTH + self.new.width()
    }

    pub fn render(self) -> impl IntoElement {
        let paint = move |bounds, _, window: &mut Window, cx: &mut App| {
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                for hunk in self.hunks.iter() {
                    self.paint_hunk(hunk, bounds, window);
                }
                self.paint_numbers(&self.old, self.old.scroll.bounds().right(), window, cx);
                let left = self.new.scroll.bounds().left() - self.new.width();
                self.paint_numbers(&self.new, left, window, cx);
            });
        };
        canvas(|_, _, _| {}, paint).absolute().size_full()
    }

    fn paint_hunk(&self, hunk: &Hunk, bounds: Bounds<Pixels>, window: &mut Window) {
        let (old_pane, new_pane) = (self.old.scroll.bounds(), self.new.scroll.bounds());
        let old = self.old.edge(hunk, old_pane.right() + self.old.width());
        let new = self.new.edge(hunk, new_pane.left() - self.new.width());
        if old.bottom.max(new.bottom) < bounds.top() || old.top.min(new.top) > bounds.bottom() {
            return;
        }
        let strong = theme::change(hunk.kind()).into();
        let pale = |lines: &Range<usize>| {
            if lines.is_empty() {
                strong
            } else {
                theme::pale_change(hunk.kind()).into()
            }
        };
        paint_row(
            old_pane.left()..old_pane.right(),
            &old,
            pale(&hunk.old.lines),
            window,
        );
        paint_row(old_pane.right()..old.x, &old, strong, window);
        paint_row(new.x..new_pane.left(), &new, strong, window);
        paint_row(
            new_pane.left()..new_pane.right(),
            &new,
            pale(&hunk.new.lines),
            window,
        );
        paint_connector(&old, &new, strong, window);
    }

    fn paint_numbers(&self, column: &Column, left: Pixels, window: &mut Window, cx: &mut App) {
        for line in column.visible_lines() {
            let color = if self.is_changed(column, line) {
                theme::line_number_on_change()
            } else {
                theme::line_number()
            };
            let text = SharedString::from((line + 1).to_string());
            let mut run = window.text_style().to_run(text.len());
            run.color = color.into();
            let text_system = window.text_system().clone();
            let number = text_system.shape_line(text, FONT_SIZE, &[run], None);
            let x = left + NUMBER_PADDING + column.number_width - number.width;
            let origin = point(x, column.y(line));
            number
                .paint(origin, LINE_HEIGHT, TextAlign::Left, None, window, cx)
                .ok();
        }
    }

    fn is_changed(&self, column: &Column, line: usize) -> bool {
        let lines = column.lines;
        let index = self.hunks.partition_point(|hunk| lines(hunk).end <= line);
        let hunk = self.hunks.get(index);
        hunk.is_some_and(|hunk| lines(hunk).contains(&line))
    }
}

fn paint_row(x: Range<Pixels>, edge: &Edge, color: Hsla, window: &mut Window) {
    let bounds = Bounds::from_corners(point(x.start, edge.top), point(x.end, edge.bottom));
    window.paint_quad(fill(bounds, color));
}

fn paint_connector(old: &Edge, new: &Edge, color: Hsla, window: &mut Window) {
    let bend = (new.x - old.x) * CURVE;
    let (left, right) = (old.x + bend, new.x - bend);
    let mut shape = PathBuilder::fill();
    shape.move_to(point(old.x, old.top));
    shape.cubic_bezier_to(
        point(new.x, new.top),
        point(left, old.top),
        point(right, new.top),
    );
    shape.line_to(point(new.x, new.bottom));
    shape.cubic_bezier_to(
        point(old.x, old.bottom),
        point(right, new.bottom),
        point(left, old.bottom),
    );
    shape.close();
    let mut line = PathBuilder::stroke(px(1.));
    let middle = |edge: &Edge| (edge.top + edge.bottom) / 2.;
    line.move_to(point(old.x, middle(old)));
    line.cubic_bezier_to(
        point(new.x, middle(new)),
        point(left, middle(old)),
        point(right, middle(new)),
    );
    for path in [shape.build(), line.build()].into_iter().flatten() {
        window.paint_path(path, color);
    }
}
