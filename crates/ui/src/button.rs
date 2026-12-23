use gpui::{Action, Div, Stateful, div, prelude::*};

use crate::{theme, tooltip};

pub fn render(name: &'static str, label: &'static str, action: &dyn Action) -> Stateful<Div> {
    div()
        .id(name)
        .debug_selector(|| name.into())
        .flex_none()
        .p_1()
        .rounded_md()
        .cursor_pointer()
        .hover(|style| style.bg(theme::hover()))
        .active(|style| style.bg(theme::border()))
        .tooltip(tooltip::for_action(label, action))
}
