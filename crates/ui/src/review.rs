use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

use gpui::Context;
use project::ChangedFile;

#[derive(Default)]
pub struct Review {
    pub files: Vec<ChangedFile>,
    reviewed: HashSet<(PathBuf, u64)>,
}

impl Review {
    pub fn set_files(&mut self, files: Vec<ChangedFile>, cx: &mut Context<Self>) {
        if files != self.files {
            self.files = files;
            cx.notify();
        }
    }

    pub fn has_changes(&self, path: &Path) -> bool {
        self.position(path).is_some()
    }

    pub fn position(&self, path: &Path) -> Option<usize> {
        self.files.iter().position(|file| file.path == path)
    }

    pub fn is_reviewed(&self, path: &Path, change: u64) -> bool {
        self.reviewed.contains(&(path.to_path_buf(), change))
    }

    pub fn toggle(&mut self, path: &Path, change: u64, cx: &mut Context<Self>) -> bool {
        let key = (path.to_path_buf(), change);
        let is_reviewed = !self.reviewed.remove(&key);
        if is_reviewed {
            self.reviewed.insert(key);
        }
        cx.notify();
        is_reviewed
    }

    pub fn toggle_file(&mut self, path: &Path, cx: &mut Context<Self>) -> bool {
        let Some(file) = self.files.iter().find(|file| file.path == path) else {
            return false;
        };
        let is_reviewed = self.reviewed_count(file) < file.changes.len();
        for change in file.changes.clone() {
            let key = (path.to_path_buf(), change);
            if is_reviewed {
                self.reviewed.insert(key);
            } else {
                self.reviewed.remove(&key);
            }
        }
        cx.notify();
        is_reviewed
    }

    pub fn reviewed_count(&self, file: &ChangedFile) -> usize {
        let changes = file.changes.iter();
        changes
            .filter(|change| self.is_reviewed(&file.path, **change))
            .count()
    }

    pub fn progress(&self) -> (usize, usize) {
        let files = self.files.iter();
        files.fold((0, 0), |(reviewed, count), file| {
            (
                reviewed + self.reviewed_count(file),
                count + file.changes.len(),
            )
        })
    }

    pub fn neighbor(&self, path: &Path, step: isize) -> Option<&ChangedFile> {
        let index = self.position(path)?;
        self.files.get(index.checked_add_signed(step)?)
    }

    pub fn next_unreviewed(&self, path: &Path) -> Option<&ChangedFile> {
        let index = self.position(path);
        let (before, after) = self.files.split_at(index.unwrap_or(0));
        let mut files = after.iter().chain(before);
        files.find(|file| self.reviewed_count(file) < file.changes.len())
    }
}
