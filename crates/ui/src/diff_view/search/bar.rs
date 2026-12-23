use gpui::{Context, IntoElement, div, prelude::*, px};

use crate::diff_view::DiffView;
use crate::{
    button, entry_icon, icon,
    menu::{CloseSearch, FindNext, FindPrevious},
    theme,
};

const CLOSE: &[u8] = include_bytes!("../../../../../assets/icons/interface/x.svg");

pub fn render(view: &DiffView, cx: &mut Context<DiffView>) -> Option<impl IntoElement + use<>> {
    let query = view.search.query.clone()?;
    let count = view.search.matches.len();
    let current = view.search.current + usize::from(count > 0);
    let status = if query.is_empty() {
        String::new()
    } else {
        format!("{current} of {count}")
    };
    let input = div()
        .flex_1()
        .min_w_0()
        .flex()
        .items_center()
        .overflow_hidden()
        .child(query.clone())
        .child(div().flex_none().w(px(1.)).h(px(16.)).bg(theme::accent()))
        .when(query.is_empty(), |input| {
            input.child(
                div()
                    .pl_1()
                    .text_color(theme::line_number())
                    .child("Find in this diff"),
            )
        });
    Some(
        div()
            .debug_selector(|| format!("search-{current}-{count}"))
            .absolute()
            .top_0()
            .right(px(22.))
            .w(px(320.))
            .max_w_full()
            .occlude()
            .flex()
            .items_center()
            .gap_1()
            .px_3()
            .py_1()
            .rounded_md()
            .border_1()
            .border_color(theme::border())
            .bg(theme::background())
            .font_family(".SystemUIFont")
            .text_sm()
            .child(input)
            .child(
                div()
                    .flex_none()
                    .text_color(theme::line_number_on_change())
                    .child(status),
            )
            .child(
                button::render("previous-match", "Previous Match", &FindPrevious)
                    .on_click(cx.listener(|view, _, _, cx| view.go_to_match(-1, cx)))
                    .child(entry_icon::render_chevron(-1.)),
            )
            .child(
                button::render("next-match", "Next Match", &FindNext)
                    .on_click(cx.listener(|view, _, _, cx| view.go_to_match(1, cx)))
                    .child(entry_icon::render_chevron(1.)),
            )
            .child(
                button::render("close-search", "Close", &CloseSearch)
                    .on_click(cx.listener(|view, _, _, cx| view.close_search(cx)))
                    .child(icon::render("close-search", CLOSE)),
            ),
    )
}
