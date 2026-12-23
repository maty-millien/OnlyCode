use super::*;

const STEP: Duration = Duration::from_millis(20);

fn open_sample(cx: &mut TestAppContext) -> (TempDir, Entity<Workspace>, VisualTestContext) {
    let folder = sample_folder();
    let (workspace, window) = open_window(Some(folder.path().into()), cx);
    (folder, workspace, window)
}

#[gpui::test]
fn animates_a_folder_and_reverses_it(cx: &mut TestAppContext) {
    let (folder, workspace, mut window) = open_sample(cx);
    let cx = &mut window;
    let closed = top("entry-1", cx);
    let opened = closed + ROW_HEIGHT;

    press("entry-0", cx);
    assert_eq!(top("entry-2", cx), closed);
    assert!(next_frame(STEP, cx) > 0);
    let opening = top("entry-2", cx);
    assert!(opening > closed && opening < opened);
    let partial = cx.debug_bounds("partial-row").unwrap();
    assert_eq!([partial.top(), partial.bottom()], [closed, opening]);

    press("entry-0", cx);
    assert_eq!(top("entry-2", cx), opening);
    next_frame(STEP, cx);
    let closing = top("entry-2", cx);
    assert!(closing > closed && closing < opening);
    press("entry-2", cx);
    assert_eq!(names(&workspace, cx), ["app", "README.md"]);
    assert!(cx.debug_bounds("file-view").is_some());
    assert_eq!(top("entry-1", cx), closed);

    click("entry-0", cx);
    assert_eq!(top("entry-2", cx), opened);
    assert_eq!(next_frame(STEP, cx), 0);
    press("entry-0", cx);
    next_frame(STEP, cx);
    let closing = top("entry-2", cx);
    assert!(closing > closed && closing < opened);
    click("entry-0", cx);
    assert_eq!(top("entry-2", cx), opened);

    cx.update(|_, cx| cx.set_reduce_motion(true));
    press("entry-0", cx);
    assert_eq!(names(&workspace, cx), ["app", "README.md"]);

    cx.update(|_, cx| cx.set_reduce_motion(false));
    fs::remove_file(folder.path().join("app/main.rs")).unwrap();
    for _ in 0..2 {
        press("entry-0", cx);
        assert_eq!(next_frame(STEP, cx), 0);
        assert_eq!(top("entry-1", cx), closed);
    }
}

#[gpui::test]
fn keeps_the_last_row_at_the_bottom_while_closing(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir(folder.path().join("app")).unwrap();
    for index in 0..100 {
        fs::write(folder.path().join(format!("{index:03}.txt")), "").unwrap();
        fs::write(folder.path().join(format!("app/{index:03}.txt")), "").unwrap();
    }
    let (workspace, mut window) = open_window(Some(folder.path().into()), cx);
    let cx = &mut window;
    click("entry-0", cx);
    let bottom = cx.debug_bounds("sidebar").unwrap().bottom();
    workspace.update(cx, |workspace, cx| {
        let scroll = workspace.scroll.0.borrow().base_handle.clone();
        let fitting = scroll.bounds().size.height / ROW_HEIGHT;
        assert_eq!(workspace.rows_below(4), fitting - 5.);
        scroll.set_offset(point(px(0.), -ROW_HEIGHT * 2.));
        assert_eq!(workspace.rows_below(4), fitting - 3.);
        scroll.set_offset(point(px(0.), px(-100_000.)));
        workspace.open_entry(0, cx);
    });
    cx.run_until_parked();
    for _ in 0..8 {
        next_frame(STEP, cx);
        let last = cx
            .debug_bounds("entry-200")
            .or(cx.debug_bounds("entry-100"));
        let gap = bottom - last.unwrap().bottom();
        assert!(gap >= px(0.) && gap < ROW_HEIGHT, "{gap}");
    }
}

#[gpui::test]
fn scrolls_back_to_the_top_of_a_new_folder(cx: &mut TestAppContext) {
    let (_workspace, mut window) = open_window(None, cx);
    let cx = &mut window;
    use_icon_pack("file-icons", cx);
    let long_folder = tempfile::tempdir().unwrap();
    fs::create_dir(long_folder.path().join(".vscode")).unwrap();
    for index in 0..500 {
        fs::write(long_folder.path().join(format!("{index}.txt")), "").unwrap();
    }
    cx.simulate_keystrokes(keymap::OPEN_FOLDER);
    choose(&long_folder, cx);
    assert!(cx.debug_bounds("icon-vs").is_some());
    let position = cx.debug_bounds("entry-0").unwrap().center();
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(-3000.))),
        ..Default::default()
    });
    assert!(cx.debug_bounds("entry-0").is_none());

    cx.simulate_keystrokes(keymap::OPEN_FOLDER);
    choose(&long_folder, cx);
    assert!(cx.debug_bounds("entry-0").is_some());
}
