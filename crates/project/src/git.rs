use std::{collections::HashSet, path::Path, process::Command};

pub fn tracked_names(directory: &Path) -> Option<HashSet<String>> {
    let output = Command::new("git")
        .arg("-C")
        .arg(directory)
        .args(["ls-files", "-z"])
        .output()
        .ok()?;
    output.status.success().then(|| first_names(&output.stdout))
}

fn first_names(paths: &[u8]) -> HashSet<String> {
    paths
        .split(|byte| *byte == 0)
        .filter_map(|path| path.split(|byte| *byte == b'/').next())
        .map(|name| String::from_utf8_lossy(name).into_owned())
        .collect()
}
