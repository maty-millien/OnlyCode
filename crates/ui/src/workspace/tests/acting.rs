use super::*;
use crate::diff_view::{DiffView, Start};

fn clipboard(cx: &mut VisualTestContext) -> Option<String> {
    cx.read_from_clipboard().and_then(|item| item.text())
}

#[gpui::test]
fn selects_and_copies_code(cx: &mut TestAppContext) {
    let (folder, mut window) = open_changes(&[("a.md", "a\n", "\tone two\nthree\n")], 1400., cx);
    let cx = &mut window;
    let line = |line, cx: &mut VisualTestContext| cx.debug_bounds(line).unwrap();
    let (first, second) = (line("new-line-0", cx), line("new-line-1", cx));
    let none = Modifiers::default();
    let start = point(first.left() + px(21.), first.center().y);
    cx.simulate_mouse_down(start, MouseButton::Left, none);
    cx.simulate_mouse_move(second.bottom_right(), MouseButton::Left, none);
    cx.simulate_mouse_up(second.bottom_right(), MouseButton::Left, none);
    keys("secondary-c", cx);
    assert_eq!(clipboard(cx).as_deref(), Some("\tone two\nthree"));

    cx.simulate_event(gpui::MouseDownEvent {
        position: point(second.left() + px(25.), second.center().y),
        button: MouseButton::Left,
        click_count: 2,
        ..Default::default()
    });
    keys("secondary-c", cx);
    assert_eq!(clipboard(cx).as_deref(), Some("three"));

    let right_click = |cx: &mut VisualTestContext| {
        cx.simulate_mouse_down(second.center(), MouseButton::Right, none);
        cx.simulate_mouse_up(second.center(), MouseButton::Right, none);
        draw(cx);
    };
    right_click(cx);
    press("menu-CopyLocation", cx);
    let path = folder.path().canonicalize().unwrap().join("a.md");
    assert_eq!(clipboard(cx), Some(format!("{}:2", path.display())));
    right_click(cx);
    press("menu-ToggleReviewed", cx);
    assert!(is_shown("reviewed-1-1", cx) && !is_shown("context-menu", cx));
    right_click(cx);
    keys("escape", cx);
    assert!(!is_shown("context-menu", cx));
}

#[gpui::test]
fn finds_text_in_folded_lines(cx: &mut TestAppContext) {
    let same = numbered("same", 60);
    let new = format!("{same}Same\n");
    let (_folder, mut window) = open_changes(&[("a.md", &same, &new)], 1400., cx);
    let cx = &mut window;
    keys("secondary-f s a m e", cx);
    assert!(is_shown("search-1-61", cx) && is_shown("new-line-0", cx));
    keys("shift-enter", cx);
    assert!(is_shown("search-61-61", cx) && is_shown("new-line-60", cx));
    keys("space 1 2", cx);
    assert!(is_shown("search-1-1", cx) && is_shown("reviewed-0-1", cx));
    keys("backspace", cx);
    assert!(is_shown("search-1-11", cx));
    keys("enter", cx);
    assert!(is_shown("search-2-11", cx));
    keys("escape", cx);
    assert!(!is_shown("search-2-11", cx));
}

#[gpui::test]
fn reverts_a_change_and_undoes_it(cx: &mut TestAppContext) {
    let files = [
        ("a.md", "1\n2\n3\n", "1\nx\n3\ny\n"),
        ("new.md", "", "new\n"),
    ];
    let (folder, mut window) = open_changes(&files, 1400., cx);
    let cx = &mut window;
    let workspace = cx.update(|window, _| window.root::<Workspace>().unwrap().unwrap());
    let read = || fs::read_to_string(folder.path().join("a.md")).unwrap();
    let revert_line = |line, cx: &mut VisualTestContext| {
        let line = cx.debug_bounds(line).unwrap().center();
        cx.simulate_mouse_down(line, MouseButton::Right, Modifiers::default());
        draw(cx);
        press("menu-Revert", cx);
        draw(cx);
    };
    revert_line("new-line-3", cx);
    assert_eq!(read(), "1\nx\n3\n");
    revert_line("new-line-1", cx);
    assert_eq!(read(), "1\n2\n3\n");
    assert!(is_shown("notice-Reverted", cx) && is_shown("diff-message", cx));
    press("undo-revert", cx);
    draw(cx);
    assert_eq!(read(), "1\nx\n3\n");
    assert!(is_shown("reviewed-0-1", cx));

    workspace.update(cx, |workspace, cx| {
        workspace.update_diff(cx, DiffView::revert_current);
    });
    let other = folder.path().canonicalize().unwrap().join("new.md");
    workspace.update(cx, |workspace, cx| {
        workspace.open_diff(&other, Start::First, cx);
    });
    draw(cx);
    assert_eq!(read(), "1\n2\n3\n");
    assert!(is_shown("new-line-0", cx) && is_shown("notice-Reverted", cx));
    keys("secondary-z", cx);
    assert_eq!(read(), "1\nx\n3\n");
    press("change-0", cx);
    draw(cx);

    keys(keymap::REVERT, cx);
    assert_eq!(read(), "1\n2\n3\n");
    fs::write(folder.path().join("a.md"), "newer\n").unwrap();
    keys("secondary-z", cx);
    assert_eq!(read(), "newer\n");
    assert!(is_shown("error", cx));
    press("change-1", cx);
    draw(cx);
    let line = cx.debug_bounds("new-line-0").unwrap().center();
    cx.simulate_mouse_down(line, MouseButton::Right, Modifiers::default());
    draw(cx);
    assert!(is_shown("context-menu", cx) && !is_shown("menu-Revert", cx));
}

#[gpui::test]
fn ignores_whitespace_on_request(cx: &mut TestAppContext) {
    let (_folder, mut window) = open_changes(&[("a.md", "a\nb\n", "  a\nc\n")], 1400., cx);
    let cx = &mut window;
    assert!(is_shown("old-line-0", cx));
    let start = cx.debug_bounds("check-change-0-Empty").unwrap().top();
    press("toggle-whitespace", cx);
    draw(cx);
    let moved = cx.debug_bounds("check-change-0-Empty").unwrap().top();
    assert_eq!(moved, start + px(20.));
}
