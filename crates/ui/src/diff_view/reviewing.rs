use gpui::Context;

use super::{DiffView, scrolling::Target};

impl DiffView {
    pub fn progress(&self, cx: &gpui::App) -> Option<(usize, usize)> {
        let count = self.content()?.changes.len();
        let reviewed = self.reviewed(cx).iter().filter(|it| **it).count();
        (count > 0).then_some((reviewed, count))
    }

    pub fn toggle_current(&mut self, cx: &mut Context<Self>) -> bool {
        if self.content.is_none() {
            return false;
        }
        let count = self.change_count().unwrap_or(0);
        let Some(last) = count.checked_sub(1) else {
            let path = self.path.clone();
            return self
                .review
                .update(cx, |review, cx| review.toggle_file(&path, cx));
        };
        let current = self.scrolling.current().min(last);
        if !self.show_current(cx) {
            return false;
        }
        if !self.toggle(current, cx) {
            return false;
        }
        let reviewed = self.reviewed(cx);
        let mut others = (current..count).chain(0..current);
        let next = others.find(|index| !reviewed[*index]);
        if let Some(next) = next {
            self.scrolling.go_to(Target::Change(next));
        }
        next.is_none()
    }

    pub(super) fn show_current(&mut self, cx: &mut Context<Self>) -> bool {
        let current = self.scrolling.current();
        let content = self.content();
        let is_visible = content.is_some_and(|it| self.scrolling.is_visible(current, &it.flow));
        if !is_visible {
            self.scrolling.go_to(Target::Change(current));
            cx.notify();
        }
        is_visible
    }

    pub(super) fn toggle(&mut self, index: usize, cx: &mut Context<Self>) -> bool {
        let content = self.content();
        let Some(change) = content.and_then(|content| content.changes.get(index).copied()) else {
            return false;
        };
        self.scrolling.choose(Some(index));
        cx.notify();
        let path = self.path.clone();
        self.review
            .update(cx, |review, cx| review.toggle(&path, change, cx))
    }

    pub(super) fn reviewed(&self, cx: &gpui::App) -> Vec<bool> {
        let review = self.review.read(cx);
        let changes = self.content().into_iter().flat_map(|it| &it.changes);
        changes
            .map(|change| review.is_reviewed(&self.path, *change))
            .collect()
    }
}
