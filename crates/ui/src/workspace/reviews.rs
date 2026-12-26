use std::path::Path;

use gpui::{Context, Entity};

use super::{Workspace, notices::NoticeKind};
use crate::{
    diff_view::{DiffView, Event, Start},
    review::Review,
};

impl Workspace {
    pub(super) fn watch_review(review: &Entity<Review>, cx: &mut Context<Self>) {
        cx.observe(review, |_, _, cx| cx.notify()).detach();
    }

    pub fn toggle_file_reviewed(&mut self, path: &Path, cx: &mut Context<Self>) {
        self.review.update(cx, |review, cx| {
            review.toggle_file(path, cx);
        });
    }

    pub fn go_to_next_change(&mut self, cx: &mut Context<Self>) {
        self.go_to_change(1, DiffView::go_to_next_change, cx);
    }

    pub fn go_to_previous_change(&mut self, cx: &mut Context<Self>) {
        self.go_to_change(-1, DiffView::go_to_previous_change, cx);
    }

    pub(super) fn go_to_file(&mut self, step: isize, cx: &mut Context<Self>) {
        if let Some(path) = self.neighbor(step, cx) {
            self.open_diff_at_last_place(&path, cx);
        }
    }

    pub(super) fn toggle_reviewed(&mut self, cx: &mut Context<Self>) {
        let Some(diff) = self.open_diff.clone() else {
            return;
        };
        let path = diff.read(cx).path.clone();
        self.hide_notice(cx);
        let is_file_done = diff.update(cx, |diff, cx| diff.toggle_current(cx));
        let next = self.review.read(cx).next_unreviewed(&path);
        if let Some(path) = next.filter(|_| is_file_done).map(|file| file.path.clone()) {
            self.open_diff(&path, Start::Unread, cx);
        }
    }

    pub(super) fn handle_diff_event(
        &mut self,
        _: Entity<DiffView>,
        event: &Event,
        cx: &mut Context<Self>,
    ) {
        match event {
            Event::OpenFile => self.open_shown_file(cx),
            Event::Revert(diff, index) => Self::revert(diff.clone(), *index, cx),
        }
    }

    fn go_to_change(
        &mut self,
        step: isize,
        go: fn(&mut DiffView, &mut Context<DiffView>) -> bool,
        cx: &mut Context<Self>,
    ) {
        let Some(diff) = self.open_diff.clone() else {
            return;
        };
        let notice = NoticeKind::LeaveFile(step);
        let is_confirmed = self.shows_notice(notice);
        self.hide_notice(cx);
        if diff.update(cx, go) {
            return;
        }
        match self.neighbor(step, cx) {
            Some(path) if is_confirmed => {
                let start = if step > 0 { Start::First } else { Start::Last };
                self.open_diff(&path, start, cx);
            }
            neighbor => {
                let text = self.describe_end(step, neighbor.is_some(), cx);
                self.show_notice(text, notice, cx);
            }
        }
    }

    fn describe_end(&self, step: isize, has_neighbor: bool, cx: &Context<Self>) -> String {
        let (reviewed, count) = self.review.read(cx).progress();
        match (has_neighbor, step > 0) {
            (true, true) => "Press again to go to the next file".into(),
            (true, false) => "Press again to go to the previous file".into(),
            (false, false) => "First change".into(),
            (false, true) if reviewed == count => "Last change. Everything is reviewed".into(),
            (false, true) => format!("Last change. {} still unread", count - reviewed),
        }
    }

    fn neighbor(&self, step: isize, cx: &Context<Self>) -> Option<std::path::PathBuf> {
        let path = self.open_path(cx)?;
        let file = self.review.read(cx).neighbor(path, step)?;
        Some(file.path.clone())
    }
}
