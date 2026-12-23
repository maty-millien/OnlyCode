use super::*;

fn read(folder: &TempDir, last: &[ChangedFile]) -> Vec<ChangedFile> {
    Changes::read(&folder.path().canonicalize().unwrap()).read_files(Whitespace::Compared, last)
}

fn describe(files: &[ChangedFile]) -> Vec<(String, Status, bool, usize)> {
    let files = files.iter().map(|file| {
        let name = file
            .path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        (name, file.status, file.is_deleted, file.changes.len())
    });
    files.collect()
}

#[test]
fn lists_every_changed_file_with_its_changes() {
    let folder = sample_folder();
    let write = |file: &str, text: &str| fs::write(folder.path().join(file), text).unwrap();
    assert!(read(&folder, &[]).is_empty());
    write("a.txt", "1\n2\n3\n4\n5\n");
    write("B.txt", "1\n");
    git(&folder, &["init"]);
    git(&folder, &["add", "a.txt", "B.txt", "src/main.rs"]);
    git(&folder, &["commit", "-m", "first"]);

    write("a.txt", "x\n2\n3\n4\nx\n");
    write("src/main.rs", "\0");
    write("src/ui/mod.rs", "new\n");
    fs::remove_file(folder.path().join("B.txt")).unwrap();
    let files = read(&folder, &[]);
    let expected = [
        ("B.txt", Status::Modified, true, 1),
        (".DS_Store", Status::Added, false, 1),
        ("a.txt", Status::Modified, false, 2),
        ("main.rs", Status::Modified, false, 1),
        ("mod.rs", Status::Added, false, 1),
    ]
    .map(|(name, status, is_deleted, count)| (name.to_owned(), status, is_deleted, count));
    let mut described = describe(&files);
    described.sort_by_key(|file| expected.iter().position(|it| it == file));
    assert_eq!(described, expected);

    let mut project = Project::open(folder.path()).unwrap();
    project.toggle_directory(0).unwrap();
    assert!(
        !statuses(&mut project)
            .iter()
            .any(|(name, _)| *name == "mod.rs")
    );

    let find = |files: &[ChangedFile]| {
        let mut files = files.iter();
        files
            .find(|file| file.path.ends_with("a.txt"))
            .unwrap()
            .changes
            .clone()
    };
    let first = find(&files);
    write("a.txt", "0\n0\nx\n2\n3\n4\ny\n");
    let edited = find(&read(&folder, &files));
    assert_eq!(edited.len(), 2);
    assert!(!edited.contains(&first[1]));
    write("a.txt", "x\n2\n3\n4\nx\n\n\n");
    assert_eq!(find(&read(&folder, &files))[0], first[0]);
}
