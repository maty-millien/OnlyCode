use gpui::Context;

use super::{DiffView, rows::folding::Key, scrolling::Target};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Start {
    First,
    Last,
    Unread,
    At(Target),
}

impl DiffView {
    pub fn change_count(&self) -> Option<usize> {
        self.content().map(|content| content.changes.len())
    }

    pub fn go_to_next_change(&mut self, cx: &mut Context<Self>) -> bool {
        cx.notify();
        match self.change_count() {
            Some(count) => self.scrolling.go_to_next_change(count),
            None => self.content.is_none(),
        }
    }

    pub fn go_to_previous_change(&mut self, cx: &mut Context<Self>) -> bool {
        cx.notify();
        match &self.content {
            Some(Ok(content)) => self.scrolling.go_to_previous_change(&content.flow),
            Some(Err(_)) => false,
            None => true,
        }
    }

    pub fn shown_line(&self) -> usize {
        match self.place() {
            Some(Start::At(Target::Place { line, .. })) => line as usize,
            _ => 0,
        }
    }

    pub fn place(&self) -> Option<Start> {
        let flow = &self.content()?.flow;
        Some(Start::At(self.scrolling.place(flow)))
    }

    pub(super) fn resolve_start(&mut self, cx: &gpui::App) {
        let Some(start) = self.start.take() else {
            return;
        };
        self.scrolling.go_to(match start {
            Start::First => Target::Change(0),
            Start::Last => Target::Change(usize::MAX),
            Start::Unread => {
                let unread = self.reviewed(cx).iter().position(|is_read| !is_read);
                Target::Change(unread.unwrap_or(0))
            }
            Start::At(target) => target,
        });
    }

    pub(super) fn reveal(&mut self, key: Key, all: bool, cx: &mut Context<Self>) {
        if all {
            self.folding.reveal_all(key);
        } else {
            self.folding.reveal_more(key);
        }
        cx.notify();
    }
}
