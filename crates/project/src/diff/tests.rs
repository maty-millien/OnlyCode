use super::*;

type Lines = (Range<usize>, Range<usize>);

fn compare(old: &str, new: &str) -> FileDiff {
    FileDiff::compare(
        Path::new("a.txt"),
        old,
        new,
        Whitespace::Compared,
        Duration::from_secs(60),
    )
}

fn lines(diff: &FileDiff) -> Vec<Lines> {
    let hunks = diff.hunks.iter();
    hunks
        .map(|hunk| (hunk.old.lines.clone(), hunk.new.lines.clone()))
        .collect()
}

fn words<'a>(lines: &'a [String], side: &HunkSide) -> Vec<&'a str> {
    let words = side.words.iter();
    words
        .map(|(line, range)| &lines[*line][range.clone()])
        .collect()
}

#[test]
fn finds_changed_lines() {
    let cases: [(&str, &str, Vec<Lines>); 9] = [
        ("a\nb\n", "a\nb\n", vec![]),
        ("", "a\nb\n", vec![(0..0, 0..2)]),
        ("a\nb\n", "", vec![(0..2, 0..0)]),
        ("a\nb\n", "a\nx\nb\n", vec![(1..1, 1..2)]),
        ("a\nb\nc\n", "a\nc\n", vec![(1..2, 1..1)]),
        ("a\nb\nc\n", "x\nb\ny\n", vec![(0..1, 0..1), (2..3, 2..3)]),
        ("a\r\nb\r\n", "a\nx\n", vec![(1..2, 1..2)]),
        ("a\rb\nc", "a\rb\nd", vec![(1..2, 1..2)]),
        (
            "fn a() {\n}\n\nfn c() {\n}\n",
            "fn a() {\n}\n\nfn b() {\n}\n\nfn c() {\n}\n",
            vec![(3..3, 3..6)],
        ),
    ];
    for (old, new, expected) in cases {
        let diff = compare(old, new);
        assert_eq!(lines(&diff), expected, "{old:?} -> {new:?}");
        assert_eq!(diff.hidden_difference, None);
    }
    for (old, new) in [("a\r\n", "a\n"), ("a\n", "a")] {
        let diff = compare(old, new);
        assert!(diff.hunks.is_empty());
        assert_eq!(diff.hidden_difference, Some(HiddenDifference::LineEndings));
    }
    let kinds =
        [("", "a"), ("a", ""), ("a", "b")].map(|(old, new)| compare(old, new).hunks[0].kind());
    let expected = [ChangeKind::Added, ChangeKind::Removed, ChangeKind::Modified];
    assert_eq!(kinds, expected);
}

#[test]
fn finds_changed_words() {
    let cases = [
        (
            "let a = count;",
            "let a = quantity + tax;",
            vec!["count"],
            vec!["quantity + tax"],
        ),
        ("été_1 = (b)", "été_2 = (b)", vec!["été_1"], vec!["été_2"]),
        ("a b", "a  b", vec![" "], vec!["  "]),
        ("f((a))", "f(a)", vec!["("], vec![]),
        ("one\ntwo", "one two", vec![], vec![" "]),
    ];
    for (old, new, old_words, new_words) in cases {
        let diff = compare(old, new);
        let hunk = &diff.hunks[0];
        assert_eq!(words(&diff.new, &hunk.new), new_words, "{new:?}");
        assert!(
            words(&diff.old, &hunk.old).starts_with(&old_words),
            "{old:?}"
        );
    }
    assert!(compare("", "a").hunks[0].new.words.is_empty());
}

#[test]
fn stays_correct_without_time() {
    let old: String = (0..2000).map(|line| format!("{}\n", line % 7)).collect();
    let new: String = (0..2000).map(|line| format!("{}\n", line % 5)).collect();
    let diff = FileDiff::compare(
        Path::new("a.txt"),
        &old,
        &new,
        Whitespace::Compared,
        Duration::ZERO,
    );
    let mut rebuilt = Vec::new();
    let mut start = 0;
    for hunk in &diff.hunks {
        rebuilt.extend_from_slice(&diff.old[start..hunk.old.lines.start]);
        rebuilt.extend_from_slice(&diff.new[hunk.new.lines.clone()]);
        start = hunk.old.lines.end;
    }
    rebuilt.extend_from_slice(&diff.old[start..]);
    assert_eq!(rebuilt, diff.new);
}

#[test]
fn recognizes_a_change_that_moved() {
    let ids = |new: &str| compare("a\nb\nc\nd\n", new).change_ids();
    let first = ids("a\nb\nX\nd\n");
    assert_eq!(ids("more\na\nb\nX\nd\n")[1], first[0]);
    assert_ne!(ids("a\nb\nY\nd\n"), first);
    assert_ne!(ids("a\nb\nd\n"), first);
    let twice = ids("X\na\nX\nb\nc\nd\n");
    assert_ne!(twice[0], twice[1]);
}

#[test]
fn ignores_whitespace_on_request() {
    let ignore = |old: &str, new: &str| {
        let limit = Duration::from_secs(60);
        FileDiff::compare(Path::new("a.txt"), old, new, Whitespace::Ignored, limit)
    };
    let diff = ignore("if a {\nb();\n}\n", "if a {\n\tb( );\n}\n");
    assert!(diff.hunks.is_empty());
    assert_eq!(diff.hidden_difference, Some(HiddenDifference::Whitespace));
    let diff = ignore("a\nlet  b = 1;\n", " a\nlet b = 2;\n");
    assert_eq!(diff.hunks.len(), 1);
    assert_eq!(diff.hunks[0].new.words, [(1, 8..9)]);
    assert_eq!(ignore("a\n", "a\n").hidden_difference, None);
}
