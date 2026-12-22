use gpui::{Context, UniformListScrollHandle, div, prelude::*, px, uniform_list};
use project::{Entry, Project};

use crate::{theme, workspace::Workspace};

const WIDTH: f32 = 260.;
const INDENT: f32 = 14.;

pub fn render(
    project: &Project,
    scroll: &UniformListScrollHandle,
    cx: &mut Context<Workspace>,
) -> impl IntoElement + use<> {
    div()
        .w(px(WIDTH))
        .h_full()
        .flex_none()
        .flex()
        .flex_col()
        .bg(theme::sidebar())
        .border_l_1()
        .border_color(theme::border())
        .child(
            div()
                .px_3()
                .py_2()
                .font_weight(gpui::FontWeight::BOLD)
                .truncate()
                .child(project.name()),
        )
        .child(render_entries(project.entries().len(), scroll, cx))
}

fn render_entries(
    count: usize,
    scroll: &UniformListScrollHandle,
    cx: &mut Context<Workspace>,
) -> impl IntoElement + use<> {
    uniform_list(
        "files",
        count,
        cx.processor(|workspace, range: std::ops::Range<usize>, _, cx| {
            let entries = workspace.project.as_ref().map_or(&[][..], Project::entries);
            let visible = entries.iter().enumerate();
            visible
                .skip(range.start)
                .take(range.len())
                .map(|(index, entry)| render_entry(index, entry, cx))
                .collect()
        }),
    )
    .track_scroll(scroll)
    .flex_1()
}

fn render_entry(
    index: usize,
    entry: &Entry,
    cx: &mut Context<Workspace>,
) -> impl IntoElement + use<> {
    div()
        .id(index)
        .debug_selector(|| format!("entry-{index}"))
        .w_full()
        .flex()
        .py_0p5()
        .pr_2()
        .pl(px(8. + INDENT * entry.depth as f32))
        .hover(|style| style.bg(theme::hover()))
        .when(entry.is_directory, |row| {
            row.cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_directory(index, cx)))
        })
        .child(div().w(px(16.)).flex_none().child(marker(entry)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .child(entry.name.clone()),
        )
}

fn marker(entry: &Entry) -> &'static str {
    match (entry.is_directory, entry.is_expanded) {
        (true, true) => "▾",
        (true, false) => "▸",
        (false, _) => "",
    }
}
