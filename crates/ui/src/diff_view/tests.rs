mod painting;

use std::{fs, process::Command};

use gpui::{Entity, Pixels, Rgba, ScrollDelta, TestAppContext, VisualTestContext, point, px};
use project::ChangeKind;
use tempfile::TempDir;

use super::*;
use crate::theme;

fn git(folder: &TempDir, arguments: &[&str]) {
    let mut command = Command::new("git");
    command.arg("-C").arg(folder.path()).args(arguments);
    assert!(command.output().unwrap().status.success());
}

fn commit(folder: &TempDir) {
    git(folder, &["init"]);
    git(folder, &["add", "a.rs"]);
    let identity = ["-c", "user.name=a", "-c", "user.email=a"];
    let commit = ["-c", "commit.gpgsign=false", "commit", "-m", "first"];
    git(folder, &[&identity[..], &commit[..]].concat());
}

pub fn show_everything(cx: &mut gpui::App) {
    crate::settings::change(cx, |settings| {
        settings.wraps_lines = false;
        settings.folds_lines = false;
    });
}

fn colored(view: &Entity<DiffView>, side: Side, cx: &VisualTestContext) -> Vec<bool> {
    view.read_with(cx, |view, _| {
        view.content().unwrap().pane(side).colored_lines()
    })
}

fn painted(color: Rgba, cx: &mut VisualTestContext) -> Vec<(Pixels, Pixels)> {
    let (quads, scale) = cx.update(|window, _| (window.painted_quads(), window.scale_factor()));
    let quads = quads.iter().filter(|quad| quad.background == color.into());
    quads
        .map(|quad| {
            let bounds = quad.bounds.map(|value| px(value.0 / scale));
            (bounds.top(), bounds.bottom())
        })
        .collect()
}

#[gpui::test]
fn colors_and_scrolls_both_sides(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.rs");
    let long = format!("let a = \"{}\";", "a".repeat(500));
    fs::write(&path, format!("let a = 1;\na\na\n{long}\n")).unwrap();
    commit(&folder);
    fs::write(&path, format!("let a = 2;\na\na\n{long}\nlet b = 3;\n")).unwrap();

    cx.update(show_everything);
    let review = cx.new(|_| Review::default());
    let (view, cx) =
        cx.add_window_view(|_, cx| DiffView::new(path.clone(), review.clone(), Start::First, cx));
    cx.run_until_parked();
    assert_eq!(colored(&view, Side::Old, cx), [true, false, false, true]);
    assert_eq!(
        colored(&view, Side::New, cx),
        [true, false, false, true, true]
    );

    let pale = |kind| theme::pale_change(kind, false);
    let strong = |kind| theme::change(kind, false);
    let changed = cx.debug_bounds("new-line-0").unwrap();
    let added = cx.debug_bounds("new-line-4").unwrap();
    let after_the_end = cx.debug_bounds("old-line-3").unwrap().bottom();
    let modified = [(changed.top(), changed.bottom()); 2];
    assert_eq!(painted(pale(ChangeKind::Modified), cx), modified);
    assert_eq!(painted(strong(ChangeKind::Modified), cx), [modified[0]; 4]);
    assert_eq!(
        painted(pale(ChangeKind::Added), cx),
        [(added.top(), added.bottom())]
    );
    let insertion = (after_the_end, after_the_end + px(2.));
    assert_eq!(
        painted(strong(ChangeKind::Added), cx),
        [insertion, insertion, (added.top(), added.bottom())]
    );

    let check = cx.debug_bounds("check-change-0-Empty").unwrap();
    assert_eq!(check.top(), changed.top());
    cx.simulate_click(check.center(), Default::default());
    assert!(cx.debug_bounds("check-change-0-Full").is_some());
    let reviewed = theme::pale_change(ChangeKind::Modified, true);
    assert_eq!(painted(reviewed, cx), modified);
    assert_eq!(painted(pale(ChangeKind::Added), cx).len(), 1);

    let line = cx.debug_bounds("old-line-1").unwrap();
    cx.simulate_event(ScrollEvent {
        position: point(line.left() + px(10.), line.center().y),
        delta: ScrollDelta::Pixels(point(px(-100.), px(0.))),
        ..Default::default()
    });
    cx.run_until_parked();
    let moved = cx.debug_bounds("old-line-1").unwrap().left();
    assert_eq!(moved, line.left() - px(100.));

    fs::write(&path, format!("let a = 2;\nlet c = 4;\na\n{long}\n")).unwrap();
    let diff = project::FileDiff::read(&path, Whitespace::Compared);
    view.update(cx, |view, cx| view.show(diff, cx));
    assert_eq!(colored(&view, Side::New, cx), [true, false, false, true]);
    view.update(cx, DiffView::refresh);
    cx.run_until_parked();
    assert_eq!(colored(&view, Side::New, cx), [true, true, false, true]);
}
