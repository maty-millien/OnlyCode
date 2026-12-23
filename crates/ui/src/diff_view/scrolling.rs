use gpui::{Pixels, Point, point, px};

use super::{content::Content, rows::flow::Flow, side::Side, viewport::Viewport};

const ANCHOR: f32 = 1. / 3.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    Change(usize),
    Line(Side, f32),
    Place { side: Side, line: f32, offset: f32 },
}

pub struct Scrolling {
    pub position: f32,
    pub viewport: Viewport,
    line_height: Pixels,
    change: Option<usize>,
    is_chosen: bool,
    target: Option<Target>,
    left: Pixels,
    lefts: [Pixels; 2],
}

impl Default for Scrolling {
    fn default() -> Self {
        Self {
            position: 0.,
            viewport: Viewport::default(),
            line_height: px(20.),
            change: None,
            is_chosen: false,
            target: None,
            left: Pixels::ZERO,
            lefts: [Pixels::ZERO; 2],
        }
    }
}

impl Scrolling {
    pub fn scroll(&mut self, delta: Point<Pixels>) {
        if delta.y.abs() >= delta.x.abs() {
            self.scroll_to(self.position - delta.y / self.line_height);
        }
    }

    pub fn scroll_to(&mut self, position: f32) {
        self.position = position;
        self.is_chosen = false;
    }

    pub fn go_to(&mut self, target: Target) {
        self.target = Some(target);
    }

    pub fn go_to_next_change(&mut self, count: usize) -> bool {
        let next = self.current_change().map_or(0, |change| change + 1);
        let can_move = next < count;
        if can_move {
            self.go_to(Target::Change(next));
        }
        can_move
    }

    pub fn go_to_previous_change(&mut self, flow: &Flow) -> bool {
        let Some(change) = self.current_change() else {
            return false;
        };
        let start = flow.alignment.change(change).start;
        let is_past = !self.is_chosen && self.position + self.anchor() - start >= 1.;
        let previous = if is_past {
            Some(change)
        } else {
            change.checked_sub(1)
        };
        if let Some(previous) = previous {
            self.go_to(Target::Change(previous));
        }
        previous.is_some()
    }

    pub fn current(&self) -> usize {
        self.current_change().unwrap_or(0)
    }

    pub fn chosen(&self) -> Option<usize> {
        self.change.filter(|_| self.is_chosen)
    }

    pub fn choose(&mut self, change: Option<usize>) {
        self.change = change;
        self.is_chosen = change.is_some();
    }

    pub fn is_visible(&self, change: usize, flow: &Flow) -> bool {
        let rows = flow.alignment.change(change);
        let end = rows.end.max(rows.start + 1.);
        self.target.is_none() && rows.start < self.position + self.height() && end > self.position
    }

    pub fn place(&self, flow: &Flow) -> Target {
        let rest = (flow.alignment.total - self.position).max(0.);
        let current = self.change.filter(|change| self.is_visible(*change, flow));
        let offset = current.map_or(self.anchor().min(rest), |change| {
            flow.alignment.change(change).start - self.position
        });
        Target::Place {
            side: flow.main_side(),
            line: flow.line_at(self.position + offset),
            offset,
        }
    }

    pub fn keep_place(&mut self, last: &Flow) {
        if self.target.is_none() {
            self.target = Some(self.place(last));
        }
    }

    pub fn apply(&mut self, content: &Content, line_height: Pixels) {
        self.line_height = line_height;
        if self.height() == 0. {
            return;
        }
        let flow = &content.flow;
        match self.target.take() {
            Some(Target::Change(change)) => {
                let change = change.min(content.changes.len().saturating_sub(1));
                self.position = flow.alignment.change(change).start - self.anchor();
                self.choose(Some(change));
            }
            Some(Target::Line(side, line)) => {
                self.position = flow.position_of(side, line) - self.anchor();
            }
            Some(Target::Place { side, line, offset }) => {
                self.position = flow.position_of(side, line) - offset;
            }
            None => {}
        }
        let last = (flow.alignment.total - self.height()).max(0.);
        self.position = self.position.clamp(0., last);
        if !self.is_chosen {
            self.change = flow.alignment.change_at(self.position + self.anchor());
        }
        self.move_panes(content);
    }

    pub fn height(&self) -> f32 {
        self.viewport.height() / self.line_height
    }

    fn move_panes(&mut self, content: &Content) {
        let tops = content.flow.alignment.tops(self.position, self.height());
        let panes = [content.old.scroll(), content.new.scroll()];
        let moved = panes.iter().zip(self.lefts).find_map(|(pane, last)| {
            let left = pane.offset().x;
            (left != last).then_some(left)
        });
        self.left = moved.unwrap_or(self.left);
        for (index, (pane, top)) in panes.iter().zip([tops.0, tops.1]).enumerate() {
            let left = self.left.max(-pane.max_offset().x).min(Pixels::ZERO);
            pane.set_offset(point(left, -self.line_height * top));
            self.lefts[index] = left;
        }
    }

    fn current_change(&self) -> Option<usize> {
        match self.target {
            Some(Target::Change(change)) => Some(change),
            _ => self.change,
        }
    }

    fn anchor(&self) -> f32 {
        self.height() * ANCHOR
    }
}
