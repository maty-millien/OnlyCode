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
    icon,
    menu::{RevertChange, ToggleReviewed},
    theme, tooltip,
};

pub const CHECK_WIDTH: Pixels = px(24.);
const REVERT_WIDTH: Pixels = px(24.);
const BUTTON_SIZE: Pixels = px(20.);
const ARROW: &[u8] = include_bytes!("../../../../../assets/icons/interface/arrow-right.svg");

pub struct Gutter {
    pub width: Pixels,
    check_left: Pixels,
    revert_left: Option<Pixels>,
    check_column: Column,
    revert_column: Column,
}

impl Gutter {
    pub fn new(content: &Content, metrics: Metrics) -> Self {
        let column = |side| Column::new(content, side, metrics);
        let can_revert = content.can_revert();
        match content.columns() {
            Columns::Both => {
                let old = column(Side::Old).width();
                let check_left = old + REVERT_WIDTH;
                Self {
                    width: check_left + CHECK_WIDTH + column(Side::New).width(),
                    check_left,
                    revert_left: can_revert.then_some(old),
                    check_column: column(Side::New),
                    revert_column: column(Side::Old),
                }
            }
            Columns::Only(side) => {
                let revert = if can_revert {
                    REVERT_WIDTH
                } else {
                    Pixels::ZERO
                };
                Self {
                    width: CHECK_WIDTH + revert + column(side).width(),
                    check_left: Pixels::ZERO,
                    revert_left: can_revert.then_some(CHECK_WIDTH),
                    check_column: column(side),
                    revert_column: column(side),
                }
            }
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
            let top = self.revert_column.top(hunk);
            if let Some(left) = self.revert_left.filter(|_| is_visible(top)) {
                gutter = gutter.child(place(render_revert(index, cx), left, top));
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

fn render_revert(index: usize, cx: &mut Context<DiffView>) -> Stateful<Div> {
    div()
        .id(("revert", index))
        .debug_selector(|| format!("revert-{index}"))
        .size(BUTTON_SIZE)
        .flex()
        .items_center()
        .justify_center()
        .rounded_md()
        .cursor_pointer()
        .hover(|style| style.bg(theme::border()))
        .tooltip(tooltip::for_action("Revert Change", &RevertChange))
        .on_click(cx.listener(move |view, _, _, cx| view.revert(index, cx)))
        .child(icon::render("revert", ARROW).size(px(14.)))
}
