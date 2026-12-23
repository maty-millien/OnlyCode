use gpui::{Context, Div, Pixels, Stateful, div, prelude::*, px};

use super::column::Column;
use crate::diff_view::{
    DiffView,
    content::{Columns, Content},
    side::Side,
};
use crate::{
    checkbox::{self, Mark},
    code::Metrics,
    menu::ToggleReviewed,
    tooltip,
};

pub const CHECK_WIDTH: Pixels = px(24.);
const CONNECTOR_WIDTH: Pixels = px(24.);
const BUTTON_SIZE: Pixels = px(20.);

pub struct Gutter {
    pub width: Pixels,
    check_left: Pixels,
    check_column: Column,
}

impl Gutter {
    pub fn new(content: &Content, metrics: Metrics) -> Self {
        let column = |side| Column::new(content, side, metrics);
        let (check_left, side) = match content.columns() {
            Columns::Both => (column(Side::Old).width() + CONNECTOR_WIDTH, Side::New),
            Columns::Only(side) => (Pixels::ZERO, side),
        };
        let check_column = column(side);
        Self {
            width: check_left + CHECK_WIDTH + check_column.width(),
            check_left,
            check_column,
        }
    }

    pub fn render(
        &self,
        content: &Content,
        reviewed: &[bool],
        current: usize,
        cx: &mut Context<DiffView>,
    ) -> Div {
        let height = self.check_column.scroll.bounds().size.height;
        let is_visible = |top: Pixels| top > -BUTTON_SIZE && top < height;
        let mut gutter = div()
            .flex_none()
            .relative()
            .h_full()
            .overflow_hidden()
            .w(self.width);
        for (index, hunk) in content.flow.hunks.iter().enumerate() {
            let is_read = reviewed.get(index) == Some(&true);
            let top = self.check_column.top(hunk);
            if is_visible(top) {
                let check = render_check(index, is_read, index == current, cx);
                gutter = gutter.child(place(check, self.check_left, top));
            }
        }
        gutter
    }
}

fn place(button: Stateful<Div>, left: Pixels, top: Pixels) -> Stateful<Div> {
    let margin = (CHECK_WIDTH - BUTTON_SIZE) / 2.;
    button.absolute().top(top).left(left + margin)
}

fn render_check(
    index: usize,
    is_reviewed: bool,
    is_current: bool,
    cx: &mut Context<DiffView>,
) -> Stateful<Div> {
    let mark = Mark::new(usize::from(is_reviewed), 1);
    let label = if is_reviewed {
        "Mark as Unread"
    } else {
        "Mark as Reviewed"
    };
    checkbox::render(
        ("check", index),
        &format!("change-{index}"),
        mark,
        is_current,
    )
    .tooltip(tooltip::for_action(label, &ToggleReviewed))
    .on_click(cx.listener(move |view, _, _, cx| {
        view.toggle(index, cx);
    }))
}
