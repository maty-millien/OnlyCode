use super::*;
use crate::diff_view::show_everything;

fn open_changed_file(
    old: &str,
    new: &str,
    cx: &mut TestAppContext,
) -> (TempDir, VisualTestContext) {
    cx.update(show_everything);
    open_changes(&[("a.md", old, new)], 1400., cx)
}

#[gpui::test]
fn compares_a_changed_file_side_by_side(cx: &mut TestAppContext) {
    let same = numbered("same", 100);
    let new = format!("{same}{}{same}\tlast é\n", numbered("new", 40));
    let old = format!("{same}{same}\tlast à\n");
    let (folder, mut window) = open_changed_file(&old, &new, cx);
    let cx = &mut window;
    assert!(is_shown("reviewed-0-2", cx));
    assert_eq!(top("old-line-99", cx), top("new-line-99", cx));
    let view = cx.debug_bounds("diff-view").unwrap();
    let place = (top("new-line-100", cx) - view.top()) / view.size.height;
    assert!((place - 1. / 3.).abs() < 0.01);

    let (old_top, new_top) = (top("old-line-99", cx), top("new-line-100", cx));
    scroll("old-line-99", 0., -100., cx);
    assert_eq!(top("old-line-99", cx), old_top);
    assert_eq!(top("new-line-100", cx), new_top - px(100.));
    scroll("new-line-105", -300., -10., cx);
    assert_eq!(top("new-line-105", cx), new_top);
    scroll("new-line-105", 0., 200., cx);
    assert_eq!(top("old-line-99", cx), top("new-line-99", cx));

    cx.simulate_keystrokes("f7 f7 f7");
    draw(cx);
    let end = cx.debug_bounds("diff-view").unwrap().bottom();
    assert_eq!(cx.debug_bounds("old-line-200").unwrap().bottom(), end);
    assert_eq!(cx.debug_bounds("new-line-240").unwrap().bottom(), end);
    cx.simulate_keystrokes("shift-f7");
    draw(cx);
    assert_eq!(top("new-line-100", cx), new_top);
    press("next-change", cx);
    draw(cx);
    assert!(is_shown("new-line-240", cx));
    press("previous-change", cx);
    draw(cx);
    assert_eq!(top("new-line-100", cx), new_top);

    fs::write(folder.path().join("a.md"), format!("more\nmore\n{new}")).unwrap();
    refresh_changes(cx);
    draw(cx);
    assert!(is_shown("reviewed-0-3", cx));
    assert_eq!(top("new-line-100", cx), new_top);

    scroll("new-line-100", 0., -20., cx);
    cx.simulate_keystrokes("shift-f7 shift-f7");
    draw(cx);
    assert_eq!(top("new-line-0", cx), view.top());
    cx.simulate_keystrokes("f7");
    draw(cx);
    scroll("new-line-105", 0., -20., cx);
    cx.simulate_keystrokes("f7");
    draw(cx);
    assert!(is_shown("new-line-242", cx));
    scroll("new-line-242", 0., -10_000., cx);
    let end = top("new-line-230", cx);
    scroll("new-line-242", 0., 100., cx);
    assert_eq!(top("new-line-230", cx), end + px(100.));

    let place = top("new-line-230", cx);
    let mut moved: Vec<_> = new.split_inclusive('\n').collect();
    moved[10..90].rotate_left(20);
    let moved = format!("more\nmore\n{}", moved.concat());
    fs::write(folder.path().join("a.md"), moved).unwrap();
    refresh_changes(cx);
    draw(cx);
    assert!(is_shown("reviewed-0-5", cx));
    assert_eq!(top("new-line-230", cx), place);

    cx.simulate_keystrokes("f4");
    draw(cx);
    assert!(is_shown("line-230", cx) && !is_shown("diff-view", cx));
    assert!(!is_shown("line-0", cx));
    press("open-changes", cx);
    assert!(is_shown("diff-view", cx) && !is_shown("line-230", cx));
}

#[gpui::test]
fn explains_when_there_is_nothing_to_compare(cx: &mut TestAppContext) {
    let (folder, mut window) = open_changed_file("a\n", "b\n", cx);
    let cx = &mut window;
    assert!(is_shown("reviewed-0-1", cx) && !is_shown("diff-message", cx));
    let path = folder.path().join("a.md");
    for content in [&b"a\n"[..], b"a\r\n", &[0xff]] {
        fs::write(&path, content).unwrap();
        refresh_changes(cx);
        assert!(is_shown("diff-message", cx));
        assert!(!is_shown("old-line-0", cx));
    }
    fs::write(&path, "").unwrap();
    refresh_changes(cx);
    assert!(is_shown("old-line-0", cx) && is_shown("open-file", cx));
    fs::write(&path, [0xff]).unwrap();
    refresh_changes(cx);
    press("open-file", cx);
    assert!(is_shown("error", cx));
    fs::write(&path, "c\n").unwrap();
    press("open-file", cx);
    assert!(is_shown("line-0", cx) && !is_shown("error", cx));
    press("open-changes", cx);
    assert!(is_shown("reviewed-0-1", cx));
}
