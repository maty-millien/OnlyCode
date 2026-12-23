use std::{
    fs, io,
    ops::Range,
    path::{Path, PathBuf},
};

use crate::{FileDiff, diff::read_sides, file};

#[derive(Clone)]
pub struct Revert {
    path: PathBuf,
    before: Option<String>,
    after: String,
}

impl Revert {
    pub fn apply(diff: &FileDiff, index: usize) -> io::Result<Self> {
        let revert = splice(diff, index).and_then(|revert| {
            write(&revert.path, &revert.after)?;
            Ok(revert)
        });
        revert.map_err(|error| cannot_restore(&diff.path, error))
    }

    pub fn undo(&self) -> io::Result<()> {
        let result = check(read_current(&self.path)?.as_ref() == Some(&self.after));
        result
            .and_then(|()| match &self.before {
                Some(before) => write(&self.path, before),
                None => fs::remove_file(&self.path),
            })
            .map_err(|error| cannot_restore(&self.path, error))
    }
}

fn splice(diff: &FileDiff, index: usize) -> io::Result<Revert> {
    let (old, new) = read_sides(&diff.path)?;
    let old = old.ok_or_else(|| io::Error::other("it is not in the last commit"))?;
    check(old.lines().eq(&diff.old) && new.lines().eq(&diff.new))?;
    let hunk = diff.hunks.get(index).ok_or_else(changed)?;
    let ending = if new.contains("\r\n") {
        Some("\r\n")
    } else {
        new.contains('\n').then_some("\n")
    };
    let restored = select(&old, hunk.old.lines.clone());
    let restored = ending.map_or_else(|| restored.concat(), |ending| end_with(&restored, ending));
    let before = select(&new, 0..hunk.new.lines.start).concat();
    let after = select(&new, hunk.new.lines.end..diff.new.len()).concat();
    let is_last_line_open = !before.is_empty() && !before.ends_with('\n') && !restored.is_empty();
    let joint = if is_last_line_open {
        ending.unwrap_or("\n")
    } else {
        ""
    };
    Ok(Revert {
        path: diff.path.clone(),
        before: read_current(&diff.path)?,
        after: [&before, joint, &restored, &after].concat(),
    })
}

fn select(text: &str, lines: Range<usize>) -> Vec<&str> {
    let all = text.split_inclusive('\n');
    all.skip(lines.start).take(lines.len()).collect()
}

fn end_with(lines: &[&str], ending: &str) -> String {
    let lines = lines.iter().map(|line| match line.strip_suffix('\n') {
        Some(line) => line.strip_suffix('\r').unwrap_or(line).to_owned() + ending,
        None => (*line).to_owned(),
    });
    lines.collect()
}

fn read_current(path: &Path) -> io::Result<Option<String>> {
    match file::read_text(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        text => text.map(Some),
    }
}

fn write(path: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, text)
}

fn check(is_same: bool) -> io::Result<()> {
    if is_same { Ok(()) } else { Err(changed()) }
}

fn cannot_restore(path: &Path, error: io::Error) -> io::Error {
    let message = format!("Cannot restore {}: {error}", path.display());
    io::Error::new(error.kind(), message)
}

fn changed() -> io::Error {
    io::Error::other("it changed in the meantime")
}
