mod changes;
mod diffs;
mod entries;
mod names;

use std::{
    fmt::Display,
    path::{Path, PathBuf},
    time::Instant,
};

use gpui::{
    App, Context, DragMoveEvent, FocusHandle, Focusable, PathPromptOptions, Pixels,
    UniformListScrollHandle, Window, div, prelude::*,
};
use names::FullName;
pub use names::Part;
use project::Project;

use crate::{
    chat_sidebar, file_icon,
    file_view::FileView,
    island, main_area,
    menu::{HideFullName, NextChange, OpenFolder, PreviousChange, UseIconPack},
    reveal::Reveal,
    sidebar::{self, ResizeSidebar},
    theme,
};

pub struct Workspace {
    pub project: Option<Project>,
    pub open_file: Option<FileView>,
    selected_chat: usize,
    sidebar_width: Pixels,
    scroll: UniformListScrollHandle,
    reveal: Option<Reveal>,
    full_name: Option<FullName>,
    full_name_hidden_at: Option<Instant>,
    pub error: Option<String>,
    focus_handle: FocusHandle,
}

impl Workspace {
    pub fn new(folder: Option<PathBuf>, cx: &mut Context<Self>) -> Self {
        let mut workspace = Self {
            project: None,
            open_file: None,
            selected_chat: 0,
            sidebar_width: sidebar::DEFAULT_WIDTH,
            scroll: UniformListScrollHandle::new(),
            reveal: None,
            full_name: None,
            full_name_hidden_at: None,
            error: None,
            focus_handle: cx.focus_handle(),
        };
        if let Some(folder) = folder {
            workspace.open_folder(folder, cx);
        }
        Self::watch_changes(cx);
        workspace
    }

    pub fn is_open(&self, path: &Path) -> bool {
        let open_file = self.open_file.as_ref();
        open_file.is_some_and(|view| view.file.path == path)
    }

    pub fn select_chat(&mut self, index: usize, cx: &mut Context<Self>) {
        self.selected_chat = index;
        cx.notify();
    }

    fn resize_sidebar(
        &mut self,
        drag: &DragMoveEvent<ResizeSidebar>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let window_width = window.viewport_size().width;
        self.sidebar_width = sidebar::fit_width(
            window_width - island::MARGIN - drag.event.position.x,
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
        self.open_file = None;
        self.scroll = UniformListScrollHandle::new();
        self.reveal = None;
        self.full_name = None;
    }

    fn show_result<E: Display>(&mut self, result: Result<(), E>, cx: &mut Context<Self>) {
        self.error = result.err().map(|error| error.to_string());
        cx.notify();
    }

    pub fn choose_folder(&mut self, _: &OpenFolder, _: &mut Window, cx: &mut Context<Self>) {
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

    fn use_icon_pack(&mut self, pack: &UseIconPack, _: &mut Window, cx: &mut Context<Self>) {
        let result = file_icon::use_pack(&pack.name, cx);
        self.show_result(result, cx);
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
}

impl Focusable for Workspace {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sidebar_width = sidebar::fit_width(self.sidebar_width, window.viewport_size().width);
        let frame = self.next_frame(window, cx);
        div()
            .size_full()
            .flex()
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::choose_folder))
            .on_action(cx.listener(Self::use_icon_pack))
            .on_action(cx.listener(|this, _: &HideFullName, _, cx| this.dismiss_full_name(cx)))
            .on_action(cx.listener(|this, _: &NextChange, _, cx| this.go_to_next_change(cx)))
            .on_action(cx.listener(|this, _: &PreviousChange, _, cx| {
                this.go_to_previous_change(cx);
            }))
            .on_drag_move(cx.listener(Self::resize_sidebar))
            .bg(theme::background())
            .text_color(theme::text())
            .text_sm()
            .child(chat_sidebar::render(self.selected_chat, cx))
            .child(main_area::render(self, cx))
            .children(
                self.project.as_ref().map(|project| {
                    sidebar::render(project, sidebar_width, frame, &self.scroll, cx)
                }),
            )
    }
}

#[cfg(test)]
mod tests;
