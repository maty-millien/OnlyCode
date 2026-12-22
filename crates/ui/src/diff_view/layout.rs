use gpui::{Context, Div, SharedString, div, prelude::*};

use super::{Content, DiffView, blocks::Blocks};
use crate::theme;

pub fn render_message(message: SharedString) -> Div {
    div()
        .debug_selector(|| "diff-message".into())
        .px_5()
        .font_family(".SystemUIFont")
        .text_sm()
        .text_color(theme::line_number_on_change())
        .child(message)
}

pub fn render_panes(content: &Content, cx: &mut Context<DiffView>) -> Div {
    let blocks = Blocks::new(content);
    let gutter = blocks.gutter_width();
    div()
        .relative()
        .flex()
        .on_scroll(cx.listener(DiffView::scroll))
        .child(blocks.render())
        .child(content.old.render(cx))
        .child(div().flex_none().w(gutter))
        .child(content.new.render(cx))
}
