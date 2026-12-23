use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
};

use crate::{ChangedFile, Whitespace, git};

const UNTRACKED: &str = "??";
const STATUS_ARGUMENTS: [&str; 7] = [
    "status",
    "--porcelain=v1",
    "-z",
    "--no-renames",
    "--untracked-files=all",
    "--",
    ".",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Status {
    Added,
    Modified,
    Conflicted,
}

#[derive(Clone, Default, PartialEq, Eq)]
pub struct Changes {
    root: PathBuf,
    head: Option<String>,
    files: BTreeMap<PathBuf, Status>,
    statuses: HashMap<PathBuf, Status>,
}

impl Changes {
    pub fn read(root: &Path) -> Self {
        let mut changes = Self {
            root: root.to_path_buf(),
            head: read_head(root),
            files: BTreeMap::new(),
            statuses: HashMap::new(),
        };
        if let Some((repository, output)) = read_git(root) {
            for (code, path) in output.split('\0').filter_map(parse) {
                changes.add(repository.join(path), code);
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

    pub fn read_files(&self, whitespace: Whitespace, last: &[ChangedFile]) -> Vec<ChangedFile> {
        let files = self.files.iter();
        files
            .map(|(path, status)| {
                ChangedFile::read(path, *status, self.head.as_deref(), whitespace, last)
            })
            .collect()
    }

    fn add(&mut self, path: PathBuf, code: &str) {
        let status = find_status(code);
        if code != UNTRACKED {
            self.mark(&path, status);
        }
        let current = self.files.entry(path).or_insert(status);
        *current = status.max(*current);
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

fn read_head(root: &Path) -> Option<String> {
    let head = git::run(root, &["rev-parse", "HEAD"])?;
    Some(String::from_utf8_lossy(&head).trim().to_owned())
}

fn parse(line: &str) -> Option<(&str, &str)> {
    let (code, path) = line.split_at_checked(3)?;
    Some((code.trim_end(), path))
}

fn find_status(code: &str) -> Status {
    match code {
        "AA" | "DD" => Status::Conflicted,
        code if code.contains('U') => Status::Conflicted,
        code if code.contains('A') || code == UNTRACKED => Status::Added,
        _ => Status::Modified,
    }
}
