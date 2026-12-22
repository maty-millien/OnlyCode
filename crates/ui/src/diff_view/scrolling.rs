use std::{cell::Cell, rc::Rc};

use gpui::{IntoElement, Pixels, Point, Styled, canvas, point};

use super::{Content, alignment::Alignment};
use crate::code::LINE_HEIGHT;

const ANCHOR: f32 = 1. / 3.;

pub struct Scrolling {
    position: f32,
    height: Rc<Cell<Pixels>>,
    change: Option<usize>,
    target: Option<usize>,
}

impl Default for Scrolling {
    fn default() -> Self {
        Self {
            position: 0.,
            height: Rc::default(),
            change: None,
            target: Some(0),
        }
    }
}

impl Scrolling {
    pub fn scroll(&mut self, delta: Point<Pixels>) {
        if delta.y.abs() >= delta.x.abs() {
            self.position -= delta.y / LINE_HEIGHT;
            self.change = None;
        }
    }

    pub fn go_to_next_change(&mut self, count: Option<usize>) {
        let next = self.change.map_or(0, |change| change + 1);
        self.target = count
            .and_then(|count| count.checked_sub(1))
            .map(|last| next.min(last));
    }

    pub fn go_to_previous_change(&mut self) {
        self.target = Some(self.change.map_or(0, |change| change.saturating_sub(1)));
    }

    pub fn keep_place(&mut self, last: &Alignment, next: &Alignment) {
        let line = last.new_line_at(self.position + self.anchor());
        self.position = next.position_of_new_line(line) - self.anchor();
    }

    pub fn apply(&mut self, content: &Content) {
        let height = self.lines();
        if height == 0. {
            return;
        }
        let alignment = &content.alignment;
        if let Some(target) = self.target.take() {
            self.position = alignment.start_of_change(target) - self.anchor();
            self.change = Some(target);
        }
        self.position = self.position.clamp(0., (alignment.total - height).max(0.));
        if self.change.is_none() {
            self.change = alignment.change_at(self.position + self.anchor());
        }
        let (old, new) = alignment.tops(self.position, height);
        for (pane, top) in [(&content.old, old), (&content.new, new)] {
            let scroll = pane.scroll();
            scroll.set_offset(point(scroll.offset().x, -LINE_HEIGHT * top));
        }
    }

    pub fn measure(&self) -> impl IntoElement + use<> {
        let height = self.height.clone();
        let measure = canvas(
            move |bounds, window, _| {
                if height.replace(bounds.size.height) != bounds.size.height {
                    window.on_next_frame(|window, _| window.refresh());
                }
            },
            |_, _, _, _| {},
        );
        measure.absolute().size_full()
    }

    fn lines(&self) -> f32 {
        self.height.get() / LINE_HEIGHT
    }

    fn anchor(&self) -> f32 {
        self.lines() * ANCHOR
    }
}
