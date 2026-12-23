use super::*;

fn sides(path: &Path) -> (Vec<String>, Vec<String>) {
    let diff = FileDiff::read(path, Whitespace::Compared).unwrap();
    (diff.old, diff.new)
}

fn failure(path: &Path) -> String {
    FileDiff::read(path, Whitespace::Compared)
        .err()
        .unwrap()
        .to_string()
}

fn hidden(path: &Path) -> Option<HiddenDifference> {
    FileDiff::read(path, Whitespace::Compared)
        .unwrap()
        .hidden_difference
}

#[test]
fn compares_files_with_the_last_commit() {
    let folder = sample_folder();
    let path = |file: &str| folder.path().join(file);
    let one = || vec!["one".to_owned()];
    let two = || vec!["two".to_owned()];
    fs::write(path("a.txt"), "one\n").unwrap();
    assert_eq!(sides(&path("a.txt")), (vec![], one()));

    git(&folder, &["init"]);
    git(&folder, &["add", "a.txt"]);
    assert_eq!(sides(&path("a.txt")), (vec![], one()));
    fs::write(path("src/é [1].txt"), "one\n").unwrap();
    fs::write(path("B.txt"), [0xff]).unwrap();
    fs::write(path("full.txt"), vec![b'a'; file::MAX_SIZE as usize]).unwrap();
    fs::write(path("large.txt"), vec![b'a'; file::MAX_SIZE as usize + 1]).unwrap();
    git(&folder, &["add", "."]);
    git(&folder, &["commit", "-m", "first"]);
    let committed = Version::read(&path("a.txt"));
    assert!(committed == Version::read(&path("a.txt")));

    fs::write(path("src/é [1].txt"), "two\n").unwrap();
    assert_eq!(sides(&path("src/é [1].txt")), (one(), two()));
    fs::write(path("a.txt"), "two\n").unwrap();
    git(&folder, &["add", "a.txt"]);
    assert_eq!(sides(&path("a.txt")), (one(), two()));
    fs::write(path("a.txt"), "three\n").unwrap();
    let edited = Version::read(&path("a.txt"));
    assert!(edited != committed);
    git(&folder, &["commit", "-m", "second", "--", "a.txt"]);
    assert!(Version::read(&path("a.txt")) != edited);
    fs::remove_file(path("a.txt")).unwrap();
    assert_eq!(sides(&path("a.txt")), (vec!["three".to_owned()], vec![]));

    fs::write(path("a.txt"), [0xff]).unwrap();
    assert!(failure(&path("a.txt")).contains("text file"));
    assert_eq!(sides(&path("full.txt")).0[0].len(), file::MAX_SIZE as usize);

    for (file, reason) in [("B.txt", "text file"), ("large.txt", "5 MB")] {
        fs::write(path(file), "one\n").unwrap();
        let error = failure(&path(file));
        assert!(error.contains(file) && error.contains(reason));
    }
    fs::remove_dir_all(path("src")).unwrap();
    assert_eq!(sides(&path("src/é [1].txt")), (one(), vec![]));
    git(&folder, &["clone", ".", "module"]);
    git(&folder, &["add", "module"]);
    git(&folder, &["commit", "-m", "module"]);
    assert!(failure(&path("module")).contains("submodule"));
}

#[test]
fn applies_the_line_endings_of_the_checkout() {
    let folder = sample_folder();
    let path = folder.path().join("a.txt");
    git(&folder, &["init"]);
    fs::write(folder.path().join(".gitattributes"), "*.txt eol=crlf\n").unwrap();
    fs::write(&path, "one\r\n").unwrap();
    git(&folder, &["add", "a.txt", ".gitattributes"]);
    git(&folder, &["commit", "-m", "first"]);
    assert_eq!(hidden(&path), None);
    fs::write(&path, "one\n").unwrap();
    assert_eq!(hidden(&path), Some(HiddenDifference::LineEndings));
}

#[cfg(unix)]
#[test]
fn does_not_compare_links() {
    let folder = sample_folder();
    let link = folder.path().join("link");
    std::os::unix::fs::symlink("a.txt", &link).unwrap();
    git(&folder, &["init"]);
    git(&folder, &["add", "link"]);
    git(&folder, &["commit", "-m", "first"]);
    assert!(failure(&link).contains("symbolic link"));
}
