mod changes;

use std::{fmt::Display, path::PathBuf};

use gpui::{
    App, Context, Div, DragMoveEvent, FocusHandle, Focusable, PathPromptOptions, Pixels,
    UniformListScrollHandle, Window, div, prelude::*,
};
use project::Project;

use crate::{
    menu::OpenFolder,
    sidebar::{self, ResizeSidebar},
    theme,
};

pub struct Workspace {
    pub project: Option<Project>,
    sidebar_width: Pixels,
    scroll: UniformListScrollHandle,
    error: Option<String>,
    focus_handle: FocusHandle,
}

impl Workspace {
    pub fn new(folder: Option<PathBuf>, cx: &mut Context<Self>) -> Self {
        let mut workspace = Self {
            project: None,
            sidebar_width: sidebar::DEFAULT_WIDTH,
            scroll: UniformListScrollHandle::new(),
            error: None,
            focus_handle: cx.focus_handle(),
        };
        if let Some(folder) = folder {
            workspace.open_folder(folder, cx);
        }
        Self::watch_changes(cx);
        workspace
    }

    pub fn toggle_directory(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(project) = &mut self.project {
            let result = project.toggle_directory(index);
            self.show_result(result, cx);
        }
    }

    fn resize_sidebar(
        &mut self,
        drag: &DragMoveEvent<ResizeSidebar>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let window_width = window.viewport_size().width;
        self.sidebar_width = sidebar::fit_width(
            window_width - sidebar::MARGIN - drag.event.position.x,
            window_width,
        );
        cx.notify();
    }

    fn open_folder(&mut self, folder: PathBuf, cx: &mut Context<Self>) {
        let result = Project::open(&folder).map(|project| self.show_project(project));
        self.show_result(result, cx);
        self.refresh_changes(cx).detach();
    }

    fn show_project(&mut self, project: Project) {
        self.project = Some(project);
        self.scroll = UniformListScrollHandle::new();
    }

    fn show_result<E: Display>(&mut self, result: Result<(), E>, cx: &mut Context<Self>) {
        self.error = result.err().map(|error| error.to_string());
        cx.notify();
    }

    fn choose_folder(&mut self, _: &OpenFolder, _: &mut Window, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Open".into()),
        });
        cx.spawn(async move |this, cx| {
            let choice = paths.await.unwrap_or(Ok(None));
            this.update(cx, |this, cx| this.open_choice(choice, cx))
                .ok();
        })
        .detach();
    }

    fn open_choice(&mut self, choice: gpui::Result<Option<Vec<PathBuf>>>, cx: &mut Context<Self>) {
        match choice {
            Ok(paths) => {
                if let Some(folder) = paths.into_iter().flatten().next() {
                    self.open_folder(folder, cx);
                }
            }
            Err(error) => self.show_result(Err(error), cx),
        }
    }

    fn render_main_area(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_3()
            .when(self.project.is_none(), |area| {
                area.child(render_open_button(cx))
            })
            .children(
                self.error
                    .clone()
                    .map(|error| div().text_color(theme::error()).child(error)),
            )
    }
}

fn render_open_button(cx: &mut Context<Workspace>) -> impl IntoElement {
    div()
        .id("open-folder")
        .debug_selector(|| "open-folder".into())
        .px_4()
        .py_2()
        .rounded_md()
        .border_1()
        .border_color(theme::border())
        .cursor_pointer()
        .hover(|style| style.bg(theme::hover()))
        .on_click(cx.listener(|this, _, window, cx| this.choose_folder(&OpenFolder, window, cx)))
        .child("Open Folder")
}

impl Focusable for Workspace {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sidebar_width = sidebar::fit_width(self.sidebar_width, window.viewport_size().width);
        div()
            .size_full()
            .flex()
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::choose_folder))
            .on_drag_move(cx.listener(Self::resize_sidebar))
            .bg(theme::background())
            .text_color(theme::text())
            .text_sm()
            .child(self.render_main_area(cx))
            .children(
                self.project
                    .as_ref()
                    .map(|project| sidebar::render(project, sidebar_width, &self.scroll, cx)),
            )
    }
}

#[cfg(test)]
mod tests;
