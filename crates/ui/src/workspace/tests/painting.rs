use std::f32::consts::FRAC_PI_2;

use gpui::{AnyWindowHandle, WindowHandle};

use super::*;
use crate::painting::{PaintedApp, Painting, Sprite};

fn open(entry: usize, window: WindowHandle<Workspace>, app: &mut PaintedApp) -> Painting {
    let handle: AnyWindowHandle = window.into();
    let workspace = app.cx.update(|cx| window.entity(cx).unwrap());
    app.update(handle, |_, cx| {
        workspace.update(cx, |workspace, cx| workspace.open_entry(entry, cx));
    });
    app.paint(handle)
}

fn is_turned(sprite: &Sprite, turn: f32) -> bool {
    let (sin, cos) = (FRAC_PI_2 * turn).sin_cos();
    let expected = [[cos, -sin], [sin, cos]].as_flattened().to_vec();
    let actual = sprite.rotation.as_flattened();
    actual
        .iter()
        .zip(expected)
        .all(|(a, b)| (a - b).abs() < 0.01)
}

fn turned(painting: &Painting, turn: f32) -> usize {
    let icons = painting.sprites_of(theme::icon());
    icons.iter().filter(|icon| is_turned(icon, turn)).count()
}

#[test]
fn turns_chevrons_and_numbers_lines() {
    let folder = sample_folder();
    fs::write(folder.path().join("app/main.rs"), "a\n".repeat(10)).unwrap();
    commit(&folder);
    fs::write(folder.path().join("README.md"), "edited").unwrap();
    let mut app = PaintedApp::new();
    app.cx
        .update(|cx| crate::start(Some(folder.path().into()), cx));
    app.cx.run_until_parked();
    let window = app.cx.update(|cx| cx.windows()[0].downcast().unwrap());

    let painting = app.paint(window.into());
    let icons = painting.sprites_of(theme::icon()).len();
    assert!(icons > 0);
    assert_eq!(turned(&painting, 0.), icons);
    let painting = open(0, window, &mut app);
    assert_eq!([turned(&painting, 1.), turned(&painting, -1.)], [0, 0]);

    let painting = open(1, window, &mut app);
    let digits = painting.sprites_of(theme::line_number());
    assert_eq!(digits.len(), "12345678910".len());

    let workspace = app.cx.update(|cx| window.entity(cx).unwrap());
    app.update(window.into(), |_, cx| {
        workspace.update(cx, |workspace, cx| {
            let path = workspace.project.as_ref().unwrap().root().join("README.md");
            workspace.open_diff(&path, Start::First, cx);
        });
    });
    let painting = app.paint(window.into());
    assert_eq!([turned(&painting, 1.), turned(&painting, -1.)], [1, 1]);
}

#[test]
fn shows_icons_from_their_first_frame() {
    let folder = sample_folder();
    let mut app = PaintedApp::new();
    app.cx
        .update(|cx| crate::start(Some(folder.path().into()), cx));
    app.cx.run_until_parked();
    let window = app.cx.update(|cx| cx.windows()[0].downcast().unwrap());
    assert_eq!(app.paint(window.into()).image_count, 2);

    app.cx.update(|cx| {
        let workspace: Entity<Workspace> = window.entity(cx).unwrap();
        workspace.update(cx, |workspace, cx| workspace.open_entry(0, cx));
    });
    assert_eq!(app.paint_now(window.into()).image_count, 2);
}
