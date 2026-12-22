use std::ops::Range;

use gpui::{Context, Div, Pixels, UniformListScrollHandle, div, prelude::*, px, uniform_list};
use project::{Entry, Status};

use crate::{entry_icon, icon, reveal::Frame, sidebar::PADDING, theme, workspace::Workspace};

pub const ROW_HEIGHT: Pixels = px(26.5);
const CHEVRON_INSET: Pixels = px(4.);
const INDENT: Pixels = px(20.);
const GUIDE_WIDTH: Pixels = px(1.);

pub fn render(
    count: usize,
    frame: Frame,
    scroll: &UniformListScrollHandle,
    cx: &mut Context<Workspace>,
) -> impl IntoElement + use<> {
    uniform_list(
        "files",
        count,
        cx.processor(move |workspace, slots: Range<usize>, _, cx| {
            slots
                .map(|slot| render_slot(slot, frame, workspace, cx))
                .collect()
        }),
    )
    .track_scroll(scroll)
    .flex_1()
}

fn render_slot(
    slot: usize,
    frame: Frame,
    workspace: &Workspace,
    cx: &mut Context<Workspace>,
) -> Div {
    let (index, shift) = frame.row(slot);
    let row = render_row(index, frame, workspace, cx);
    let partial = frame.partial_row(slot).and_then(|(index, height)| {
        let row = render_row(index, frame, workspace, cx)?;
        Some(render_partial(row, ROW_HEIGHT * height))
    });
    div()
        .relative()
        .w_full()
        .h(ROW_HEIGHT)
        .children(row.map(|row| div().relative().top(ROW_HEIGHT * shift).child(row)))
        .children(partial)
}

fn render_partial(row: impl IntoElement, height: Pixels) -> Div {
    div()
        .debug_selector(|| "partial-row".into())
        .absolute()
        .top_full()
        .w_full()
        .h(height)
        .overflow_hidden()
        .child(row)
}

fn render_row(
    index: usize,
    frame: Frame,
    workspace: &Workspace,
    cx: &mut Context<Workspace>,
) -> Option<impl IntoElement + use<>> {
    let project = workspace.project.as_ref()?;
    let entry = project.entries().get(index)?;
    let is_open = workspace.is_open(&entry.path);
    let row = render_entry(index, entry, project.status(entry), is_open, frame, cx);
    Some(row.opacity(frame.opacity(index)))
}

fn render_entry(
    index: usize,
    entry: &Entry,
    status: Option<Status>,
    is_open: bool,
    frame: Frame,
    cx: &mut Context<Workspace>,
) -> impl IntoElement + Styled + use<> {
    let is_expanded = frame.is_expanded(index, entry.is_expanded);
    div()
        .id(index)
        .debug_selector(|| format!("entry-{index}"))
        .relative()
        .w_full()
        .h(ROW_HEIGHT)
        .flex()
        .items_center()
        .pr(PADDING)
        .pl(entry_left(entry.depth))
        .hover(|style| style.bg(theme::hover()))
        .cursor_pointer()
        .when(is_open, |row| row.bg(theme::hover()))
        .on_click(cx.listener(move |this, _, _, cx| this.open_entry(index, cx)))
        .children((0..entry.depth).map(|level| render_guide(index, level)))
        .child(render_chevron_slot(
            entry,
            frame.turn(index, entry.is_expanded),
        ))
        .child(
            div()
                .flex_none()
                .mr_2()
                .child(entry_icon::render(entry, is_expanded, cx)),
        )
        .child(render_name(index, entry, status))
}

fn render_name(index: usize, entry: &Entry, status: Option<Status>) -> impl IntoElement + use<> {
    div()
        .flex_1()
        .min_w_0()
        .truncate()
        .when_some(status, |name, status| {
            name.debug_selector(|| format!("status-{index}-{status:?}"))
                .text_color(theme::status(status))
        })
        .child(entry.name.clone())
}

fn entry_left(depth: usize) -> Pixels {
    PADDING - CHEVRON_INSET + INDENT * depth as f32
}

fn render_chevron_slot(entry: &Entry, turn: f32) -> impl IntoElement + use<> {
    let chevron = entry.is_directory.then(|| entry_icon::render_chevron(turn));
    div().w(INDENT).flex_none().children(chevron)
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
