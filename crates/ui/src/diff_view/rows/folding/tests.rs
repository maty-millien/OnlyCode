use super::*;

#[test]
fn hides_what_is_far_from_changes() {
    let mut folding = Folding::default();
    let (before, between, after) = ((None, Some(1)), (Some(1), Some(2)), (Some(2), None));
    assert_eq!(folding.hidden(before, 50), Some(0..46));
    assert_eq!(folding.hidden(between, 50), Some(4..46));
    assert_eq!(folding.hidden(after, 50), Some(4..50));
    assert_eq!(folding.hidden(between, 10), Some(4..6));
    assert_eq!(folding.hidden(between, 9), None);
    assert_eq!(folding.hidden(between, 0), None);

    folding.reveal_more(before);
    folding.reveal_more(between);
    assert_eq!(folding.hidden(before, 50), Some(0..26));
    assert_eq!(folding.hidden(between, 50), Some(14..36));
    folding.reveal_all(between);
    folding.reveal_all(after);
    assert_eq!(folding.hidden(between, 50), None);
    assert_eq!(folding.hidden(after, 50), None);
}

#[test]
fn names_the_block_around_the_shown_lines() {
    let lines = ["mod a;", "fn b() {", "    c();", "    }", "", "    d();"];
    let lines = lines.map(str::to_owned);
    assert_eq!(enclosing(&lines, 4), Some("fn b() {"));
    assert_eq!(enclosing(&lines, 1), None);
    assert_eq!(enclosing(&lines, 6), None);
}
