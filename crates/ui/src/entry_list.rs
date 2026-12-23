use std::ops::Range;

use gpui::{
    Context, Div, Pixels, UniformListScrollHandle, Window, div, prelude::*, px, uniform_list,
};
use project::{Entry, Status};

use crate::{
    entry_icon, entry_name, file_icon, icon,
    reveal::Frame,
    sidebar::PADDING,
    theme,
    workspace::{Part, Workspace},
};

pub const ROW_HEIGHT: Pixels = px(26.5);
const CHEVRON_INSET: Pixels = px(4.);
const INDENT: Pixels = px(20.);
const NAME_GAP: Pixels = px(8.);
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
    let row = render_entry(index, entry, project.status(entry), workspace, frame, cx);
    Some(row.opacity(frame.opacity(index)))
}

fn render_entry(
    index: usize,
    entry: &Entry,
    status: Option<Status>,
    workspace: &Workspace,
    frame: Frame,
    cx: &mut Context<Workspace>,
) -> impl IntoElement + Styled + use<> {
    let is_open = workspace.is_open(&entry.path);
    let is_expanded = frame.is_expanded(index, entry.is_expanded);
    let full_name = workspace.visible_full_name(index);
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
        .when(is_open || full_name.is_some(), |row| row.bg(theme::hover()))
        .on_click(cx.listener(move |this, _, _, cx| this.open_entry(index, cx)))
        .on_hover(cx.listener(move |this, is_hovered: &bool, window, cx| {
            this.hover_name(index, Part::Row, *is_hovered, window, cx);
        }))
        .children((0..entry.depth).map(|level| render_guide(index, level)))
        .child(render_chevron_slot(
            entry,
            frame.turn(index, entry.is_expanded),
        ))
        .child(
            div()
                .flex_none()
                .mr(NAME_GAP)
                .child(entry_icon::render(entry, is_expanded, cx)),
        )
        .child(entry_name::render(index, &entry.name, status))
        .children(
            full_name.map(|max_width| {
                entry_name::render_full(index, &entry.name, status, max_width, cx)
            }),
        )
}

pub fn fitting_width(entry: &Entry, window: &Window) -> Pixels {
    let name_left = entry_left(entry.depth) + INDENT + file_icon::SIZE + NAME_GAP;
    name_left + entry_name::width(&entry.name, window) + PADDING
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
