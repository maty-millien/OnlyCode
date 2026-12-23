mod diffs;
mod reverts;
mod reviews;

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
    assert!(try_git(folder, arguments), "git {arguments:?} failed");
}

fn try_git(folder: &TempDir, arguments: &[&str]) -> bool {
    let mut command = Command::new("git");
    command.arg("-C").arg(folder.path());
    for setting in ["user.name=a", "user.email=a", "commit.gpgsign=false"] {
        command.args(["-c", setting]);
    }
    command.args(arguments).output().unwrap().status.success()
}

fn statuses(project: &mut Project) -> Vec<(&str, Option<Status>)> {
    project.update_changes(Changes::read(project.root()));
    let entries = project.entries().iter();
    entries
        .map(|entry| (entry.name.as_str(), project.status(entry)))
        .collect()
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
fn reports_what_it_cannot_read() {
    let folder = sample_folder();
    for name in ["B.txt", "missing"] {
        let error = Project::open(&folder.path().join(name)).err().unwrap();
        assert!(error.to_string().contains(name));
    }

    let path = folder.path().join("a.txt");
    fs::write(&path, "one\r\n\n\ttwo\n").unwrap();
    assert_eq!(File::read(&path).unwrap().lines, ["one", "", "\ttwo"]);
    let five_megabytes = 5 * 1024 * 1024;
    fs::write(&path, vec![b'a'; five_megabytes]).unwrap();
    assert!(File::read(&path).is_ok());
    let too_large = vec![b'a'; five_megabytes + 1];
    for (content, reason) in [(too_large, "5 MB"), (vec![0xff], "text file")] {
        fs::write(&path, content).unwrap();
        let error = File::read(&path).err().unwrap().to_string();
        assert!(error.contains("a.txt") && error.contains(reason));
    }
    let error = File::read(folder.path()).err().unwrap();
    assert!(error.to_string().contains("regular file"));

    let mut project = Project::open(folder.path()).unwrap();
    fs::remove_dir_all(folder.path().join("src")).unwrap();
    assert!(project.toggle_directory(0).is_err());
    assert!(!project.entries()[0].is_expanded);
}

#[test]
fn reports_git_changes() {
    let folder = sample_folder();
    let write = |file: &str, text: &str| fs::write(folder.path().join(file), text).unwrap();
    let mut outside = Project::open(folder.path()).unwrap();
    assert!(statuses(&mut outside).iter().all(|(_, s)| s.is_none()));

    git(&folder, &["init"]);
    git(&folder, &["add", "a.txt", "src"]);
    git(&folder, &["commit", "-m", "first"]);
    let mut project = Project::open(folder.path()).unwrap();
    project.toggle_directory(0).unwrap();
    let clean = [
        ("src", None),
        ("ui", None),
        ("main.rs", None),
        ("a.txt", None),
    ];
    assert_eq!(statuses(&mut project), clean);
    assert!(!project.update_changes(Changes::read(project.root())));

    write("src/new.rs", "");
    git(&folder, &["add", "src/new.rs"]);
    write("src/new.rs", "edited");
    fs::remove_file(folder.path().join("src/ui/mod.rs")).unwrap();
    let mut source = Project::open(&folder.path().join("src")).unwrap();
    let expected = [
        ("ui", Some(Status::Modified)),
        ("main.rs", None),
        ("new.rs", Some(Status::Added)),
    ];
    assert_eq!(statuses(&mut source), expected);
    assert!(!project.update_changes(Changes::read(source.root())));
    assert_eq!(statuses(&mut project)[0], ("src", Some(Status::Modified)));

    git(&folder, &["commit", "-am", "second"]);
    git(&folder, &["checkout", "-b", "other"]);
    write("a.txt", "other");
    write("both.txt", "other");
    git(&folder, &["add", "both.txt"]);
    git(&folder, &["commit", "-am", "other"]);
    git(&folder, &["checkout", "-"]);
    write("a.txt", "main");
    write("both.txt", "main");
    git(&folder, &["add", "both.txt"]);
    git(&folder, &["commit", "-am", "main"]);
    assert!(!try_git(&folder, &["merge", "other"]));
    let conflict = ("a.txt", Some(Status::Conflicted));
    assert_eq!(statuses(&mut project)[3], conflict);
    let added_twice = project.root().join("both.txt");
    let changes = Changes::read(project.root());
    assert_eq!(changes.status(&added_twice), Some(Status::Conflicted));
}
