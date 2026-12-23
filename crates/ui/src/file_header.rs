use std::path::Path;

use gpui::{Context, Div, Entity, FontWeight, div, prelude::*, px};
use project::Whitespace;

use crate::{
    button,
    diff_view::DiffView,
    entry_icon,
    file_view::FileView,
    icon,
    menu::{NextChange, OpenFile, PreviousChange, ShowChanges, ToggleFolds, ToggleWhitespace},
    settings::{self, Settings},
    theme,
    workspace::Workspace,
};

const UP: f32 = -1.;
const DOWN: f32 = 1.;
pub const WINDOW_BUTTONS_WIDTH: gpui::Pixels = px(84.);
const FILE: &[u8] = include_bytes!("../../../assets/icons/interface/file.svg");
const COMPARE: &[u8] = include_bytes!("../../../assets/icons/interface/git-compare.svg");
const FOLD: &[u8] = include_bytes!("../../../assets/icons/interface/fold.svg");
const SPACE: &[u8] = include_bytes!("../../../assets/icons/interface/space.svg");

pub fn render_file(view: &FileView, workspace: &Workspace, cx: &mut Context<Workspace>) -> Div {
    let path = view.file.path.clone();
    let has_changes = workspace.review.read(cx).has_changes(&path);
    render(&view.file.path, workspace).children(has_changes.then(|| {
        button::render("open-changes", "Open Changes", &ShowChanges)
            .on_click(cx.listener(move |this, _, _, cx| this.open_diff_at_last_place(&path, cx)))
            .child(icon::render("open-changes", COMPARE))
    }))
}

pub fn render_diff(
    diff: &Entity<DiffView>,
    workspace: &Workspace,
    cx: &mut Context<Workspace>,
) -> Div {
    let view = diff.read(cx);
    let path = view.path.clone();
    let progress = view.progress(cx);
    let can_open = view.has_file();
    render(&path, workspace)
        .children(progress.map(|progress| render_changes(progress, cx)))
        .child(render_options(cx))
        .children(can_open.then(|| {
            button::render("open-file", "Open File", &OpenFile)
                .on_click(cx.listener(|this, _, _, cx| this.open_shown_file(cx)))
                .child(icon::render("open-file", FILE))
        }))
}

fn render(path: &Path, workspace: &Workspace) -> Div {
    let root = workspace.project.as_ref().map(|project| project.root());
    let relative = root.and_then(|root| path.strip_prefix(root).ok());
    let has_tabs = !workspace.open_files.views().is_empty();
    let is_under_buttons = !has_tabs && workspace.is_under_window_buttons();
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap_2()
        .px_5()
        .when(is_under_buttons, |header| header.pl(WINDOW_BUTTONS_WIDTH))
        .pt(px(10.))
        .pb_2()
        .child(
            div()
                .debug_selector(|| "file-path".into())
                .flex_1()
                .min_w_0()
                .truncate()
                .py_1()
                .font_weight(FontWeight::BOLD)
                .child(relative.unwrap_or(path).display().to_string()),
        )
}

fn render_changes((reviewed, count): (usize, usize), cx: &mut Context<Workspace>) -> Div {
    let progress = div()
        .debug_selector(|| format!("reviewed-{reviewed}-{count}"))
        .mr_1()
        .text_color(theme::line_number_on_change())
        .child(format!("{reviewed} of {count} reviewed"));
    div()
        .flex_none()
        .flex()
        .items_center()
        .child(progress)
        .child(
            button::render("previous-change", "Previous Change", &PreviousChange)
                .on_click(cx.listener(|this, _, _, cx| this.go_to_previous_change(cx)))
                .child(entry_icon::render_chevron(UP)),
        )
        .child(
            button::render("next-change", "Next Change", &NextChange)
                .on_click(cx.listener(|this, _, _, cx| this.go_to_next_change(cx)))
                .child(entry_icon::render_chevron(DOWN)),
        )
}

fn render_options(cx: &mut Context<Workspace>) -> Div {
    let settings = settings::get(cx);
    let ignores_whitespace = settings.whitespace == Whitespace::Ignored;
    let folds = button::render("toggle-folds", "Hide Unchanged Lines", &ToggleFolds)
        .when(settings.folds_lines, |button| button.bg(theme::hover()))
        .on_click(cx.listener(|this, _, _, cx| {
            this.change_settings(cx, Settings::toggle_folds);
        }))
        .child(icon::render("fold", FOLD));
    let spaces = button::render("toggle-whitespace", "Ignore Whitespace", &ToggleWhitespace)
        .when(ignores_whitespace, |button| button.bg(theme::hover()))
        .on_click(cx.listener(|this, _, _, cx| {
            this.change_settings(cx, Settings::toggle_whitespace);
        }))
        .child(icon::render("space", SPACE));
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap_1()
        .child(folds)
        .child(spaces)
}
