use super::*;
use crate::workspace::names::SHOW_DELAY;

const LONG_NAME: &str = "2026-08-03-a-very-long-name-that-does-not-fit.md";

fn open_names(count: usize, cx: &mut TestAppContext) -> (TempDir, VisualTestContext) {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("a.md"), "").unwrap();
    for index in 0..count {
        fs::write(folder.path().join(format!("{index}-{LONG_NAME}")), "").unwrap();
    }
    let (_, window) = open_window(Some(folder.path().into()), cx);
    (folder, window)
}

fn hover_entry(selector: &'static str, cx: &mut VisualTestContext) {
    hover(cx.debug_bounds(selector).unwrap().center(), cx);
}

fn wait(delay: Duration, cx: &mut VisualTestContext) {
    cx.executor().advance_clock(delay);
    cx.run_until_parked();
}

fn full_name(cx: &mut VisualTestContext) -> Option<gpui::Bounds<Pixels>> {
    cx.debug_bounds("full-name")
}

#[gpui::test]
fn shows_the_full_name_of_a_cut_name_on_hover(cx: &mut TestAppContext) {
    let (_folder, mut window) = open_names(2, cx);
    let cx = &mut window;

    hover_entry("entry-2", cx);
    wait(SHOW_DELAY, cx);
    assert!(full_name(cx).is_none());

    hover_entry("entry-0", cx);
    wait(SHOW_DELAY - Duration::from_millis(1), cx);
    assert!(full_name(cx).is_none());
    wait(Duration::from_millis(1), cx);
    let label = full_name(cx).unwrap();
    let row = cx.debug_bounds("entry-0").unwrap();
    let sidebar = cx.debug_bounds("sidebar").unwrap();
    assert!(label.left() < row.left() && label.right() < sidebar.right());
    assert_eq!([label.top(), label.bottom()], [row.top(), row.bottom()]);

    hover(point(label.left() + px(2.), label.center().y), cx);
    assert!(full_name(cx).is_some());
    let outside = cx.debug_bounds("sidebar").unwrap().origin - point(px(100.), px(0.));
    hover(outside, cx);
    assert!(full_name(cx).is_none());
    hover_entry("entry-1", cx);
    assert_eq!(full_name(cx).unwrap().top(), top("entry-1", cx));

    hover_entry("entry-2", cx);
    assert!(full_name(cx).is_none());
    wait(Duration::from_millis(200), cx);
    hover_entry("entry-1", cx);
    assert!(full_name(cx).is_none());
    wait(SHOW_DELAY, cx);
    assert!(full_name(cx).is_some());

    hover(outside, cx);
    assert!(full_name(cx).is_none());
    hover_entry("entry-1", cx);
    assert!(full_name(cx).is_some());

    cx.simulate_keystrokes("escape");
    assert!(full_name(cx).is_none());
    hover(
        cx.debug_bounds("entry-1").unwrap().center() + point(px(1.), px(0.)),
        cx,
    );
    wait(SHOW_DELAY, cx);
    assert!(full_name(cx).is_none());

    hover_entry("entry-0", cx);
    wait(SHOW_DELAY, cx);
    let label = full_name(cx).unwrap();
    cx.simulate_click(
        point(label.left() + px(2.), label.center().y),
        Modifiers::default(),
    );
    cx.run_until_parked();
    assert!(cx.debug_bounds("file-view").is_some());
    assert!(full_name(cx).is_none());
}

#[gpui::test]
fn hides_the_full_name_when_the_list_scrolls(cx: &mut TestAppContext) {
    let (_folder, mut window) = open_names(100, cx);
    let cx = &mut window;
    let position = cx.debug_bounds("entry-3").unwrap().center();
    hover(position, cx);
    wait(SHOW_DELAY, cx);
    assert!(full_name(cx).is_some());
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(-30.))),
        ..Default::default()
    });
    cx.run_until_parked();
    assert!(full_name(cx).is_none());
}

#[gpui::test]
fn fits_the_sidebar_to_the_visible_names(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    for index in 10..70 {
        fs::write(folder.path().join(format!("{index}-{LONG_NAME}")), "").unwrap();
    }
    let longest = format!("z-longest-{LONG_NAME}");
    fs::write(folder.path().join(&longest), "").unwrap();
    let (_, mut window) = open_window(Some(folder.path().into()), cx);
    let cx = &mut window;
    cx.simulate_resize(size(px(1600.), px(400.)));
    cx.run_until_parked();
    let handle = cx.debug_bounds("resize-sidebar").unwrap().center();
    let double_click = |cx: &mut VisualTestContext, position| {
        let modifiers = Modifiers::default();
        cx.simulate_mouse_down(position, MouseButton::Left, modifiers);
        cx.simulate_event(gpui::MouseUpEvent {
            position,
            button: MouseButton::Left,
            modifiers,
            click_count: 2,
        });
        cx.run_until_parked();
    };
    cx.simulate_click(handle, Modifiers::default());
    assert_eq!(sidebar_width(cx), sidebar::DEFAULT_WIDTH);

    double_click(cx, handle);
    let fitted = sidebar_width(cx);
    let name = cx.debug_bounds("name-0").unwrap();
    let text = format!("10-{LONG_NAME}");
    let text_width = cx.update(|window, _| crate::entry_name::width(&text, window));
    assert!(name.size.width >= text_width && name.size.width < text_width + px(1.));
    hover_entry("entry-0", cx);
    wait(SHOW_DELAY, cx);
    assert!(full_name(cx).is_none());

    let position = cx.debug_bounds("entry-3").unwrap().center();
    cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.), px(-10_000.))),
        ..Default::default()
    });
    cx.run_until_parked();
    let handle = cx.debug_bounds("resize-sidebar").unwrap().center();
    double_click(cx, handle);
    assert!(sidebar_width(cx) > fitted);
}

#[gpui::test]
fn keeps_the_full_name_inside_the_smallest_window(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("a".repeat(200)), "").unwrap();
    let (_, mut window) = open_window(Some(folder.path().into()), cx);
    let cx = &mut window;
    let smallest = crate::window_options::main_window().window_min_size;
    cx.simulate_resize(smallest.unwrap());
    cx.run_until_parked();
    hover_entry("entry-0", cx);
    wait(SHOW_DELAY, cx);
    let label = full_name(cx).unwrap();
    let width = smallest.unwrap().width;
    assert_eq!(label.size.width, width - crate::island::MARGIN * 2.);
    assert!(label.left() >= px(0.) && label.right() <= width);
}
