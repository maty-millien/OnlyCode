use std::ops::Range;

use gpui::{Bounds, Hsla, PathBuilder, Pixels, Window, fill, point, px};

const CURVE: f32 = 0.3;

pub struct Edge {
    pub x: Pixels,
    pub top: Pixels,
    pub bottom: Pixels,
}

pub fn paint_row(x: Range<Pixels>, edge: &Edge, color: Hsla, window: &mut Window) {
    let bounds = Bounds::from_corners(point(x.start, edge.top), point(x.end, edge.bottom));
    window.paint_quad(fill(bounds, color));
}

pub fn paint_connector(old: &Edge, new: &Edge, color: Hsla, window: &mut Window) {
    let bend = (new.x - old.x) * CURVE;
    let (left, right) = (old.x + bend, new.x - bend);
    let mut shape = PathBuilder::fill();
    shape.move_to(point(old.x, old.top));
    shape.cubic_bezier_to(
        point(new.x, new.top),
        point(left, old.top),
        point(right, new.top),
    );
    shape.line_to(point(new.x, new.bottom));
    shape.cubic_bezier_to(
        point(old.x, old.bottom),
        point(right, new.bottom),
        point(left, old.bottom),
    );
    shape.close();
    let mut line = PathBuilder::stroke(px(1.));
    let middle = |edge: &Edge| (edge.top + edge.bottom) / 2.;
    line.move_to(point(old.x, middle(old)));
    line.cubic_bezier_to(
        point(new.x, middle(new)),
        point(left, middle(old)),
        point(right, middle(new)),
    );
    for path in [shape.build(), line.build()].into_iter().flatten() {
        window.paint_path(path, color);
    }
}
