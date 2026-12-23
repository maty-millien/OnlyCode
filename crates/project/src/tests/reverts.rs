use super::*;

fn revert(path: &Path, index: usize) -> io::Result<Revert> {
    Revert::apply(&FileDiff::read(path, Whitespace::Compared).unwrap(), index)
}

#[test]
fn reverts_one_change_and_undoes_it() {
    let folder = sample_folder();
    let path = folder.path().join("a.txt");
    let committed = "1\n2\n3\n4\n5\n6";
    fs::write(&path, committed).unwrap();
    git(&folder, &["init"]);
    git(&folder, &["config", "core.autocrlf", "false"]);
    git(&folder, &["add", "a.txt"]);
    git(&folder, &["commit", "-m", "first"]);

    let cases = [
        ("one\n2\n3\n4\n5\n6", 0, committed),
        ("one\n2\n3\n5\n6\nend\n", 1, "one\n2\n3\n4\n5\n6\nend\n"),
        ("1\n2\n3\n4", 0, committed),
        ("1\n2\n3\nnew\n4\n5\n6", 0, committed),
        ("1\r\n3\r\n4\r\n5\r\n6", 0, "1\r\n2\r\n3\r\n4\r\n5\r\n6"),
        ("1\r\n2\r\n3\r\n4\r\n5", 0, "1\r\n2\r\n3\r\n4\r\n5\r\n6"),
        ("", 0, committed),
    ];
    for (edited, index, expected) in cases {
        fs::write(&path, edited).unwrap();
        let revert = revert(&path, index).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), expected);
        revert.undo().unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), edited);
    }

    fs::remove_file(&path).unwrap();
    let restored = revert(&path, 0).unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), committed);
    restored.undo().unwrap();
    assert!(!path.exists());
}

#[test]
fn never_overwrites_newer_content() {
    let folder = sample_folder();
    let path = folder.path().join("a.txt");
    fs::write(&path, "1\n").unwrap();
    assert!(revert(&path, 0).is_err());
    assert!(path.exists());
    git(&folder, &["init"]);
    git(&folder, &["add", "a.txt"]);
    git(&folder, &["commit", "-m", "first"]);

    fs::write(&path, "2\n").unwrap();
    let diff = FileDiff::read(&path, Whitespace::Compared).unwrap();
    fs::write(&path, "3\n").unwrap();
    assert!(Revert::apply(&diff, 0).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "3\n");

    let revert = revert(&path, 0).unwrap();
    fs::write(&path, "4\n").unwrap();
    assert!(revert.undo().is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), "4\n");
}
