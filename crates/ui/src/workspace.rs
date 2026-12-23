mod actions;
mod changes;
mod diffs;
mod entries;
mod file_tabs;
mod names;
mod notices;
mod panels;
mod reverts;
mod reviews;

use std::{collections::HashMap, fmt::Display, path::PathBuf, time::Instant};

use gpui::{
    App, Context, DragMoveEvent, Entity, FocusHandle, Focusable, PathPromptOptions, Pixels,
    UniformListScrollHandle, Window, div, prelude::*,
};
use names::FullName;
pub use names::Part;
use notices::Notice;
use panels::Panels;
use project::{Project, Revert};

use crate::{
    chat_sidebar,
    diff_view::{DiffView, Folding, Start},
    file_icon, island, main_area,
    menu::{OpenFolder, UseIconPack},
    open_files::OpenFiles,
    reveal::Reveal,
    review::Review,
    sidebar::{self, ResizeSidebar},
    theme,
};

pub struct Workspace {
    pub project: Option<Project>,
    pub open_files: OpenFiles,
    pub open_diff: Option<Entity<DiffView>>,
    pub review: Entity<Review>,
    pub panels: Panels,
    pub changes_scroll: UniformListScrollHandle,
    places: HashMap<PathBuf, (Start, Folding)>,
    reverts: Vec<Revert>,
    notice: Option<Notice>,
    selected_chat: usize,
    sidebar_width: Pixels,
    pub scroll: UniformListScrollHandle,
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
            open_files: OpenFiles::default(),
            open_diff: None,
            review: cx.new(|_| Review::default()),
            panels: Panels::default(),
            changes_scroll: UniformListScrollHandle::new(),
            places: HashMap::new(),
            reverts: Vec::new(),
            notice: None,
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
        Self::watch_review(&workspace.review, cx);
        Self::watch_changes(cx);
        workspace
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
        let width = window.viewport_size().width - island::MARGIN - drag.event.position.x;
        self.sidebar_width = self.limit_sidebar(width, window);
        cx.notify();
    }

    fn open_folder(&mut self, folder: PathBuf, cx: &mut Context<Self>) {
        let result = Project::open(&folder).map(|project| self.show_project(project, cx));
        self.show_result(result, cx);
        self.refresh_changes(cx).detach();
    }

    fn show_project(&mut self, project: Project, cx: &mut Context<Self>) {
        self.project = Some(project);
        self.open_files = OpenFiles::default();
        self.open_diff = None;
        self.places.clear();
        self.reverts.clear();
        self.notice = None;
        self.review
            .update(cx, |review, _| *review = Review::default());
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
        if let Some(view) = self.open_files.active_mut() {
            view.arrange(cx);
        }
        let sidebar_width = self.limit_sidebar(self.sidebar_width, window);
        let frame = self.next_frame(window, cx);
        let chat = self
            .shows_chat()
            .then(|| chat_sidebar::render(self.selected_chat, cx));
        let sidebar = self.panels.shows_sidebar;
        let sidebar = sidebar.then(|| sidebar::render(self, sidebar_width, frame, cx));
        self.handle_actions(div(), cx)
            .size_full()
            .flex()
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::choose_folder))
            .on_action(cx.listener(Self::use_icon_pack))
            .on_action(cx.listener(Self::close_shown_item))
            .on_action(cx.listener(Self::next_tab))
            .on_action(cx.listener(Self::previous_tab))
            .on_drag_move(cx.listener(Self::resize_sidebar))
            .bg(theme::background())
            .text_color(theme::text())
            .text_sm()
            .children(chat)
            .child(main_area::render(self, cx))
            .children(sidebar.flatten())
    }
}

#[cfg(test)]
mod tests;
