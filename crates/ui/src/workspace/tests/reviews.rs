use super::*;

fn open_mixed_changes(cx: &mut TestAppContext) -> (TempDir, VisualTestContext) {
    let folder = tempfile::tempdir().unwrap();
    let write = |file: &str, text: &str| fs::write(folder.path().join(file), text).unwrap();
    let same = numbered("same", 60);
    fs::create_dir(folder.path().join("gone")).unwrap();
    write("a.md", &format!("1\n{same}2\n"));
    write("gone/b.md", "b\n");
    commit(&folder);
    let (_, mut window) = open_window(Some(folder.path().into()), cx);
    window.simulate_resize(size(px(1400.), px(600.)));
    press("show-Changes", &mut window);
    assert!(is_shown("no-changes", &mut window));

    write("a.md", &format!("x\n{same}y\n"));
    fs::remove_dir_all(folder.path().join("gone")).unwrap();
    write("new.md", "new\n");
    refresh_changes(&mut window);
    (folder, window)
}

#[gpui::test]
fn reviews_changes_with_the_keyboard(cx: &mut TestAppContext) {
    let (folder, mut window) = open_mixed_changes(cx);
    let cx = &mut window;
    assert!(is_shown("progress-0-4", cx));
    let sidebar = cx.debug_bounds("sidebar").unwrap();
    let row = cx.debug_bounds("change-0").unwrap();
    assert_eq!(row.left() - sidebar.left(), sidebar::ROW_MARGIN);
    assert_eq!(sidebar.right() - row.right(), sidebar::ROW_MARGIN);
    press("change-0", cx);
    draw(cx);
    assert!(is_shown("reviewed-0-2", cx));

    cx.simulate_keystrokes("space");
    draw(cx);
    assert!(is_shown("reviewed-1-2", cx) && is_shown("progress-1-4", cx));
    assert!(is_shown("check-0-Partial", cx) && is_shown("new-line-61", cx));
    cx.simulate_keystrokes("space");
    draw(cx);
    assert!(is_shown("check-0-Full", cx) && is_shown("reviewed-0-1", cx));
    assert!(is_shown("old-line-0", cx) && !is_shown("new-line-0", cx));
    assert!(!is_shown("open-file", cx));

    cx.simulate_keystrokes("alt-right alt-right");
    draw(cx);
    assert!(is_shown("new-line-0", cx) && !is_shown("old-line-0", cx));
    cx.simulate_keystrokes("space");
    draw(cx);
    assert!(is_shown("progress-3-4", cx) && is_shown("old-line-0", cx));
    cx.simulate_keystrokes("space");
    draw(cx);
    assert!(is_shown("progress-4-4", cx));
    cx.simulate_keystrokes("space");
    draw(cx);
    assert!(is_shown("progress-3-4", cx));

    let same = numbered("same", 60);
    let edited = format!("x\n{same}edited again\n");
    fs::write(folder.path().join("a.md"), edited).unwrap();
    refresh_changes(cx);
    assert!(is_shown("check-0-Partial", cx) && is_shown("progress-2-4", cx));
    cx.simulate_keystrokes("alt-left");
    draw(cx);
    assert!(is_shown("reviewed-1-2", cx));
}

#[gpui::test]
fn reviews_whole_files(cx: &mut TestAppContext) {
    let (folder, mut window) = open_mixed_changes(cx);
    let cx = &mut window;
    press("check-0-Empty", cx);
    assert!(is_shown("check-0-Full", cx) && is_shown("progress-2-4", cx));
    assert!(!is_shown("diff-view", cx));
    press("check-0-Full", cx);
    assert!(is_shown("progress-0-4", cx));

    fs::write(folder.path().join("new.md"), [0xff]).unwrap();
    refresh_changes(cx);
    press("change-2", cx);
    draw(cx);
    assert!(is_shown("diff-message", cx));
    cx.simulate_keystrokes("space");
    draw(cx);
    assert!(is_shown("check-2-Full", cx) && is_shown("reviewed-0-2", cx));

    press("show-Files", cx);
    assert!(is_shown("entry-1", cx) && !is_shown("change-0", cx));
    press("entry-1", cx);
    assert!(is_shown("line-0", cx) && !is_shown("diff-view", cx));
    cx.simulate_keystrokes("space");
    press("show-Changes", cx);
    assert!(is_shown("progress-1-4", cx));
    git(&folder, &["add", "."]);
    git(&folder, &["reset", "--hard"]);
    refresh_changes(cx);
    assert!(is_shown("no-changes", cx));
}
