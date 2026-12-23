mod changed_file;
mod changes;
mod committed;
mod diff;
mod directory;
mod file;
mod git;
mod revert;

use std::{
    io,
    path::{Path, PathBuf},
};

pub use changed_file::ChangedFile;
pub use changes::{Changes, Status};
pub use diff::{ChangeKind, FileDiff, HiddenDifference, Hunk, HunkSide, Version, Whitespace};
pub use directory::Entry;
pub use file::File;
pub use revert::Revert;

pub struct Project {
    root: PathBuf,
    entries: Vec<Entry>,
    changes: Changes,
}

impl Project {
    pub fn open(path: &Path) -> io::Result<Self> {
        let root = path
            .canonicalize()
            .map_err(|error| directory::cannot_read(path, error))?;
        let entries = directory::read(&root, 0)?;
        Ok(Self {
            root,
            entries,
            changes: Changes::default(),
        })
    }

    pub fn name(&self) -> String {
        let name = self.root.file_name().unwrap_or(self.root.as_os_str());
        name.to_string_lossy().into_owned()
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn status(&self, entry: &Entry) -> Option<Status> {
        self.changes.status(&entry.path)
    }

    pub fn update_changes(&mut self, changes: Changes) -> bool {
        let is_new = changes.root() == self.root && changes != self.changes;
        if is_new {
            self.changes = changes;
        }
        is_new
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn descendant_count(&self, index: usize) -> usize {
        let depth = self.entries[index].depth;
        let following = self.entries[index + 1..].iter();
        following.take_while(|entry| entry.depth > depth).count()
    }

    pub fn toggle_directory(&mut self, index: usize) -> io::Result<()> {
        match self.entries.get(index) {
            Some(entry) if entry.is_expanded => self.collapse(index),
            Some(entry) if entry.is_directory => self.expand(index)?,
            _ => {}
        }
        Ok(())
    }

    fn expand(&mut self, index: usize) -> io::Result<()> {
        let entry = &mut self.entries[index];
        let children = directory::read(&entry.path, entry.depth + 1)?;
        entry.is_expanded = true;
        self.entries.splice(index + 1..index + 1, children);
        Ok(())
    }

    fn collapse(&mut self, index: usize) {
        let first_child = index + 1;
        let child_count = self.descendant_count(index);
        self.entries.drain(first_child..first_child + child_count);
        self.entries[index].is_expanded = false;
    }
}

#[cfg(test)]
mod tests;
