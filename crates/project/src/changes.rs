use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use crate::git;

const STATUS_ARGUMENTS: [&str; 7] = [
    "status",
    "--porcelain=v1",
    "-z",
    "--no-renames",
    "--untracked-files=no",
    "--",
    ".",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    Added,
    Modified,
    Conflicted,
}

#[derive(Default, PartialEq, Eq)]
pub struct Changes {
    root: PathBuf,
    statuses: HashMap<PathBuf, Status>,
}

impl Changes {
    pub fn read(root: &Path) -> Self {
        let mut changes = Self {
            root: root.to_path_buf(),
            statuses: HashMap::new(),
        };
        if let Some((repository, output)) = read_git(root) {
            for (status, path) in output.split('\0').filter_map(parse) {
                changes.mark(&repository.join(path), status);
            }
        }
        changes
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn status(&self, path: &Path) -> Option<Status> {
        self.statuses.get(path).copied()
    }

    fn mark(&mut self, path: &Path, status: Status) {
        for path in path.ancestors().take_while(|path| *path != self.root) {
            let current = self.statuses.entry(path.to_path_buf()).or_insert(status);
            *current = status.max(*current);
        }
    }
}

fn read_git(root: &Path) -> Option<(PathBuf, String)> {
    let repository = git::run(root, &["rev-parse", "--show-toplevel"])?;
    let repository = String::from_utf8_lossy(&repository);
    let output = git::run(root, &STATUS_ARGUMENTS)?;
    Some((
        PathBuf::from(repository.trim_end_matches(['\r', '\n'])),
        String::from_utf8_lossy(&output).into_owned(),
    ))
}

fn parse(line: &str) -> Option<(Status, &str)> {
    let (code, path) = line.split_at_checked(3)?;
    let status = match code.trim_end() {
        "AA" | "DD" => Status::Conflicted,
        code if code.contains('U') => Status::Conflicted,
        code if code.contains('A') => Status::Added,
        _ => Status::Modified,
    };
    Some((status, path))
}
