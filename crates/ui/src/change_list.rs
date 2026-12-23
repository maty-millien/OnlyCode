use std::ops::Range;

use gpui::{Context, Div, div, prelude::*, px, relative, uniform_list};
use project::ChangedFile;

use crate::{
    checkbox::{self, Mark},
    entry_list::ROW_HEIGHT,
    file_icon,
    menu::ToggleReviewed,
    sidebar::{PADDING, ROW_MARGIN, ROW_PADDING},
    theme, tooltip,
    workspace::Workspace,
};

pub fn render(workspace: &Workspace, cx: &mut Context<Workspace>) -> Div {
    let review = workspace.review.read(cx);
    let count = review.files.len();
    let progress = review.progress();
    let list = div().flex_1().min_h_0().flex().flex_col();
    if count == 0 {
        return list.child(render_empty());
    }
    list.child(render_progress(progress)).child(
        uniform_list(
            "changes",
            count,
            cx.processor(|workspace, range: Range<usize>, _, cx| {
                range
                    .filter_map(|index| render_file(index, workspace, cx))
                    .collect()
            }),
        )
        .track_scroll(&workspace.changes_scroll)
        .px(ROW_MARGIN)
        .flex_1(),
    )
}

fn render_empty() -> Div {
    div()
        .debug_selector(|| "no-changes".into())
        .px(PADDING)
        .text_color(theme::line_number_on_change())
        .child("No changes since the last commit")
}

fn render_progress((reviewed, count): (usize, usize)) -> Div {
    let label = if reviewed == count {
        "Everything is reviewed".to_owned()
    } else {
        format!("{reviewed} of {count} changes reviewed")
    };
    let bar = div().h(px(3.)).rounded_full().bg(theme::border()).child(
        div()
            .h_full()
            .rounded_full()
            .bg(theme::accent())
            .w(relative(reviewed as f32 / count.max(1) as f32)),
    );
    div()
        .debug_selector(|| format!("progress-{reviewed}-{count}"))
        .flex_none()
        .px(PADDING)
        .pb_2()
        .text_color(theme::line_number_on_change())
        .child(div().truncate().pb_1().child(label))
        .child(bar)
}

fn render_file(
    index: usize,
    workspace: &Workspace,
    cx: &mut Context<Workspace>,
) -> Option<impl IntoElement + use<>> {
    let review = workspace.review.read(cx);
    let file = review.files.get(index)?.clone();
    let (reviewed, count) = (review.reviewed_count(&file), file.changes.len());
    let is_open = workspace.is_open(&file.path, cx);
    let (path, checked_path) = (file.path.clone(), file.path.clone());
    let checkbox = checkbox::render(
        "reviewed",
        &index.to_string(),
        Mark::new(reviewed, count),
        false,
    )
    .on_click(cx.listener(move |this, _, _, cx| {
        cx.stop_propagation();
        this.toggle_file_reviewed(&checked_path, cx);
    }))
    .tooltip(tooltip::for_action(
        "Mark File as Reviewed",
        &ToggleReviewed,
    ));
    Some(
        div()
            .id(index)
            .debug_selector(|| format!("change-{index}"))
            .w_full()
            .h(ROW_HEIGHT)
            .flex()
            .items_center()
            .gap_2()
            .pl_2()
            .pr(ROW_PADDING)
            .rounded_md()
            .cursor_pointer()
            .hover(|style| style.bg(theme::hover()))
            .when(is_open, |row| row.bg(theme::hover()))
            .on_click(cx.listener(move |this, _, _, cx| this.open_diff_at_last_place(&path, cx)))
            .child(checkbox)
            .child(
                render_name(&file, workspace, cx).when(reviewed == count, |name| name.opacity(0.7)),
            )
            .child(
                div()
                    .flex_none()
                    .text_color(theme::line_number_on_change())
                    .child(format!("{reviewed}/{count}")),
            ),
    )
}

fn render_name(file: &ChangedFile, workspace: &Workspace, cx: &Context<Workspace>) -> Div {
    let color = if file.is_deleted {
        theme::line_number_on_change()
    } else {
        theme::status(file.status)
    };
    let name = file.path.file_name().unwrap_or_default().to_string_lossy();
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .items_center()
        .gap_2()
        .child(file_icon::render_file(&file.path, cx))
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_color(color)
                .when(file.is_deleted, |name| name.line_through())
                .child(name.into_owned()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(theme::line_number())
                .child(find_folder(file, workspace)),
        )
}

fn find_folder(file: &ChangedFile, workspace: &Workspace) -> String {
    let root = workspace.project.as_ref().map(|project| project.root());
    let path = root.and_then(|root| file.path.strip_prefix(root).ok());
    let folder = path.and_then(|path| path.parent());
    folder.map_or_else(String::new, |folder| folder.display().to_string())
}
