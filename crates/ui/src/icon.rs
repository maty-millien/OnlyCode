use gpui::{Pixels, Svg, prelude::*, px, svg};

use crate::theme;

pub const SIZE: Pixels = px(16.);

pub fn render(name: &str, data: &[u8]) -> Svg {
    svg()
        .debug_selector(|| format!("icon-{name}"))
        .data(data)
        .size(SIZE)
        .flex_none()
        .text_color(theme::icon())
}
