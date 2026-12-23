use super::*;

fn at(line: usize, offset: usize) -> TextPoint {
    TextPoint { line, offset }
}

#[test]
fn covers_the_text_between_both_ends() {
    let mut selection = Selection::new(Side::New, at(2, 3)..at(2, 6));
    assert_eq!(selection.range_in(Side::New, 2, 9), Some(3..6));
    assert_eq!(selection.range_in(Side::Old, 2, 9), None);
    selection.extend(at(4, 1));
    let ranges = [1, 2, 3, 4, 5].map(|line| selection.range_in(Side::New, line, 9));
    assert_eq!(ranges, [None, Some(3..9), Some(0..9), Some(0..1), None]);
    selection.extend(at(2, 0));
    assert_eq!(selection.ends(), at(2, 0)..at(2, 6));
    assert!(!selection.is_empty());
    assert!(Selection::new(Side::New, at(1, 1)..at(1, 1)).is_empty());
}

#[test]
fn finds_the_word_under_the_pointer() {
    let line = "let été_1 = a;";
    for offset in [4, 7, 11] {
        assert_eq!(&line[word_at(line, offset)], "été_1");
    }
    assert_eq!(&line[word_at(line, line.len() - 4)], "=");
    assert_eq!(word_at(line, line.len()), line.len()..line.len());
}
