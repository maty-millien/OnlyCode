use std::path::Path;

use gpui::{Context, Div, Entity, FontWeight, div, prelude::*, px};

use crate::{diff_view::DiffView, entry_icon, file_view::FileView, theme, workspace::Workspace};

const UP: f32 = -1.;
const DOWN: f32 = 1.;

pub fn render(view: &FileView, root: &Path, cx: &mut Context<Workspace>) -> Div {
    let path = view.file.path.strip_prefix(root);
    let path = path.unwrap_or(&view.file.path).display().to_string();
    let changes = view.shown_diff().and_then(|diff| render_changes(diff, cx));
    let switch = view
        .diff
        .is_some()
        .then(|| render_switch(view.shows_diff, cx));
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap_4()
        .px_5()
        .pt(px(14.))
        .pb_2()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::BOLD)
                .child(path),
        )
        .children(changes)
        .children(switch)
}

fn render_changes(diff: &Entity<DiffView>, cx: &mut Context<Workspace>) -> Option<Div> {
    let count = diff.read(cx).change_count()?;
    let label = if count == 1 { "change" } else { "changes" };
    let count = div()
        .debug_selector(|| format!("changes-{count}"))
        .mr_1()
        .text_color(theme::line_number_on_change())
        .child(format!("{count} {label}"));
    Some(
        div()
            .flex_none()
            .flex()
            .items_center()
            .child(count)
            .child(render_arrow(
                "previous-change",
                UP,
                cx,
                Workspace::go_to_previous_change,
            ))
            .child(render_arrow(
                "next-change",
                DOWN,
                cx,
                Workspace::go_to_next_change,
            )),
    )
}

fn render_arrow(
    name: &'static str,
    turn: f32,
    cx: &mut Context<Workspace>,
    go: fn(&mut Workspace, &mut Context<Workspace>),
) -> impl IntoElement + use<> {
    div()
        .id(name)
        .debug_selector(|| name.into())
        .p_1()
        .rounded_md()
        .cursor_pointer()
        .hover(|style| style.bg(theme::hover()))
        .active(|style| style.bg(theme::border()))
        .on_click(cx.listener(move |this, _, _, cx| go(this, cx)))
        .child(entry_icon::render_chevron(turn))
}

fn render_switch(shows_diff: bool, cx: &mut Context<Workspace>) -> Div {
    div()
        .flex_none()
        .flex()
        .rounded_md()
        .bg(theme::background())
        .child(render_option("Diff", true, shows_diff, cx))
        .child(render_option("File", false, shows_diff, cx))
}

fn render_option(
    label: &'static str,
    is_diff: bool,
    shows_diff: bool,
    cx: &mut Context<Workspace>,
) -> impl IntoElement + use<> {
    div()
        .id(label)
        .debug_selector(|| format!("show-{label}"))
        .px_3()
        .py(px(2.))
        .rounded_md()
        .cursor_pointer()
        .map(|option| {
            if is_diff == shows_diff {
                option.bg(theme::border())
            } else {
                option.text_color(theme::line_number_on_change())
            }
        })
        .on_click(cx.listener(move |this, _, _, cx| this.show_diff(is_diff, cx)))
        .child(label)
}
