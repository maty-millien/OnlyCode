use std::path::{Path, PathBuf};

pub fn find<'a>(path: &Path, open: impl Iterator<Item = &'a Path>) -> Option<PathBuf> {
    let same_name: Vec<_> = open
        .filter(|other| *other != path && other.file_name() == path.file_name())
        .collect();
    if same_name.is_empty() {
        return None;
    }
    let folder = path.parent()?;
    (1..=folder.components().count())
        .map(|count| last_folders(folder, count))
        .find(|end| {
            let mut folders = same_name.iter().filter_map(|other| other.parent());
            !folders.any(|other| other.ends_with(end))
        })
}

fn last_folders(folder: &Path, count: usize) -> PathBuf {
    let skipped = folder.components().count() - count;
    folder.components().skip(skipped).collect()
}
