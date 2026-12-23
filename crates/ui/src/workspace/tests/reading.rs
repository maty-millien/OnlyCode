use super::*;

fn toggle_wrap(cx: &mut VisualTestContext) {
    cx.dispatch_action(menu::ToggleWrap);
    draw(cx);
}

#[gpui::test]
fn folds_wraps_and_resizes_the_code(cx: &mut TestAppContext) {
    let same = numbered("same", 60);
    let long = "word ".repeat(100);
    let old = format!("{same}a\n{same}");
    let new = format!("{same}{long}\n{same}");
    let (_folder, mut window) = open_changes(&[("a.md", &old, &new)], 1400., cx);
    let cx = &mut window;
    assert!(is_shown("new-line-56", cx) && !is_shown("new-line-55", cx));
    assert!(is_shown("old-fold-0", cx) && is_shown("new-fold-1", cx));
    let change = top("new-line-60", cx);
    assert_eq!(top("new-line-59", cx), change - px(20.));
    assert_eq!(top("old-line-61", cx), change + px(20.));
    let wrapped = top("new-line-61", cx) - change;
    assert!(wrapped > px(60.));

    assert!(top("old-fold-1", cx) < top("new-fold-1", cx));
    press("old-fold-0", cx);
    draw(cx);
    scroll("new-line-60", 0., 1000., cx);
    draw(cx);
    assert!(is_shown("new-line-36", cx) && !is_shown("new-line-35", cx));
    press("toggle-folds", cx);
    draw(cx);
    assert!(!is_shown("old-fold-1", cx));
    keys("f7", cx);

    cx.simulate_resize(size(px(1000.), px(600.)));
    draw(cx);
    assert!(top("new-line-61", cx) - top("new-line-60", cx) > wrapped);
    toggle_wrap(cx);
    assert_eq!(top("new-line-61", cx) - top("new-line-60", cx), px(20.));
    let left = |line, cx: &mut VisualTestContext| cx.debug_bounds(line).unwrap().left();
    let lefts = [left("old-line-60", cx), left("new-line-60", cx)];
    scroll("new-line-59", -50., 0., cx);
    assert_eq!(left("new-line-60", cx), lefts[1] - px(50.));
    scroll("new-line-59", 50., 0., cx);
    assert_eq!(left("old-line-60", cx), lefts[0]);

    keys("secondary-=", cx);
    assert_eq!(top("new-line-61", cx) - top("new-line-60", cx), px(22.));
    keys("secondary-0", cx);
    assert_eq!(top("new-line-61", cx) - top("new-line-60", cx), px(20.));

    toggle_wrap(cx);
    keys("f4", cx);
    let height = |cx: &mut VisualTestContext| top("line-61", cx) - top("line-60", cx);
    let wrapped = height(cx);
    assert!(wrapped > px(20.));
    cx.simulate_resize(size(px(800.), px(600.)));
    draw(cx);
    assert!(height(cx) > wrapped);
    scroll("line-60", 0., -10_000., cx);
    let end = top("line-120", cx);
    toggle_wrap(cx);
    assert_eq!(top("line-120", cx), end);
    scroll("line-120", 0., 800., cx);
    assert_eq!(height(cx), px(20.));
}

#[gpui::test]
fn gives_the_room_to_the_code(cx: &mut TestAppContext) {
    let files = [("a.md", "a\n", "b\n"), ("new.md", "", "new\n")];
    let (_folder, mut window) = open_changes(&files, 1400., cx);
    let cx = &mut window;
    let width = |cx: &mut VisualTestContext| cx.debug_bounds("main-area").unwrap().size.width;
    let left = |cx: &mut VisualTestContext| cx.debug_bounds("file-path").unwrap().left();
    let (narrow, wide) = (width(cx) - px(268.), width(cx));
    assert!(!is_shown("chat-sidebar", cx));
    #[cfg(target_os = "macos")]
    assert!(left(cx) > px(80.));
    keys("secondary-b", cx);
    assert!(is_shown("chat-sidebar", cx));
    assert_eq!(width(cx), narrow);
    keys("secondary-b secondary-alt-b", cx);
    assert!(!is_shown("sidebar", cx) && width(cx) > wide);
    keys("alt-right", cx);
    assert!(is_shown("new-line-0", cx) && !is_shown("old-line-0", cx));
    let line = cx.debug_bounds("new-line-0").unwrap();
    assert!(line.left() < left(cx) + px(80.));
    keys("secondary-alt-b", cx);
    press("show-Files", cx);
    assert!(is_shown("chat-sidebar", cx));
}

#[gpui::test]
fn moves_between_files_at_the_ends(cx: &mut TestAppContext) {
    let same = numbered("same", 60);
    let old = format!("1\n{same}2\n");
    let new = format!("x\n{same}y\n");
    let files = [("a.md", old.as_str(), new.as_str()), ("b.md", "b\n", "c\n")];
    let (_folder, mut window) = open_changes(&files, 1400., cx);
    let cx = &mut window;
    keys("f7 f7", cx);
    assert!(is_shown("notice-LeaveFile(1)", cx) && is_shown("reviewed-0-2", cx));
    keys("f7", cx);
    assert!(!is_shown("notice-LeaveFile(1)", cx) && is_shown("reviewed-0-1", cx));
    keys("f7 f7", cx);
    assert!(is_shown("notice-LeaveFile(1)", cx) && is_shown("reviewed-0-1", cx));
    keys("escape", cx);
    assert!(!is_shown("notice-LeaveFile(1)", cx));
    keys("shift-f7 shift-f7", cx);
    keys("space", cx);
    assert!(is_shown("check-change-1-Full", cx) && is_shown("reviewed-1-2", cx));
    keys("shift-f7", cx);
    cx.executor().advance_clock(Duration::from_secs(10));
    cx.run_until_parked();
    assert!(!is_shown("notice-LeaveFile(-1)", cx));
}

#[gpui::test]
fn never_checks_a_change_that_is_out_of_sight(cx: &mut TestAppContext) {
    let same = numbered("same", 100);
    let (_folder, mut window) = open_changes(&[("a.md", &same, &format!("x\n{same}"))], 1400., cx);
    let cx = &mut window;
    press("toggle-folds", cx);
    draw(cx);
    scroll("new-line-3", 0., -1000., cx);
    keys("space", cx);
    assert!(is_shown("new-line-0", cx) && is_shown("reviewed-0-1", cx));
    keys("space", cx);
    assert!(is_shown("reviewed-1-1", cx));
}

#[gpui::test]
fn explains_buttons_and_jumps_from_the_overview(cx: &mut TestAppContext) {
    let same = numbered("same", 200);
    let (_folder, mut window) =
        open_changes(&[("a.md", &same, &format!("x\n{same}y\n"))], 1400., cx);
    let cx = &mut window;
    let button = cx.debug_bounds("next-change").unwrap().center();
    hover(button, cx);
    cx.executor().advance_clock(Duration::from_millis(600));
    draw(cx);
    assert!(is_shown("tooltip-Next Change", cx));

    press("toggle-folds", cx);
    draw(cx);
    let overview = cx.debug_bounds("overview").unwrap();
    let end = point(overview.center().x, overview.bottom() - px(1.));
    cx.simulate_mouse_down(end, MouseButton::Left, Modifiers::default());
    draw(cx);
    assert!(is_shown("new-line-201", cx));
    cx.simulate_mouse_move(overview.origin, MouseButton::Left, Modifiers::default());
    draw(cx);
    assert!(is_shown("new-line-0", cx));
}
