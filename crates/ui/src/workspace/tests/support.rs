mod diffs;

use gpui::OwnedMenuItem;

use super::*;
pub use diffs::*;

pub fn sample_folder() -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir(folder.path().join("app")).unwrap();
    fs::write(folder.path().join("app/main.rs"), "").unwrap();
    fs::write(folder.path().join("README.md"), "").unwrap();
    folder
}

pub fn open_window(
    folder: Option<PathBuf>,
    cx: &mut TestAppContext,
) -> (Entity<Workspace>, VisualTestContext) {
    cx.update(|cx| crate::start(folder, cx));
    cx.run_until_parked();
    let window = cx.windows().last().unwrap().downcast().unwrap();
    let workspace = window.root(cx).unwrap();
    (workspace, VisualTestContext::from_window(window.into(), cx))
}

pub fn press(selector: &'static str, cx: &mut VisualTestContext) {
    let bounds = cx.debug_bounds(selector).unwrap();
    cx.simulate_click(bounds.center(), Modifiers::default());
    cx.run_until_parked();
}

pub fn click(selector: &'static str, cx: &mut VisualTestContext) {
    press(selector, cx);
    next_frame(Duration::from_millis(200), cx);
}

pub fn hover(position: gpui::Point<Pixels>, cx: &mut VisualTestContext) {
    cx.simulate_mouse_move(position, None, Modifiers::default());
    cx.run_until_parked();
}

pub fn next_frame(delay: Duration, cx: &mut VisualTestContext) -> usize {
    cx.executor().advance_clock(delay);
    let count = cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    count
}

pub fn top(selector: &'static str, cx: &mut VisualTestContext) -> Pixels {
    cx.debug_bounds(selector).unwrap().top()
}

pub fn git(folder: &TempDir, arguments: &[&str]) {
    let mut command = Command::new("git");
    command.arg("-C").arg(folder.path()).args(arguments);
    assert!(command.output().unwrap().status.success());
}

pub fn drag_sidebar_to(x: Pixels, cx: &mut VisualTestContext) {
    let start = cx.debug_bounds("resize-sidebar").unwrap().center();
    let none = Modifiers::default();
    cx.simulate_mouse_down(start, MouseButton::Left, none);
    for x in [start.x - px(10.), x] {
        cx.simulate_mouse_move(point(x, start.y), MouseButton::Left, none);
    }
    cx.simulate_mouse_up(point(x, start.y), MouseButton::Left, none);
    cx.simulate_mouse_move(point(px(500.), start.y), None, none);
}

pub fn refresh_changes(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(changes::REFRESH_INTERVAL);
    cx.run_until_parked();
}

pub fn sidebar_width(cx: &mut VisualTestContext) -> Pixels {
    cx.debug_bounds("sidebar").unwrap().size.width
}

pub fn choose(folder: &TempDir, cx: &mut VisualTestContext) {
    cx.simulate_path_prompt_response(|_| Some(vec![folder.path().into()]));
    cx.run_until_parked();
}

pub fn use_icon_pack(name: &str, cx: &mut VisualTestContext) {
    let name = name.to_owned();
    cx.dispatch_action(menu::UseIconPack { name });
    cx.run_until_parked();
}

pub fn checked_icon_packs(cx: &mut VisualTestContext) -> Vec<String> {
    let menus = cx.update(|_, cx| cx.get_menus()).unwrap();
    let view = menus.into_iter().find(|menu| menu.name == "View").unwrap();
    let Some(OwnedMenuItem::Submenu(packs)) = view.items.into_iter().next() else {
        return Vec::new();
    };
    let items = packs.items.into_iter().filter_map(|item| match item {
        OwnedMenuItem::Action { name, checked, .. } => checked.then_some(name),
        _ => None,
    });
    items.collect()
}

pub fn names(workspace: &Entity<Workspace>, cx: &VisualTestContext) -> Vec<String> {
    workspace.read_with(cx, |workspace, _| {
        let entries = workspace.project.as_ref().map_or(&[][..], Project::entries);
        entries.iter().map(|entry| entry.name.clone()).collect()
    })
}

pub fn error(workspace: &Entity<Workspace>, cx: &VisualTestContext) -> Option<String> {
    workspace.read_with(cx, |workspace, _| workspace.error.clone())
}

pub fn highlights(
    workspace: &Entity<Workspace>,
    cx: &VisualTestContext,
) -> Vec<Vec<(String, Token)>> {
    workspace.read_with(cx, |workspace, _| {
        let view = workspace.open_files.active().unwrap();
        let lines = view.file.lines.iter().zip(&view.highlights);
        lines
            .map(|(line, spans)| {
                let spans = spans.iter().cloned();
                spans
                    .map(|(range, token)| (line[range].to_owned(), token))
                    .collect()
            })
            .collect()
    })
}
