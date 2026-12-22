use gpui::{Context, Empty, Pixels, UniformListScrollHandle, div, prelude::*, px, uniform_list};
use project::{Entry, Project, Status};

use crate::{
    chat_sidebar, entry_icon, icon,
    island::{self, MARGIN},
    status_badge, theme,
    workspace::Workspace,
};

pub const DEFAULT_WIDTH: Pixels = px(260.);
const MIN_WIDTH: Pixels = px(160.);
const MIN_MAIN_AREA_WIDTH: Pixels = px(200.);
const RESIZE_HANDLE_WIDTH: Pixels = px(12.);
const PADDING: Pixels = px(20.);
const CHEVRON_INSET: Pixels = px(4.);
const INDENT: Pixels = px(20.);
const GUIDE_WIDTH: Pixels = px(1.);

pub struct ResizeSidebar;

pub fn fit_width(width: Pixels, window_width: Pixels) -> Pixels {
    width
        .min(window_width - chat_sidebar::WIDTH - MIN_MAIN_AREA_WIDTH - MARGIN * 4.)
        .max(MIN_WIDTH)
}

pub fn render(
    project: &Project,
    width: Pixels,
    scroll: &UniformListScrollHandle,
    cx: &mut Context<Workspace>,
) -> impl IntoElement + use<> {
    island::render()
        .w(width)
        .flex_none()
        .debug_selector(|| "sidebar".into())
        .mr(MARGIN)
        .pb_4()
        .child(
            div()
                .px(PADDING)
                .pt(px(14.))
                .pb(px(8.))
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
                .map(|(index, entry)| {
                    let is_open = workspace.is_open(&entry.path);
                    render_entry(index, entry, project.status(entry), is_open, cx)
                })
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
    is_open: bool,
    cx: &mut Context<Workspace>,
) -> impl IntoElement + use<> {
    div()
        .id(index)
        .debug_selector(|| format!("entry-{index}"))
        .relative()
        .w_full()
        .flex()
        .items_center()
        .py_0p5()
        .pr(PADDING)
        .pl(entry_left(entry.depth))
        .hover(|style| style.bg(theme::hover()))
        .cursor_pointer()
        .when(is_open, |row| row.bg(theme::hover()))
        .on_click(cx.listener(move |this, _, _, cx| this.open_entry(index, cx)))
        .children((0..entry.depth).map(|level| render_guide(index, level)))
        .child(render_chevron_slot(entry))
        .child(
            div()
                .flex_none()
                .mr_2()
                .child(entry_icon::render(entry, cx)),
        )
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

fn entry_left(depth: usize) -> Pixels {
    PADDING - CHEVRON_INSET + INDENT * depth as f32
}

fn render_chevron_slot(entry: &Entry) -> impl IntoElement + use<> {
    div().w(INDENT).flex_none().children(
        entry
            .is_directory
            .then(|| entry_icon::render_chevron(entry.is_expanded)),
    )
}

fn render_guide(index: usize, level: usize) -> impl IntoElement {
    div()
        .debug_selector(|| format!("guide-{index}-{level}"))
        .absolute()
        .top_0()
        .left(entry_left(level) + (icon::SIZE - GUIDE_WIDTH) / 2.)
        .w(GUIDE_WIDTH)
        .h_full()
        .bg(theme::border())
}
