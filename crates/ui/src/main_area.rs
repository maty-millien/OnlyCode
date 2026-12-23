use gpui::{Context, Div, div, prelude::*};

use crate::{
    island::{self, MARGIN},
    menu::OpenFolder,
    tab_bar, theme,
    workspace::Workspace,
};

pub fn render(workspace: &Workspace, cx: &mut Context<Workspace>) -> Div {
    let content = match (&workspace.project, workspace.open_files.active()) {
        (Some(project), Some(view)) => div()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(tab_bar::render(&workspace.open_files, cx))
            .child(view.render(project.root(), cx)),
        (Some(_), None) => div().flex_1(),
        (None, _) => render_open_folder(cx),
    };
    island::render()
        .debug_selector(|| "main-area".into())
        .flex_1()
        .min_w_0()
        .mx(MARGIN)
        .child(content)
        .children(workspace.error.clone().map(render_error))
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
