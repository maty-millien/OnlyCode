use std::sync::Arc;

use gpui::{App, Pixels, SharedString};
use project::{FileDiff, HiddenDifference};

use super::{
    pane::Pane,
    rows::flow::{Flow, Source},
    rows::folding::Folding,
    rows::wrapping::Wrapper,
    side::Side,
};
use crate::{code::Metrics, settings};

#[derive(Clone, Copy, PartialEq)]
struct FlowKey {
    width: Option<Pixels>,
    metrics: Metrics,
    folding: Option<usize>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Columns {
    Both,
    Only(Side),
}

pub struct Content {
    pub diff: Arc<FileDiff>,
    pub old: Pane,
    pub new: Pane,
    pub changes: Vec<u64>,
    pub flow: Flow,
    pub has_file: bool,
    key: Option<FlowKey>,
}

impl Content {
    pub fn new(diff: FileDiff, old: Pane, new: Pane) -> Self {
        Self {
            has_file: diff.path.exists(),
            changes: diff.change_ids(),
            diff: Arc::new(diff),
            old,
            new,
            flow: Flow::default(),
            key: None,
        }
    }

    pub fn pane(&self, side: Side) -> &Pane {
        match side {
            Side::Old => &self.old,
            Side::New => &self.new,
        }
    }

    pub fn columns(&self) -> Columns {
        if self.old.lines.is_empty() {
            Columns::Only(Side::New)
        } else if self.new.lines.is_empty() {
            Columns::Only(Side::Old)
        } else {
            Columns::Both
        }
    }

    pub fn can_revert(&self) -> bool {
        !self.diff.is_new
    }

    pub fn message(&self) -> Option<SharedString> {
        let message = match self.diff.hidden_difference {
            Some(HiddenDifference::LineEndings) => "Only the line endings changed",
            Some(HiddenDifference::Whitespace) => "Only whitespace changed",
            None if self.diff.is_new => "New empty file",
            None => "No changes since the last commit",
        };
        self.changes.is_empty().then(|| message.into())
    }

    pub fn update_flow(&mut self, width: Pixels, folding: &Folding, cx: &App) -> Option<Flow> {
        let settings = settings::get(cx);
        let metrics = Metrics::read(cx);
        let key = FlowKey {
            width: settings.wraps_lines.then_some(width),
            metrics,
            folding: settings.folds_lines.then_some(folding.revision),
        };
        if self.key == Some(key) {
            return None;
        }
        let source = Source {
            old: &self.old.lines,
            new: &self.new.lines,
            hunks: &self.diff.hunks,
            changes: &self.changes,
        };
        let wrapper = Wrapper::new(key.width, metrics, cx);
        let flow = Flow::new(source, settings.folds_lines.then_some(folding), wrapper);
        let is_first = self.key.replace(key).is_none();
        let last = std::mem::replace(&mut self.flow, flow);
        (!is_first).then_some(last)
    }
}
