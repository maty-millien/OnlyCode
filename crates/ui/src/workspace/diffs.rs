use std::{io, path::Path};

use gpui::{App, AppContext, Context, ScrollStrategy};
use project::File;

use super::Workspace;
use crate::{
    diff_view::{DiffView, Start},
    file_view::FileView,
};

impl Workspace {
    pub(super) fn open_path<'a>(&'a self, cx: &'a App) -> Option<&'a Path> {
        match &self.open_diff {
            Some(diff) => Some(&diff.read(cx).path),
            None => self
                .open_files
                .active()
                .map(|view| view.file.path.as_path()),
        }
    }

    pub fn is_open(&self, path: &Path, cx: &App) -> bool {
        self.open_path(cx) == Some(path)
    }

    pub(super) fn open_file(&mut self, path: &Path, cx: &mut Context<Self>) -> io::Result<()> {
        let file = File::read(path)?;
        self.close_diff(cx);
        self.open_files.open(FileView::new(file, cx), cx);
        Ok(())
    }

    pub(super) fn close_diff(&mut self, cx: &Context<Self>) {
        self.remember_place(cx);
        self.open_diff = None;
    }

    pub fn open_diff_at_last_place(&mut self, path: &Path, cx: &mut Context<Self>) {
        let place = self.places.get(path);
        let start = place.map_or(Start::First, |(start, _)| *start);
        self.open_diff(path, start, cx);
    }

    pub fn open_diff(&mut self, path: &Path, start: Start, cx: &mut Context<Self>) {
        if self.open_diff.is_none() || !self.is_open(path, cx) {
            self.remember_place(cx);
            let review = self.review.clone();
            let diff = cx.new(|cx| DiffView::new(path.to_path_buf(), review, start, cx));
            if let Some((_, folding)) = self.places.get(path).cloned() {
                diff.update(cx, |diff, _| diff.restore_folding(folding));
            }
            cx.subscribe(&diff, Self::handle_diff_event).detach();
            self.open_diff = Some(diff);
            self.show_in_list(path, cx);
        }
        self.show_result(Ok::<_, io::Error>(()), cx);
    }

    pub fn open_shown_file(&mut self, cx: &mut Context<Self>) {
        let Some(diff) = &self.open_diff else {
            return;
        };
        let (path, line) = (diff.read(cx).path.clone(), diff.read(cx).shown_line());
        let result = self.open_file(&path, cx);
        if result.is_ok()
            && let Some(view) = self.open_files.active_mut()
        {
            view.scroll_to_line(line);
        }
        self.show_result(result, cx);
    }

    pub(super) fn refresh_diff(&self, cx: &mut Context<Self>) {
        self.update_diff(cx, DiffView::refresh);
    }

    pub(super) fn update_diff(
        &self,
        cx: &mut Context<Self>,
        update: impl FnOnce(&mut DiffView, &mut Context<DiffView>),
    ) {
        if let Some(diff) = &self.open_diff {
            diff.update(cx, update);
        }
    }

    fn remember_place(&mut self, cx: &Context<Self>) {
        let Some(diff) = self.open_diff.as_ref().map(|diff| diff.read(cx)) else {
            return;
        };
        if let Some(place) = diff.place() {
            let folding = diff.folding().clone();
            self.places.insert(diff.path.clone(), (place, folding));
        }
    }

    fn show_in_list(&self, path: &Path, cx: &Context<Self>) {
        let index = self.review.read(cx).position(path);
        if let Some(index) = index {
            self.changes_scroll
                .scroll_to_item(index, ScrollStrategy::Nearest);
        }
    }
}
