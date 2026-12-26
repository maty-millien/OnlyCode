use std::path::Path;

use gpui::{ClickEvent, Context, Div, Pixels, Stateful, div, prelude::*, px};

use crate::{
    file_header::WINDOW_BUTTONS_WIDTH, file_view::FileView, icon, tab_folder, theme,
    workspace::Workspace,
};

const MAX_NAME_WIDTH: Pixels = px(200.);
const CLOSE: &[u8] = include_bytes!("../../../assets/icons/interface/x.svg");

pub fn render(workspace: &Workspace, cx: &mut Context<Workspace>) -> Div {
    let files = &workspace.open_files;
    let shows_file = workspace.open_diff.is_none();
    let views = files.views();
    let tabs = views.iter().enumerate().map(|(index, view)| {
        let is_active = shows_file && index == files.active_index();
        render_tab(index, is_active, cx)
            .child(render_name(&view.file.path, views))
            .child(render_close(index, cx))
    });
    let tabs = div()
        .id("tabs")
        .debug_selector(|| "tabs".into())
        .flex()
        .flex_1()
        .min_w_0()
        .gap_1()
        .p_2()
        .overflow_x_scroll()
        .track_scroll(&files.scroll)
        .children(tabs);
    div()
        .flex_none()
        .flex()
        .when(workspace.is_under_window_buttons(), |bar| {
            bar.pl(WINDOW_BUTTONS_WIDTH)
        })
        .border_b_1()
        .border_color(theme::border())
        .child(tabs)
}

fn render_tab(index: usize, is_active: bool, cx: &mut Context<Workspace>) -> Stateful<Div> {
    div()
        .id(("tab", index))
        .debug_selector(|| {
            let state = if is_active { "active-" } else { "" };
            format!("{state}tab-{index}")
        })
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .pl_3()
        .pr_1()
        .py_1()
        .rounded_md()
        .cursor_pointer()
        .text_color(theme::icon())
        .hover(|style| style.bg(theme::hover()))
        .when(is_active, |tab| {
            tab.bg(theme::hover()).text_color(theme::text())
        })
        .on_click(cx.listener(move |this, _, _, cx| this.activate_tab(index, cx)))
        .on_aux_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
            if event.is_middle_click() {
                this.close_tab(index, cx);
            }
        }))
}

fn render_name(path: &Path, views: &[FileView]) -> Div {
    let open = views.iter().map(|view| view.file.path.as_path());
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let folder = tab_folder::find(path, open).map(|folder| folder.display().to_string());
    div()
        .flex()
        .gap_2()
        .max_w(MAX_NAME_WIDTH)
        .child(div().min_w_0().truncate().child(name.into_owned()))
        .children(folder.map(render_folder))
}

fn render_folder(folder: String) -> Div {
    div()
        .debug_selector(|| format!("tab-folder-{folder}"))
        .min_w_0()
        .truncate()
        .text_color(theme::line_number())
        .child(folder)
}

fn render_close(index: usize, cx: &mut Context<Workspace>) -> impl IntoElement + use<> {
    div()
        .id(("close-tab", index))
        .debug_selector(|| format!("close-tab-{index}"))
        .p_0p5()
        .rounded_sm()
        .hover(|style| style.bg(theme::border()))
        .on_click(cx.listener(move |this, _, _, cx| {
            cx.stop_propagation();
            this.close_tab(index, cx);
        }))
        .child(icon::render("x", CLOSE))
}
