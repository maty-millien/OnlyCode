use gpui::{Context, Div, div, prelude::*};

use crate::{
    file_header,
    island::{self, MARGIN},
    menu::OpenFolder,
    tab_bar, theme,
    workspace::Workspace,
};

pub fn render(workspace: &Workspace, cx: &mut Context<Workspace>) -> Div {
    let content = if workspace.project.is_none() {
        render_open_folder(cx)
    } else if let Some(diff) = &workspace.open_diff {
        let header = file_header::render_diff(diff, workspace, cx);
        render_open_item(header).child(diff.clone())
    } else if let Some(view) = workspace.open_files.active() {
        let header = file_header::render_file(view, workspace, cx);
        render_open_item(header).child(view.render(cx))
    } else {
        div().flex_1()
    };
    let has_tabs = !workspace.open_files.views().is_empty();
    let tabs = has_tabs.then(|| tab_bar::render(workspace, cx));
    island::render()
        .debug_selector(|| "main-area".into())
        .flex_1()
        .min_w_0()
        .mx(MARGIN)
        .children(tabs)
        .child(content)
        .children(workspace.render_notice(cx))
        .children(workspace.error.clone().map(render_error))
}

fn render_open_item(header: Div) -> Div {
    div()
        .debug_selector(|| "file-view".into())
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(header)
}

fn render_error(error: String) -> Div {
    div()
        .debug_selector(|| "error".into())
        .flex_none()
        .px_5()
        .pb_4()
        .text_color(theme::error())
        .child(error)
}

fn render_open_folder(cx: &mut Context<Workspace>) -> Div {
    div()
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .child(render_open_button(cx))
}

fn render_open_button(cx: &mut Context<Workspace>) -> impl IntoElement + use<> {
    div()
        .id("open-folder")
        .debug_selector(|| "open-folder".into())
        .px_4()
        .py_2()
        .rounded_md()
        .bg(theme::hover())
        .cursor_pointer()
        .hover(|style| style.bg(theme::border()))
        .on_click(cx.listener(|this, _, window, cx| this.choose_folder(&OpenFolder, window, cx)))
        .child("Open Folder")
}
