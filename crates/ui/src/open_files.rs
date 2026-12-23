use std::path::Path;

use gpui::{App, ScrollHandle};

use crate::file_view::FileView;

#[derive(Default)]
pub struct OpenFiles {
    views: Vec<FileView>,
    active: usize,
    pub scroll: ScrollHandle,
}

impl OpenFiles {
    pub fn views(&self) -> &[FileView] {
        &self.views
    }

    pub fn active(&self) -> Option<&FileView> {
        self.views.get(self.active)
    }

    pub fn active_mut(&mut self) -> Option<&mut FileView> {
        self.views.get_mut(self.active)
    }

    pub fn active_index(&self) -> usize {
        self.active
    }

    pub fn find_mut(&mut self, path: &Path) -> Option<&mut FileView> {
        self.views.iter_mut().find(|view| view.file.path == path)
    }

    pub fn open(&mut self, view: FileView, cx: &App) {
        let mut views = self.views.iter();
        let existing = views.position(|open| open.file.path == view.file.path);
        let index = match existing {
            Some(index) => {
                self.views[index].reload(view, cx);
                index
            }
            None => {
                let index = self.views.len().min(self.active + 1);
                self.views.insert(index, view);
                index
            }
        };
        self.activate(index);
    }

    pub fn activate(&mut self, index: usize) {
        self.active = index;
        self.scroll.scroll_to_item(index);
    }

    pub fn close(&mut self, index: usize) {
        if index >= self.views.len() {
            return;
        }
        self.views.remove(index);
        let is_past_end = self.active == self.views.len();
        if index < self.active || is_past_end {
            self.activate(self.active.saturating_sub(1));
        }
    }

    pub fn activate_next(&mut self) {
        self.activate_after(1);
    }

    pub fn activate_previous(&mut self) {
        self.activate_after(self.views.len().saturating_sub(1));
    }

    fn activate_after(&mut self, steps: usize) {
        if !self.views.is_empty() {
            self.activate((self.active + steps) % self.views.len());
        }
    }
}
