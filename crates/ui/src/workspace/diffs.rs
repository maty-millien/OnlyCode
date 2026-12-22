use std::{io, path::Path};

use gpui::{AppContext, Context, Entity};
use project::File;

use super::Workspace;
use crate::{diff_view::DiffView, file_view::FileView};

impl Workspace {
    pub(super) fn open_file(&mut self, path: &Path, cx: &mut Context<Self>) -> io::Result<()> {
        let file = File::read(path)?;
        let project = self.project.as_ref();
        let has_changes = project.is_some_and(|project| project.has_changes(path));
        let diff = has_changes.then(|| cx.new(|cx| DiffView::new(path.to_path_buf(), cx)));
        self.open_file = Some(FileView::new(file, diff, cx));
        Ok(())
    }

    pub fn show_diff(&mut self, shows_diff: bool, cx: &mut Context<Self>) {
        let result = if shows_diff {
            Ok(())
        } else {
            self.reload_file(cx)
        };
        if let Some(view) = &mut self.open_file {
            view.shows_diff = shows_diff;
        }
        self.refresh_diff(cx);
        self.show_result(result, cx);
    }

    pub fn go_to_next_change(&mut self, cx: &mut Context<Self>) {
        self.update_diff(cx, DiffView::go_to_next_change);
    }

    pub fn go_to_previous_change(&mut self, cx: &mut Context<Self>) {
        self.update_diff(cx, DiffView::go_to_previous_change);
    }

    pub(super) fn refresh_diff(&self, cx: &mut Context<Self>) {
        self.update_diff(cx, DiffView::refresh);
    }

    fn reload_file(&mut self, cx: &mut Context<Self>) -> io::Result<()> {
        let Some(view) = self.open_file.take() else {
            return Ok(());
        };
        let result = File::read(&view.file.path);
        self.open_file = Some(match &result {
            Ok(file) => FileView::new(file.clone(), view.diff, cx),
            Err(_) => view,
        });
        result.map(|_| ())
    }

    fn update_diff(
        &self,
        cx: &mut Context<Self>,
        update: fn(&mut DiffView, &mut Context<DiffView>),
    ) {
        if let Some(diff) = self.shown_diff() {
            diff.update(cx, update);
        }
    }

    fn shown_diff(&self) -> Option<Entity<DiffView>> {
        self.open_file.as_ref()?.shown_diff().cloned()
    }
}
