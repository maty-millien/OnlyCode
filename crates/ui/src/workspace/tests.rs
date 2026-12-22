use std::{fs, process::Command};

use gpui::{
    Entity, Modifiers, MouseButton, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext,
    point, px, size,
};
use tempfile::TempDir;

use super::*;
use crate::menu;

fn sample_folder() -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir(folder.path().join("src")).unwrap();
    fs::write(folder.path().join("src/main.rs"), "").unwrap();
    fs::write(folder.path().join("README.md"), "").unwrap();
    folder
}

fn open_window(
    folder: Option<PathBuf>,
    cx: &mut TestAppContext,
) -> (Entity<Workspace>, VisualTestContext) {
    cx.update(|cx| crate::start(folder, cx));
    cx.run_until_parked();
    let window = cx.windows().last().unwrap().downcast().unwrap();
    let workspace = window.root(cx).unwrap();
    (workspace, VisualTestContext::from_window(window.into(), cx))
}

fn click(selector: &'static str, cx: &mut VisualTestContext) {
    let bounds = cx.debug_bounds(selector).unwrap();
    cx.simulate_click(bounds.center(), Modifiers::default());
    cx.run_until_parked();
}

fn git(folder: &TempDir, arguments: &[&str]) {
    let mut command = Command::new("git");
    command.arg("-C").arg(folder.path()).args(arguments);
    assert!(command.output().unwrap().status.success());
}

fn drag_sidebar_to(x: Pixels, cx: &mut VisualTestContext) {
    let start = cx.debug_bounds("resize-sidebar").unwrap().center();
    let none = Modifiers::default();
    cx.simulate_mouse_down(start, MouseButton::Left, none);
    for x in [start.x - px(10.), x] {
        cx.simulate_mouse_move(point(x, start.y), MouseButton::Left, none);
    }
    cx.simulate_mouse_up(point(x, start.y), MouseButton::Left, none);
    cx.simulate_mouse_move(point(px(500.), start.y), None, none);
}

fn refresh_changes(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(changes::REFRESH_INTERVAL);
    cx.run_until_parked();
}

fn sidebar_width(cx: &mut VisualTestContext) -> Pixels {
    cx.debug_bounds("sidebar").unwrap().size.width
}

fn choose(folder: &TempDir, cx: &mut VisualTestContext) {
    cx.simulate_path_prompt_response(|_| Some(vec![folder.path().into()]));
    cx.run_until_parked();
}

fn names(workspace: &Entity<Workspace>, cx: &VisualTestContext) -> Vec<String> {
    workspace.read_with(cx, |workspace, _| {
        let entries = workspace.project.as_ref().map_or(&[][..], Project::entries);
        entries.iter().map(|entry| entry.name.clone()).collect()
    })
}

fn error(workspace: &Entity<Workspace>, cx: &VisualTestContext) -> Option<String> {
    workspace.read_with(cx, |workspace, _| workspace.error.clone())
}

