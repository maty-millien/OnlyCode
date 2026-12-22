use gpui::{Div, FontWeight, div, prelude::*, px};
use project::Status;

use crate::theme;

const BADGE_SIZE: f32 = 16.;
const DOT_SIZE: f32 = 6.;
const BADGE_OPACITY: f32 = 0.15;

pub fn render(status: Status, is_directory: bool) -> Div {
    let slot = div()
        .size(px(BADGE_SIZE))
        .flex_none()
        .flex()
        .items_center()
        .justify_center();
    if is_directory {
        slot.child(render_dot(status))
    } else {
        render_letter(slot, status)
    }
}

fn render_dot(status: Status) -> Div {
    div()
        .debug_selector(|| "status-dot".into())
        .size(px(DOT_SIZE))
        .rounded_full()
        .bg(theme::status(status))
}

fn render_letter(slot: Div, status: Status) -> Div {
    let color = theme::status(status);
    slot.debug_selector(|| format!("status-{}", letter(status)))
        .rounded_sm()
        .bg(color.alpha(BADGE_OPACITY))
        .text_color(color)
        .text_size(px(10.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(letter(status))
}

fn letter(status: Status) -> &'static str {
    match status {
        Status::Added => "A",
        Status::Modified => "M",
        Status::Conflicted => "!",
    }
}
