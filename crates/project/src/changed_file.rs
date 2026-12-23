use std::{
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};

use crate::{FileDiff, Status, Whitespace, diff::identity};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedFile {
    pub path: PathBuf,
    pub status: Status,
    pub is_deleted: bool,
    pub changes: Vec<u64>,
    version: Version,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Version {
    whitespace: Whitespace,
    head: Option<String>,
    on_disk: Option<(SystemTime, u64)>,
}

impl ChangedFile {
    pub(crate) fn read(
        path: &Path,
        status: Status,
        head: Option<&str>,
        whitespace: Whitespace,
        last: &[Self],
    ) -> Self {
        let version = Version::read(path, head, whitespace);
        let last = last.iter().find(|last| last.path == path);
        let changes = match last {
            Some(last) if last.version == version => last.changes.clone(),
            _ => find_changes(path, &version),
        };
        Self {
            path: path.to_path_buf(),
            status,
            is_deleted: version.on_disk.is_none(),
            changes,
            version,
        }
    }
}

impl Version {
    fn read(path: &Path, head: Option<&str>, whitespace: Whitespace) -> Self {
        let metadata = fs::symlink_metadata(path);
        Self {
            whitespace,
            head: head.map(str::to_owned),
            on_disk: metadata
                .and_then(|metadata| Ok((metadata.modified()?, metadata.len())))
                .ok(),
        }
    }
}

fn find_changes(path: &Path, version: &Version) -> Vec<u64> {
    let diff = FileDiff::read(path, version.whitespace);
    let changes = diff.map_or_else(|_| Vec::new(), |diff| diff.change_ids());
    if changes.is_empty() {
        vec![identity::hash(&(&version.head, version.on_disk))]
    } else {
        changes
    }
}
