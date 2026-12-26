use std::path::Path;

use super::*;
use crate::{file_view::FileView, tab_folder};

const LAST_LINE: &str = "line-299";

#[gpui::test]
fn opens_files_in_tabs(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir(folder.path().join("src")).unwrap();
    for file in ["src/a.rs", "a.rs", "b.rs", "c.rs"] {
        fs::write(folder.path().join(file), "fn a() {}\n".repeat(300)).unwrap();
    }
    let (workspace, mut window) = open_window(Some(folder.path().into()), cx);
    let (workspace, cx) = (&workspace, &mut window);
    cx.simulate_resize(size(px(700.), px(600.)));
    cx.run_until_parked();
    assert!(cx.debug_bounds("tabs").is_none());
    for key in [keymap::CLOSE_TAB, keymap::NEXT_TAB, keymap::PREVIOUS_TAB] {
        cx.simulate_keystrokes(key);
        assert_tabs(workspace, &[], "", cx);
    }

    let positions = ["entry-1", "entry-2", "entry-3"].map(|entry| center(entry, cx));
    for position in positions {
        cx.simulate_click(position, Modifiers::default());
    }
    cx.run_until_parked();
    assert_tabs(workspace, &["a.rs", "b.rs", "c.rs"], "c.rs", cx);
    workspace.read_with(cx, |workspace, _| {
        let views = workspace.open_files.views().iter();
        let counts: Vec<_> = views.map(|view| view.highlights.len()).collect();
        assert_eq!(counts, [300, 300, 300]);
    });

    let bar = cx.debug_bounds("tabs").unwrap();
    assert!(cx.debug_bounds("tab-0").unwrap().left() < bar.left());
    assert!(cx.debug_bounds("active-tab-2").unwrap().right() <= bar.right());
    cx.simulate_resize(size(px(3000.), px(600.)));
    cx.run_until_parked();

    scroll_lines(cx);
    assert!(cx.debug_bounds(LAST_LINE).is_some());
    click("tab-0", cx);
    assert_tabs(workspace, &["a.rs", "b.rs", "c.rs"], "a.rs", cx);
    assert!(cx.debug_bounds(LAST_LINE).is_none());
    click("entry-3", cx);
    assert_tabs(workspace, &["a.rs", "b.rs", "c.rs"], "c.rs", cx);
    assert!(cx.debug_bounds(LAST_LINE).is_some());

    cx.simulate_keystrokes(keymap::NEXT_TAB);
    assert_tabs(workspace, &["a.rs", "b.rs", "c.rs"], "a.rs", cx);
    cx.simulate_keystrokes(keymap::PREVIOUS_TAB);
    assert_tabs(workspace, &["a.rs", "b.rs", "c.rs"], "c.rs", cx);

    click("close-tab-0", cx);
    assert_tabs(workspace, &["b.rs", "c.rs"], "c.rs", cx);
    cx.simulate_keystrokes(keymap::CLOSE_TAB);
    assert_tabs(workspace, &["b.rs"], "b.rs", cx);

    click("entry-1", cx);
    assert!(cx.debug_bounds("tab-folder-src").is_none());
    click("tab-0", cx);
    click("entry-0", cx);
    click("entry-1", cx);
    assert_tabs(workspace, &["b.rs", "src/a.rs", "a.rs"], "src/a.rs", cx);
    assert!(cx.debug_bounds("tab-folder-src").is_some());

    let paths = ["/p/ui/src/lib.rs", "/p/git/src/lib.rs", "/p/main.rs"].map(Path::new);
    let folders = paths.map(|path| tab_folder::find(path, paths.into_iter()));
    let expected = [Some("ui/src".into()), Some("git/src".into()), None];
    assert_eq!(folders, expected);

    let middle = center("active-tab-1", cx);
    cx.simulate_mouse_down(middle, MouseButton::Middle, Modifiers::default());
    cx.simulate_mouse_up(middle, MouseButton::Middle, Modifiers::default());
    assert_tabs(workspace, &["b.rs", "a.rs"], "a.rs", cx);

    click("close-tab-1", cx);
    click("close-tab-0", cx);
    assert_tabs(workspace, &[], "", cx);
    assert!(cx.debug_bounds("file-view").is_none());
}

#[gpui::test]
fn shows_changes_over_the_tabs(cx: &mut TestAppContext) {
    let (_folder, mut window) = open_changes(&[("a.md", "a\n", "b\n")], 1400., cx);
    let cx = &mut window;
    assert!(!is_shown("tabs", cx));
    keys("f4", cx);
    assert!(is_shown("active-tab-0", cx) && !is_shown("diff-view", cx));
    #[cfg(target_os = "macos")]
    assert!(cx.debug_bounds("active-tab-0").unwrap().left() > px(80.));

    for back in [keymap::CLOSE_TAB, keymap::NEXT_TAB, keymap::PREVIOUS_TAB] {
        press("open-changes", cx);
        assert!(is_shown("diff-view", cx) && is_shown("tab-0", cx));
        keys(back, cx);
        assert!(is_shown("active-tab-0", cx) && !is_shown("diff-view", cx));
    }
    press("open-changes", cx);
    press("tab-0", cx);
    assert!(is_shown("active-tab-0", cx) && !is_shown("diff-view", cx));

    press("open-changes", cx);
    press("close-tab-0", cx);
    assert!(is_shown("diff-view", cx) && !is_shown("tabs", cx));
    keys(keymap::NEXT_TAB, cx);
    assert!(is_shown("diff-view", cx));
    keys(keymap::CLOSE_TAB, cx);
    assert!(!is_shown("file-view", cx));
}

fn assert_tabs(
    workspace: &Entity<Workspace>,
    names: &[&str],
    active: &str,
    cx: &VisualTestContext,
) {
    workspace.read_with(cx, |workspace, _| {
        let root = workspace.project.as_ref().unwrap().root();
        let name = |view: &FileView| {
            let path = view.file.path.strip_prefix(root).unwrap();
            path.to_string_lossy().replace('\\', "/")
        };
        let files = &workspace.open_files;
        let open: Vec<_> = files.views().iter().map(name).collect();
        assert_eq!(open, names);
        assert_eq!(files.active().map(name).unwrap_or_default(), active);
    });
}

fn center(selector: &'static str, cx: &mut VisualTestContext) -> gpui::Point<Pixels> {
    cx.debug_bounds(selector).unwrap().center()
}

fn scroll_lines(cx: &mut VisualTestContext) {
    let position = center("file-view", cx);
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(-9000.))),
        ..Default::default()
    });
    cx.run_until_parked();
}
