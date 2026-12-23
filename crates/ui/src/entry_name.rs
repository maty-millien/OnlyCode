use gpui::{Context, Pixels, SharedString, Window, deferred, div, prelude::*, px, rems};
use project::Status;

use crate::{
    entry_list::ROW_HEIGHT,
    sidebar::ROW_MARGIN,
    theme,
    workspace::{Part, Workspace},
};

const FONT_SIZE: gpui::Rems = rems(0.875);
const FULL_NAME_INSET: Pixels = px(4.);

pub fn render(index: usize, name: &str, status: Option<Status>) -> impl IntoElement + use<> {
    div()
        .debug_selector(|| format!("name-{index}"))
        .flex_1()
        .min_w_0()
        .truncate()
        .when_some(status, |name, status| {
            name.debug_selector(|| format!("status-{index}-{status:?}"))
                .text_color(theme::status(status))
        })
        .child(name.to_owned())
}

pub fn render_full(
    index: usize,
    name: &str,
    status: Option<Status>,
    max_width: Pixels,
    cx: &mut Context<Workspace>,
) -> impl IntoElement + use<> {
    let label = div()
        .id("full-name")
        .debug_selector(|| "full-name".into())
        .absolute()
        .top_0()
        .right(FULL_NAME_INSET - ROW_MARGIN)
        .h(ROW_HEIGHT)
        .max_w(max_width)
        .px_2()
        .flex()
        .items_center()
        .rounded_md()
        .border_1()
        .border_color(theme::border())
        .bg(theme::hover())
        .shadow_md()
        .cursor_pointer()
        .block_mouse_except_scroll()
        .on_hover(cx.listener(move |this, is_hovered: &bool, window, cx| {
            this.hover_name(index, Part::Label, *is_hovered, window, cx);
        }))
        .on_click(cx.listener(move |this, _, _, cx| this.open_entry(index, cx)))
        .text_color(status.map_or(theme::text(), theme::status))
        .child(div().min_w_0().truncate().child(name.to_owned()));
    deferred(label)
}

pub fn width(name: &str, window: &Window) -> Pixels {
    let font_size = FONT_SIZE.to_pixels(window.rem_size());
    let style = window.text_style();
    let widths = name.chars().map(|character| {
        let run = style.to_run(character.len_utf8());
        let text = SharedString::from(character.to_string());
        let line = window
            .text_system()
            .shape_line(text, font_size, &[run], None);
        line.width
    });
    widths.sum()
}
