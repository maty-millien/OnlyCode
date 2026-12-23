use gpui::{
    Bounds, Context, IntoElement, MouseButton, Pixels, Window, canvas, div, fill, point,
    prelude::*, px, size,
};
use std::rc::Rc;

use crate::diff_view::{DiffView, content::Content, selection::selecting::Drag};
use crate::theme;

pub const WIDTH: Pixels = px(10.);
const MARK_WIDTH: Pixels = px(5.);
const MIN_MARK: Pixels = px(3.);

pub fn render(
    content: &Content,
    reviewed: Rc<[bool]>,
    (position, height): (f32, f32),
    cx: &mut Context<DiffView>,
) -> impl IntoElement + use<> {
    let total = content.flow.alignment.total.max(height).max(1.);
    let hunks = content.flow.hunks.iter().enumerate();
    let marks: Vec<_> = hunks
        .map(|(index, hunk)| (content.flow.alignment.change(index), hunk.kind))
        .collect();
    let shows_thumb = total > height;
    let paint = move |bounds: Bounds<Pixels>, _, window: &mut Window, _: &mut gpui::App| {
        let mut paint = |start: f32, end: f32, width: Pixels, color: gpui::Rgba| {
            let length = (bounds.size.height * ((end - start) / total)).max(MIN_MARK);
            let origin = bounds.origin + point(WIDTH - width, bounds.size.height * (start / total));
            window.paint_quad(fill(Bounds::new(origin, size(width, length)), color));
        };
        if shows_thumb {
            paint(position, position + height, WIDTH, theme::border());
        }
        for (index, (rows, kind)) in marks.iter().enumerate() {
            let is_read = reviewed.get(index) == Some(&true);
            paint(
                rows.start,
                rows.end,
                MARK_WIDTH,
                theme::mark(*kind, is_read),
            );
        }
    };
    div()
        .id("overview")
        .debug_selector(|| "overview".into())
        .flex_none()
        .w(WIDTH)
        .h_full()
        .cursor_pointer()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|view, event: &gpui::MouseDownEvent, _, cx| {
                view.drag = Some(Drag::Overview);
                view.scroll_overview(event.position.y, cx);
            }),
        )
        .child(canvas(|_, _, _| {}, paint).size_full())
}

impl DiffView {
    pub(in crate::diff_view) fn scroll_overview(&mut self, y: Pixels, cx: &mut Context<Self>) {
        let Some(content) = self.content() else {
            return;
        };
        let height = self.scrolling.height();
        let total = content.flow.alignment.total.max(height);
        let progress = (y - self.scrolling.viewport.top()) / self.scrolling.viewport.height();
        self.scrolling.scroll_to(progress * total - height / 2.);
        cx.notify();
    }
}
