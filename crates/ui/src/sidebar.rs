use gpui::{Context, Empty, Pixels, UniformListScrollHandle, div, prelude::*, px, uniform_list};
use project::{Entry, Project, Status};

use crate::{status_badge, theme, workspace::Workspace};

pub const DEFAULT_WIDTH: Pixels = px(260.);
pub const MARGIN: Pixels = px(8.);
const CORNER_RADIUS: Pixels = px(10.);
const MIN_WIDTH: Pixels = px(160.);
const MIN_MAIN_AREA_WIDTH: Pixels = px(200.);
const RESIZE_HANDLE_WIDTH: Pixels = px(12.);
const PADDING: Pixels = px(12.);
const INDENT: Pixels = px(14.);

pub struct ResizeSidebar;

pub fn fit_width(width: Pixels, window_width: Pixels) -> Pixels {
    width
        .min(window_width - MIN_MAIN_AREA_WIDTH - MARGIN)
        .max(MIN_WIDTH)
}

pub fn render(
    project: &Project,
    width: Pixels,
    scroll: &UniformListScrollHandle,
    cx: &mut Context<Workspace>,
) -> impl IntoElement + use<> {
    div()
        .debug_selector(|| "sidebar".into())
        .relative()
        .w(width)
        .my(MARGIN)
        .mr(MARGIN)
        .pb_2()
        .rounded(CORNER_RADIUS)
        .flex_none()
        .flex()
        .flex_col()
        .bg(theme::sidebar())
        .child(
            div()
                .px(PADDING)
                .pt_2()
                .pb_4()
                .font_weight(gpui::FontWeight::BOLD)
                .truncate()
                .child(project.name()),
        )
        .child(render_entries(project.entries().len(), scroll, cx))
        .child(render_resize_handle())
}

fn render_resize_handle() -> impl IntoElement {
    div()
        .id("resize-sidebar")
        .debug_selector(|| "resize-sidebar".into())
        .absolute()
        .top_0()
        .left(-RESIZE_HANDLE_WIDTH / 2.)
        .h_full()
        .w(RESIZE_HANDLE_WIDTH)
        .occlude()
        .cursor_col_resize()
        .on_drag(ResizeSidebar, |_, _, _, cx| cx.new(|_| Empty))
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
            let Some(project) = &workspace.project else {
                return Vec::new();
            };
            let visible = project.entries().iter().enumerate();
            visible
                .skip(range.start)
                .take(range.len())
                .map(|(index, entry)| render_entry(index, entry, project.status(entry), cx))
                .collect()
        }),
    )
    .track_scroll(scroll)
    .flex_1()
}

fn render_entry(
    index: usize,
    entry: &Entry,
    status: Option<Status>,
    cx: &mut Context<Workspace>,
) -> impl IntoElement + use<> {
    div()
        .id(index)
        .debug_selector(|| format!("entry-{index}"))
        .w_full()
        .flex()
        .items_center()
        .py_0p5()
        .pr(PADDING)
        .pl(PADDING + INDENT * entry.depth as f32)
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
                .when_some(status.filter(|_| !entry.is_directory), |name, status| {
                    name.text_color(theme::status(status))
                })
                .child(entry.name.clone()),
        )
        .children(
            status
                .filter(|_| !entry.is_expanded)
                .map(|status| status_badge::render(status, entry.is_directory).ml_2()),
        )
}

fn marker(entry: &Entry) -> &'static str {
    match (entry.is_directory, entry.is_expanded) {
        (true, true) => "▾",
        (true, false) => "▸",
        (false, _) => "",
    }
}