#[gpui::test]
fn opens_a_folder_and_toggles_its_directories(cx: &mut TestAppContext) {
    let folder = sample_folder();
    let (workspace, window) = open_window(Some("/missing-folder".into()), cx);
    assert!(error(&workspace, &window).is_some());

    let (workspace, mut window) = open_window(None, cx);
    let cx = &mut window;
    let failure = Err(std::io::Error::other("no file picker").into());
    workspace.update(cx, |workspace, cx| workspace.open_choice(failure, cx));
    assert_eq!(error(&workspace, cx).as_deref(), Some("no file picker"));

    click("open-folder", cx);
    choose(&folder, cx);
    assert_eq!(error(&workspace, cx), None);
    assert!(cx.debug_bounds("open-folder").is_none());
    assert_eq!(names(&workspace, cx), ["src", "README.md"]);
    let window_width = cx.update(|window, _| window.viewport_size().width);
    assert_eq!(
        cx.debug_bounds("entry-0").unwrap().right(),
        window_width - sidebar::MARGIN
    );

    assert_eq!(sidebar_width(cx), sidebar::DEFAULT_WIDTH);
    let island = cx.debug_bounds("sidebar").unwrap();
    let window_height = cx.update(|window, _| window.viewport_size().height);
    assert_eq!(island.top(), sidebar::MARGIN);
    assert_eq!(island.bottom(), window_height - sidebar::MARGIN);
    let handle = cx.debug_bounds("resize-sidebar").unwrap();
    let sidebar_edge = cx.debug_bounds("sidebar").unwrap().left();
    assert_eq!(handle.center().x, sidebar_edge);
    drag_sidebar_to(window_width - px(400.), cx);
    assert_eq!(sidebar_width(cx), px(400.) - sidebar::MARGIN);
    drag_sidebar_to(window_width - px(20.), cx);
    assert_eq!(sidebar_width(cx), px(160.));
    drag_sidebar_to(px(10.), cx);
    assert_eq!(sidebar_width(cx), window_width - px(200.) - sidebar::MARGIN);
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.run_until_parked();
    assert_eq!(sidebar_width(cx), px(600.) - sidebar::MARGIN);
    let window_width = px(800.);

    let long_failure = Err(std::io::Error::other("long error ".repeat(100)).into());
    workspace.update(cx, |workspace, cx| workspace.open_choice(long_failure, cx));
    cx.run_until_parked();
    assert_eq!(
        cx.debug_bounds("entry-0").unwrap().right(),
        window_width - sidebar::MARGIN
    );

    click("entry-0", cx);
    assert_eq!(names(&workspace, cx), ["src", "main.rs", "README.md"]);

    cx.simulate_keystrokes(menu::OPEN_FOLDER_KEY);
    assert!(cx.did_prompt_for_paths());
    cx.simulate_path_prompt_response(|_| None);
    cx.run_until_parked();
    assert_eq!(names(&workspace, cx), ["src", "main.rs", "README.md"]);

    click("entry-0", cx);
    assert_eq!(names(&workspace, cx), ["src", "README.md"]);

    fs::remove_dir_all(folder.path().join("src")).unwrap();
    click("entry-0", cx);
    assert!(error(&workspace, cx).is_some());

    let long_folder = tempfile::tempdir().unwrap();
    for index in 0..500 {
        fs::write(long_folder.path().join(format!("{index}.txt")), "").unwrap();
    }
    cx.simulate_keystrokes(menu::OPEN_FOLDER_KEY);
    choose(&long_folder, cx);
    let position = cx.debug_bounds("entry-0").unwrap().center();
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(-3000.))),
        ..Default::default()
    });
    assert!(cx.debug_bounds("entry-0").is_none());

    cx.simulate_keystrokes(menu::OPEN_FOLDER_KEY);
    choose(&long_folder, cx);
    assert!(cx.debug_bounds("entry-0").is_some());

    let repository = sample_folder();
    git(&repository, &["init"]);
    git(&repository, &["add", "README.md", "src"]);
    cx.simulate_keystrokes(menu::OPEN_FOLDER_KEY);
    choose(&repository, cx);
    assert!(cx.debug_bounds("status-A").is_some());
    assert!(cx.debug_bounds("status-dot").is_some());
    click("entry-0", cx);
    assert!(cx.debug_bounds("status-dot").is_none());
    click("entry-0", cx);
    assert!(cx.debug_bounds("status-dot").is_some());

    let identity = ["-c", "user.name=a", "-c", "user.email=a"];
    let commit = ["-c", "commit.gpgsign=false", "commit", "-m", "first"];
    git(&repository, &[&identity[..], &commit[..]].concat());
    refresh_changes(cx);
    assert!(cx.debug_bounds("status-A").is_none());
    assert!(cx.debug_bounds("status-dot").is_none());

    fs::write(repository.path().join("README.md"), "edited").unwrap();
    refresh_changes(cx);
    assert!(cx.debug_bounds("status-M").is_some());
}
