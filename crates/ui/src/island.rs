use gpui::{Div, Pixels, div, prelude::*, px};

use crate::theme;

pub const MARGIN: Pixels = px(8.);
const CORNER_RADIUS: Pixels = px(10.);

pub fn render() -> Div {
    div()
        .relative()
        .my(MARGIN)
        .rounded(CORNER_RADIUS)
        .flex()
        .flex_col()
        .bg(theme::sidebar())
}
