use gpui::{Context, Empty, Pixels, UniformListScrollHandle, div, prelude::*, px};
use project::Project;

use crate::{
    chat_sidebar, entry_list,
    island::{self, MARGIN},
    reveal::Frame,
    workspace::Workspace,
};

pub const DEFAULT_WIDTH: Pixels = px(260.);
const MIN_WIDTH: Pixels = px(160.);
const MIN_MAIN_AREA_WIDTH: Pixels = px(200.);
const RESIZE_HANDLE_WIDTH: Pixels = px(12.);
pub const PADDING: Pixels = px(20.);

pub struct ResizeSidebar;

pub fn fit_width(width: Pixels, window_width: Pixels) -> Pixels {
    width
        .min(window_width - chat_sidebar::WIDTH - MIN_MAIN_AREA_WIDTH - MARGIN * 4.)
        .max(MIN_WIDTH)
}

pub fn render(
    project: &Project,
    width: Pixels,
    frame: Frame,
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
        .child(entry_list::render(
            project.entries().len(),
            frame,
            scroll,
            cx,
        ))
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
