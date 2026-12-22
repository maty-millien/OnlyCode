use std::{
    fs::{self, DirEntry},
    io,
    path::{Path, PathBuf},
};

use crate::git;

const HIDDEN_NAMES: [&str; 2] = [".git", ".DS_Store"];

pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub depth: usize,
    pub is_directory: bool,
    pub is_expanded: bool,
}

impl Entry {
    fn new(item: &DirEntry, depth: usize) -> Self {
        let path = item.path();
        Self {
            is_directory: path.is_dir(),
            path,
            name: item.file_name().to_string_lossy().into_owned(),
            depth,
            is_expanded: false,
        }
    }
}

pub fn read(path: &Path, depth: usize) -> io::Result<Vec<Entry>> {
    let mut entries = fs::read_dir(path)
        .map_err(|error| cannot_read(path, error))?
        .map(|item| item.map(|item| Entry::new(&item, depth)))
        .collect::<io::Result<Vec<_>>>()?;
    if let Some(tracked) = git::tracked_names(path) {
        entries.retain(|entry| tracked.contains(&entry.name));
    }
    Ok(arrange(entries))
}

pub fn cannot_read(path: &Path, error: io::Error) -> io::Error {
    let message = format!("Cannot read {}: {error}", path.display());
    io::Error::new(error.kind(), message)
}

fn arrange(mut entries: Vec<Entry>) -> Vec<Entry> {
    entries.retain(|entry| !HIDDEN_NAMES.contains(&entry.name.as_str()));
    entries.sort_by_cached_key(sort_key);
    entries
}

fn sort_key(entry: &Entry) -> (bool, String, String) {
    (
        !entry.is_directory,
        entry.name.to_lowercase(),
        entry.name.clone(),
    )
}
