use super::*;

pub fn numbered(prefix: &str, count: usize) -> String {
    (0..count)
        .map(|line| format!("{prefix} {line}\n"))
        .collect()
}

pub fn commit(folder: &TempDir) {
    git(folder, &["init"]);
    git(folder, &["add", "."]);
    let identity = ["-c", "user.name=a", "-c", "user.email=a"];
    let commit = ["-c", "commit.gpgsign=false", "commit", "-m", "first"];
    git(folder, &[&identity[..], &commit[..]].concat());
}

pub fn draw(cx: &mut VisualTestContext) {
    for _ in 0..2 {
        next_frame(Duration::from_millis(16), cx);
    }
}

pub fn scroll(selector: &'static str, x: f32, y: f32, cx: &mut VisualTestContext) {
    let position = cx.debug_bounds(selector).unwrap().center();
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(x), px(y))),
        ..Default::default()
    });
    cx.run_until_parked();
}

pub fn is_shown(selector: &'static str, cx: &mut VisualTestContext) -> bool {
    cx.debug_bounds(selector).is_some()
}

pub fn open_changes(
    files: &[(&str, &str, &str)],
    width: f32,
    cx: &mut TestAppContext,
) -> (TempDir, VisualTestContext) {
    let folder = tempfile::tempdir().unwrap();
    let write = |file: &str, text: &str| fs::write(folder.path().join(file), text).unwrap();
    write("kept.md", "");
    for (file, old, _) in files.iter().filter(|(_, old, _)| !old.is_empty()) {
        write(file, old);
    }
    commit(&folder);
    for (file, _, new) in files {
        write(file, new);
    }
    let (_, mut window) = open_window(Some(folder.path().into()), cx);
    window.simulate_resize(size(px(width), px(600.)));
    press("show-Changes", &mut window);
    press("change-0", &mut window);
    draw(&mut window);
    (folder, window)
}

pub fn keys(keystrokes: &str, cx: &mut VisualTestContext) {
    let main = keymap::OPEN_FOLDER.trim_end_matches('o');
    cx.simulate_keystrokes(&keystrokes.replace("secondary-", main));
    draw(cx);
}
