use std::ops::Range;

use gpui::{
    Context, Div, Pixels, Stateful, UniformListScrollHandle, Window, div, prelude::*, px,
    uniform_list,
};
use project::{Entry, Status};

use crate::{
    entry_icon, entry_name, file_icon,
    reveal::Frame,
    sidebar::{ROW_MARGIN, ROW_PADDING},
    theme,
    workspace::{Part, Workspace},
};

pub const ROW_HEIGHT: Pixels = px(26.5);
const INDENT: Pixels = px(28.);
const NAME_GAP: Pixels = px(8.);
const GUIDE_WIDTH: Pixels = px(1.);
const GUIDE_GAP: Pixels = px(4.);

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
    .px(ROW_MARGIN)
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
    let guides = render_guides(index, project.entries());
    let row = render_entry(index, entry, project.status(entry), workspace, frame, cx);
    let row = row.children(guides);
    Some(row.opacity(frame.opacity(index)))
}

fn render_entry(
    index: usize,
    entry: &Entry,
    status: Option<Status>,
    workspace: &Workspace,
    frame: Frame,
    cx: &mut Context<Workspace>,
) -> Stateful<Div> {
    let is_open = workspace.is_open(&entry.path, cx);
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
        .pr(ROW_PADDING)
        .pl(entry_left(entry.depth))
        .rounded_md()
        .hover(|style| style.bg(theme::hover()))
        .cursor_pointer()
        .when(is_open || full_name.is_some(), |row| row.bg(theme::hover()))
        .on_click(cx.listener(move |this, _, _, cx| this.open_entry(index, cx)))
        .on_hover(cx.listener(move |this, is_hovered: &bool, window, cx| {
            this.hover_name(index, Part::Row, *is_hovered, window, cx);
        }))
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
    let name_left = ROW_MARGIN + entry_left(entry.depth) + file_icon::SIZE + NAME_GAP;
    name_left + entry_name::width(&entry.name, window) + ROW_PADDING + ROW_MARGIN
}

fn entry_left(depth: usize) -> Pixels {
    ROW_PADDING + INDENT * depth as f32
}

fn render_guides(index: usize, entries: &[Entry]) -> impl Iterator<Item = Div> {
    let depth_of = |index: usize| entries.get(index).map_or(0, |entry| entry.depth);
    let above = index.checked_sub(1).map_or(0, depth_of);
    let below = depth_of(index + 1);
    (0..depth_of(index)).map(move |level| {
        render_guide(index, level)
            .when(above == level, |guide| guide.top(GUIDE_GAP))
            .when(below <= level, |guide| guide.bottom(GUIDE_GAP))
    })
}

fn render_guide(index: usize, level: usize) -> Div {
    div()
        .debug_selector(|| format!("guide-{index}-{level}"))
        .absolute()
        .top_0()
        .bottom_0()
        .left(entry_left(level) + (file_icon::SIZE - GUIDE_WIDTH) / 2.)
        .w(GUIDE_WIDTH)
        .bg(theme::border())
}
