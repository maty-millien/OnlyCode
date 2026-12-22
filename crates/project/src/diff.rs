mod lines;
mod words;

use std::{
    fs, io,
    ops::Range,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};

use crate::{committed::Committed, directory::cannot_read, file};

const TIME_LIMIT: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    Added,
    Removed,
    Modified,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Side {
    pub lines: Range<usize>,
    pub words: Vec<(usize, Range<usize>)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hunk {
    pub old: Side,
    pub new: Side,
}

pub struct FileDiff {
    pub path: PathBuf,
    pub old: Vec<String>,
    pub new: Vec<String>,
    pub hunks: Vec<Hunk>,
    pub only_line_endings_differ: bool,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Version {
    committed: Option<String>,
    on_disk: Option<(SystemTime, u64)>,
}

impl Hunk {
    pub fn kind(&self) -> ChangeKind {
        if self.old.lines.is_empty() {
            ChangeKind::Added
        } else if self.new.lines.is_empty() {
            ChangeKind::Removed
        } else {
            ChangeKind::Modified
        }
    }
}

impl Version {
    pub fn read(path: &Path) -> Self {
        let on_disk = fs::metadata(path)
            .and_then(|metadata| Ok((metadata.modified()?, metadata.len())))
            .ok();
        Self {
            committed: Committed::find(path).map(|committed| committed.id),
            on_disk,
        }
    }
}

impl FileDiff {
    pub fn read(path: &Path) -> io::Result<Self> {
        let (old, new) = read_sides(path).map_err(|error| cannot_read(path, error))?;
        Ok(Self::compare(path, &old, &new, TIME_LIMIT))
    }

    fn compare(path: &Path, old: &str, new: &str, limit: Duration) -> Self {
        let deadline = Instant::now() + limit;
        let old_lines: Vec<String> = old.lines().map(str::to_owned).collect();
        let new_lines: Vec<String> = new.lines().map(str::to_owned).collect();
        let mut hunks = lines::compare(&old_lines, &new_lines, deadline);
        for hunk in &mut hunks {
            words::compare(hunk, &old_lines, &new_lines, deadline);
        }
        Self {
            path: path.to_path_buf(),
            only_line_endings_differ: hunks.is_empty() && old != new,
            old: old_lines,
            new: new_lines,
            hunks,
        }
    }
}

fn read_sides(path: &Path) -> io::Result<(String, String)> {
    let committed = Committed::find(path);
    let old = committed.map_or(Ok(String::new()), |committed| committed.read(path))?;
    let new = match file::read_text(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        result => result?,
    };
    Ok((old, new))
}

#[cfg(test)]
mod tests;
