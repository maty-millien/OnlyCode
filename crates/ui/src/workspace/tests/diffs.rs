use super::*;

fn numbered(prefix: &str, count: usize) -> String {
    (0..count)
        .map(|line| format!("{prefix} {line}\n"))
        .collect()
}

fn commit(folder: &TempDir) {
    git(folder, &["init"]);
    git(folder, &["add", "."]);
    let identity = ["-c", "user.name=a", "-c", "user.email=a"];
    let commit = ["-c", "commit.gpgsign=false", "commit", "-m", "first"];
    git(folder, &[&identity[..], &commit[..]].concat());
}

fn open_changed_file(
    old: &str,
    new: &str,
    cx: &mut TestAppContext,
) -> (TempDir, VisualTestContext) {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("a.md"), old).unwrap();
    commit(&folder);
    fs::write(folder.path().join("a.md"), new).unwrap();
    let (_, mut window) = open_window(Some(folder.path().into()), cx);
    window.simulate_resize(size(px(1400.), px(600.)));
    window.run_until_parked();
    click("entry-0", &mut window);
    draw(&mut window);
    (folder, window)
}

fn draw(cx: &mut VisualTestContext) {
    for _ in 0..2 {
        next_frame(Duration::from_millis(16), cx);
    }
}

fn scroll(selector: &'static str, x: f32, y: f32, cx: &mut VisualTestContext) {
    let position = cx.debug_bounds(selector).unwrap().center();
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(x), px(y))),
        ..Default::default()
    });
    cx.run_until_parked();
}

fn is_shown(selector: &'static str, cx: &mut VisualTestContext) -> bool {
    cx.debug_bounds(selector).is_some()
}

#[gpui::test]
fn compares_a_changed_file_side_by_side(cx: &mut TestAppContext) {
    let same = numbered("same", 100);
    let new = format!("{same}{}{same}\tlast é\n", numbered("new", 40));
    let old = format!("{same}{same}\tlast à\n");
    let (folder, mut window) = open_changed_file(&old, &new, cx);
    let cx = &mut window;
    assert!(is_shown("changes-2", cx));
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
    assert!(is_shown("changes-3", cx));
    assert_eq!(top("new-line-100", cx), new_top);

    press("show-File", cx);
    assert!(is_shown("line-0", cx) && !is_shown("diff-view", cx));
    assert!(!is_shown("changes-3", cx));
    press("show-Diff", cx);
    assert!(is_shown("diff-view", cx) && !is_shown("line-0", cx));
}

#[gpui::test]
fn explains_when_there_is_nothing_to_compare(cx: &mut TestAppContext) {
    let (folder, mut window) = open_changed_file("a\n", "b\n", cx);
    let cx = &mut window;
    assert!(is_shown("changes-1", cx) && !is_shown("diff-message", cx));
    let path = folder.path().join("a.md");
    for content in [&b"a\n"[..], b"a\r\n", &[0xff]] {
        fs::write(&path, content).unwrap();
        refresh_changes(cx);
        assert!(is_shown("diff-message", cx));
        assert!(!is_shown("old-line-0", cx));
    }
    press("show-File", cx);
    assert!(is_shown("error", cx));
    fs::write(&path, "c\n").unwrap();
    press("show-File", cx);
    assert!(is_shown("line-0", cx) && !is_shown("error", cx));
    press("show-Diff", cx);
    assert!(is_shown("changes-1", cx));
}
