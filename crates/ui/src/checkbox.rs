use gpui::{Div, ElementId, Stateful, div, prelude::*, px};

use crate::{icon, theme};

const CHECK: &[u8] = include_bytes!("../../../assets/icons/interface/check.svg");
const MINUS: &[u8] = include_bytes!("../../../assets/icons/interface/minus.svg");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Empty,
    Partial,
    Full,
}

impl Mark {
    pub fn new(checked: usize, count: usize) -> Self {
        match checked {
            0 => Self::Empty,
            checked if checked < count => Self::Partial,
            _ => Self::Full,
        }
    }
}

pub fn render(id: impl Into<ElementId>, name: &str, mark: Mark, is_current: bool) -> Stateful<Div> {
    let mark_icon = match mark {
        Mark::Empty => None,
        Mark::Partial => Some(icon::render("minus", MINUS).text_color(theme::accent())),
        Mark::Full => Some(icon::render("check", CHECK).text_color(theme::background())),
    };
    let selector = format!("check-{name}-{mark:?}");
    let border = if is_current || mark != Mark::Empty {
        theme::accent()
    } else {
        theme::line_number()
    };
    let square = div()
        .size(px(14.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .border_1()
        .border_color(border)
        .bg(if mark == Mark::Full {
            theme::accent()
        } else {
            theme::sidebar()
        })
        .children(mark_icon.map(|icon| icon.size(px(12.))));
    div()
        .id(id)
        .debug_selector(|| selector)
        .flex_none()
        .size(px(20.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .child(square)
}
