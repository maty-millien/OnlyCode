use gpui::{AnyWindowHandle, Bounds, Entity, Rgba, size};

use super::{scrolling::Target, *};
use crate::painting::{PaintedApp, Painting};

const LINE_HEIGHT: Pixels = px(20.);
const GLYPH_WIDTH: Pixels = px(7.8);

struct Number {
    line: usize,
    digits: usize,
    right: Pixels,
    is_changed: bool,
}

fn open_diff(old: &str, new: &str, app: &mut PaintedApp) -> (Entity<DiffView>, AnyWindowHandle) {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("a.rs");
    fs::write(&path, old).unwrap();
    commit(&folder);
    fs::write(&path, new).unwrap();
    let window = app.cx.open_window(size(px(1000.), px(500.)), |_, cx| {
        show_everything(cx);
        let review = cx.new(|_| Review::default());
        cx.new(|cx| DiffView::new(path, review, Start::At(Target::Line(Side::New, 0.)), cx))
    });
    let window = window.unwrap();
    app.paint(window.into());
    let view = app.cx.update(|cx| window.entity(cx).unwrap());
    (view, window.into())
}

fn numbers(painting: &Painting, side: Side, pane: &Pane, other: &Pane) -> Vec<Number> {
    let (pane_bounds, other) = (pane.scroll().bounds(), other.scroll().bounds());
    let is_beside = |x: Pixels| match side {
        Side::Old => x > pane_bounds.right() && x < pane_bounds.right() + px(32.),
        Side::New => x < pane_bounds.left() && x > other.right() + px(56.),
    };
    let first = pane_bounds.top() + pane.scroll().offset().y;
    let on_change = theme::line_number_on_change();
    let mut numbers: Vec<Number> = Vec::new();
    let mut sprites = painting.sprites.clone();
    sprites.sort_by_key(|sprite| (sprite.bounds.top(), sprite.bounds.left()));
    for sprite in sprites {
        let is_changed = sprite.color == on_change.into();
        if !is_beside(sprite.bounds.left()) {
            continue;
        }
        assert!(is_changed || sprite.color == theme::line_number().into());
        let line = ((sprite.bounds.top() - first) / LINE_HEIGHT) as usize;
        let right = sprite.bounds.left() + GLYPH_WIDTH;
        match numbers.last_mut().filter(|number| number.line == line) {
            Some(number) => {
                number.digits += 1;
                number.right = right;
            }
            None => numbers.push(Number {
                line,
                digits: 1,
                right,
                is_changed,
            }),
        }
    }
    numbers
}

fn visible_lines(pane: &Pane) -> Vec<usize> {
    let (offset, height) = (pane.scroll().offset().y, pane.scroll().bounds().size.height);
    let is_visible = |line: &usize| {
        let top = offset + LINE_HEIGHT * *line as f32;
        top + LINE_HEIGHT > px(0.) && top < height
    };
    (0..pane.lines.len()).filter(is_visible).collect()
}

fn check_numbers(content: &Content, painting: &Painting) {
    let (old, new) = (&content.old, &content.new);
    let old_right = old.scroll().bounds().right() + px(24.);
    let new_right = new.scroll().bounds().left() - px(8.);
    for (side, pane, other, right) in [
        (Side::Old, old, new, old_right),
        (Side::New, new, old, new_right),
    ] {
        let numbers = numbers(painting, side, pane, other);
        let lines: Vec<_> = numbers.iter().map(|number| number.line).collect();
        assert_eq!(lines, visible_lines(pane));
        for number in numbers {
            let line = number.line;
            assert_eq!(number.digits, (line + 1).to_string().len(), "{line}");
            assert!((number.right - right).abs() < px(1.), "{line}");
            let is_changed = content.diff.hunks.iter().any(|hunk| match side {
                Side::Old => hunk.old.lines.contains(&line),
                Side::New => hunk.new.lines.contains(&line),
            });
            assert_eq!(number.is_changed, is_changed, "{line}");
        }
    }
}

fn shapes(shapes: &[(Bounds<Pixels>, gpui::Background)], color: Rgba) -> Vec<Bounds<Pixels>> {
    let shapes = shapes.iter().filter(|(_, it)| *it == color.into());
    shapes.map(|(bounds, _)| *bounds).collect()
}

fn check_connector(content: &Content, painting: &Painting, kind: ChangeKind) {
    let gutter = content.old.scroll().bounds().right()..content.new.scroll().bounds().left();
    let mut strips = shapes(&painting.quads, theme::change(kind, false));
    strips.retain(|strip| strip.left() >= gutter.start && strip.right() <= gutter.end);
    let [old, new] = strips[..] else {
        panic!("{strips:?}");
    };
    assert_eq!((old.left(), new.right()), (gutter.start, gutter.end));
    assert_eq!(old.size.width, px(32.));
    assert_eq!(new.left() - old.right(), px(24.));

    let line = [old, new].map(|strip| strip.center().y);
    let expected = [
        (old.top().min(new.top()), old.bottom().max(new.bottom())),
        (line[0].min(line[1]), line[0].max(line[1])),
    ];
    let paths = shapes(&painting.paths, theme::change(kind, false));
    assert_eq!(paths.len(), expected.len());
    for (path, (top, bottom)) in paths.iter().zip(expected) {
        assert!((path.left() - old.right()).abs() < px(0.1));
        assert!((path.right() - new.left()).abs() < px(0.1));
        assert!((path.top() - top).abs() <= px(0.6));
        assert!((path.bottom() - bottom).abs() <= px(0.6));
    }
}

#[test]
fn paints_numbers_and_connectors_between_the_sides() {
    let line = |line: usize| format!("let a{line} = {line};\n");
    let old: Vec<String> = (0..98).map(line).collect();
    let mut new = old.clone();
    new[2] = "let b = 2;\n".into();
    new.splice(60..60, (200..203).map(line));
    let mut app = PaintedApp::new();
    let (view, window) = open_diff(&old.concat(), &new.concat(), &mut app);

    let painting = app.paint(window);
    let check = |app: &mut PaintedApp, painting: &Painting, kind| {
        app.cx.update(|cx| {
            let content = view.read(cx).content().unwrap();
            check_numbers(content, painting);
            check_connector(content, painting, kind);
        });
    };
    check(&mut app, &painting, ChangeKind::Modified);
    let keywords = painting.sprites_of(theme::token(highlight::Token::Keyword));
    assert!(keywords.len() >= "let".len() * 20);

    app.update(window, |_, cx| {
        view.update(cx, |view, cx| {
            view.scrolling.scroll(point(px(0.), px(-1047.)));
            cx.notify();
        });
    });
    let painting = app.paint(window);
    check(&mut app, &painting, ChangeKind::Added);
}
