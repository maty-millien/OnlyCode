use std::rc::Rc;

use gpui::{App, Bounds, ContentMask, Hsla, IntoElement, Pixels, Styled, Window, canvas};

use super::{
    column::Column,
    gutter::CHECK_WIDTH,
    shapes::{Edge, paint_connector, paint_row},
};
use crate::diff_view::{
    content::{Columns, Content},
    rows::RowHunk,
    side::Side,
};
use crate::{code::Metrics, theme};

pub struct Blocks {
    hunks: Rc<[RowHunk]>,
    reviewed: Rc<[bool]>,
    columns: Columns,
    old: Column,
    new: Column,
}

impl Blocks {
    pub fn new(content: &Content, reviewed: Rc<[bool]>, metrics: Metrics) -> Self {
        Self {
            hunks: content.flow.hunks.clone(),
            reviewed,
            columns: content.columns(),
            old: Column::new(content, Side::Old, metrics),
            new: Column::new(content, Side::New, metrics),
        }
    }

    pub fn render(self) -> impl IntoElement {
        let paint = move |bounds, _, window: &mut Window, cx: &mut App| {
            window.with_content_mask(Some(ContentMask { bounds }), |window| {
                self.paint_folds(window);
                for (hunk, is_reviewed) in self.hunks.iter().zip(self.reviewed.iter()) {
                    self.paint_hunk(hunk, *is_reviewed, bounds, window);
                }
                self.paint_all_numbers(window, cx);
            });
        };
        canvas(|_, _, _| {}, paint).absolute().size_full()
    }

    fn paint_folds(&self, window: &mut Window) {
        let numbers = |column: &Column| match self.columns {
            Columns::Both => column.width(),
            Columns::Only(_) => Pixels::ZERO,
        };
        if self.columns != Columns::Only(Side::New) {
            let pane = self.old.scroll.bounds();
            let right = pane.right() + numbers(&self.old);
            self.old.paint_folds(pane.left()..right, window);
        }
        if self.columns != Columns::Only(Side::Old) {
            let pane = self.new.scroll.bounds();
            let left = pane.left() - numbers(&self.new);
            self.new.paint_folds(left..pane.right(), window);
        }
    }

    fn paint_all_numbers(&self, window: &mut Window, cx: &mut App) {
        let old_left = match self.columns {
            Columns::Both => self.old.scroll.bounds().right(),
            Columns::Only(_) => self.old.scroll.bounds().left() - self.old.width(),
        };
        if self.columns != Columns::Only(Side::New) {
            self.old.paint_numbers(&self.hunks, old_left, window, cx);
        }
        if self.columns != Columns::Only(Side::Old) {
            let left = self.new.scroll.bounds().left() - self.new.width();
            self.new.paint_numbers(&self.hunks, left, window, cx);
        }
    }

    fn paint_hunk(
        &self,
        hunk: &RowHunk,
        is_reviewed: bool,
        bounds: Bounds<Pixels>,
        window: &mut Window,
    ) {
        let strong = theme::change(hunk.kind, is_reviewed).into();
        let pale = theme::pale_change(hunk.kind, is_reviewed).into();
        let paint_pane = |column: &Column, edge: &Edge, window: &mut Window| {
            let is_empty = (column.lines)(hunk).is_empty();
            let color: Hsla = if is_empty { strong } else { pale };
            let pane = column.scroll.bounds();
            paint_row(pane.left()..pane.right(), edge, color, window);
        };
        if let Columns::Only(side) = self.columns {
            let column = match side {
                Side::Old => &self.old,
                Side::New => &self.new,
            };
            let edge = column.edge(hunk, bounds.left());
            paint_pane(column, &edge, window);
            paint_row(edge.x..column.scroll.bounds().left(), &edge, strong, window);
            return;
        }
        let (old_pane, new_pane) = (self.old.scroll.bounds(), self.new.scroll.bounds());
        let old = self.old.edge(hunk, old_pane.right() + self.old.width());
        let new_left = new_pane.left() - self.new.width() - CHECK_WIDTH;
        let new = self.new.edge(hunk, new_left);
        paint_pane(&self.old, &old, window);
        paint_row(old_pane.right()..old.x, &old, strong, window);
        paint_row(new.x..new_pane.left(), &new, strong, window);
        paint_pane(&self.new, &new, window);
        paint_connector(&old, &new, strong, window);
    }
}
