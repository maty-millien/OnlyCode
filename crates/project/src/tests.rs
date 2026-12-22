use super::*;
use std::{fs, process::Command};
use tempfile::TempDir;

fn sample_folder() -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir_all(folder.path().join("src/ui")).unwrap();
    fs::create_dir(folder.path().join(".git")).unwrap();
    for file in [
        "B.txt",
        "a.txt",
        ".DS_Store",
        "src/main.rs",
        "src/ui/mod.rs",
    ] {
        fs::write(folder.path().join(file), "").unwrap();
    }
    folder
}

fn git(folder: &TempDir, arguments: &[&str]) {
    let mut command = Command::new("git");
    command.arg("-C").arg(folder.path()).args(arguments);
    assert!(command.output().unwrap().status.success());
}

fn names(project: &Project) -> Vec<(&str, usize)> {
    let entries = project.entries().iter();
    entries.map(|e| (e.name.as_str(), e.depth)).collect()
}

#[test]
fn lists_and_toggles_entries() {
    let folder = sample_folder();
    let mut project = Project::open(folder.path()).unwrap();
    let collapsed = [("src", 0), ("a.txt", 0), ("B.txt", 0)];
    assert_eq!(names(&project), collapsed);

    project.toggle_directory(1).unwrap();
    project.toggle_directory(99).unwrap();
    assert_eq!(names(&project), collapsed);

    project.toggle_directory(0).unwrap();
    project.toggle_directory(1).unwrap();
    assert_eq!(
        names(&project),
        [
            ("src", 0),
            ("ui", 1),
            ("mod.rs", 2),
            ("main.rs", 1),
            ("a.txt", 0),
            ("B.txt", 0)
        ]
    );

    project.toggle_directory(0).unwrap();
    assert_eq!(names(&project), collapsed);

    let source = Project::open(&folder.path().join("src/ui/..")).unwrap();
    assert_eq!(source.name(), "src");

    git(&folder, &["init"]);
    git(&folder, &["add", "a.txt", "src/ui/mod.rs"]);
    let mut project = Project::open(folder.path()).unwrap();
    assert_eq!(names(&project), [("src", 0), ("a.txt", 0)]);
    project.toggle_directory(0).unwrap();
    assert_eq!(names(&project), [("src", 0), ("ui", 1), ("a.txt", 0)]);

    git(&folder, &["add", "src/main.rs"]);
    project.toggle_directory(0).unwrap();
    project.toggle_directory(0).unwrap();
    assert_eq!(
        names(&project),
        [("src", 0), ("ui", 1), ("main.rs", 1), ("a.txt", 0)]
    );
}

#[cfg(unix)]
#[test]
fn expands_linked_directories() {
    let folder = sample_folder();
    let link = folder.path().join("src/ui/link");
    std::os::unix::fs::symlink(folder.path().join("src"), link).unwrap();
    let mut project = Project::open(&folder.path().join("src/ui")).unwrap();
    project.toggle_directory(0).unwrap();
    assert_eq!(
        names(&project),
        [("link", 0), ("ui", 1), ("main.rs", 1), ("mod.rs", 0)]
    );
}

#[test]
fn reports_folders_it_cannot_read() {
    let folder = sample_folder();
    for name in ["B.txt", "missing"] {
        let error = Project::open(&folder.path().join(name)).err().unwrap();
        assert!(error.to_string().contains(name));
    }

    let mut project = Project::open(folder.path()).unwrap();
    fs::remove_dir_all(folder.path().join("src")).unwrap();
    assert!(project.toggle_directory(0).is_err());
    assert!(!project.entries()[0].is_expanded);
}
