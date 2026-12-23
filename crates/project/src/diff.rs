pub mod identity;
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
pub struct HunkSide {
    pub lines: Range<usize>,
    pub words: Vec<(usize, Range<usize>)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hunk {
    pub old: HunkSide,
    pub new: HunkSide,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Whitespace {
    #[default]
    Compared,
    Ignored,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HiddenDifference {
    LineEndings,
    Whitespace,
}

pub struct FileDiff {
    pub path: PathBuf,
    pub is_new: bool,
    pub old: Vec<String>,
    pub new: Vec<String>,
    pub hunks: Vec<Hunk>,
    pub hidden_difference: Option<HiddenDifference>,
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
    pub fn read(path: &Path, whitespace: Whitespace) -> io::Result<Self> {
        let (old, new) = read_sides(path).map_err(|error| cannot_read(path, error))?;
        let is_new = old.is_none();
        let old = old.unwrap_or_default();
        Ok(Self {
            is_new,
            ..Self::compare(path, &old, &new, whitespace, TIME_LIMIT)
        })
    }

    pub fn change_ids(&self) -> Vec<u64> {
        identity::identify(self)
    }

    fn compare(path: &Path, old: &str, new: &str, whitespace: Whitespace, limit: Duration) -> Self {
        let deadline = Instant::now() + limit;
        let old_lines: Vec<String> = old.lines().map(str::to_owned).collect();
        let new_lines: Vec<String> = new.lines().map(str::to_owned).collect();
        let mut hunks = lines::compare(&old_lines, &new_lines, whitespace, deadline);
        for hunk in &mut hunks {
            words::compare(hunk, (&old_lines, &new_lines), whitespace, deadline);
        }
        Self {
            path: path.to_path_buf(),
            is_new: false,
            hidden_difference: (hunks.is_empty() && old != new).then_some(
                if old_lines == new_lines {
                    HiddenDifference::LineEndings
                } else {
                    HiddenDifference::Whitespace
                },
            ),
            old: old_lines,
            new: new_lines,
            hunks,
        }
    }
}

pub fn read_sides(path: &Path) -> io::Result<(Option<String>, String)> {
    let committed = Committed::find(path);
    let old = committed
        .map(|committed| committed.read(path))
        .transpose()?;
    let new = match file::read_text(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        result => result?,
    };
    Ok((old, new))
}

#[cfg(test)]
mod tests;
