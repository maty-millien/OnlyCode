use gpui::{Context, Pixels, Window};

use super::Workspace;
use crate::{
    chat_sidebar,
    sidebar::{self, SidebarView},
};

pub struct Panels {
    pub view: SidebarView,
    pub shows_sidebar: bool,
    shows_chat_with_files: bool,
    shows_chat_with_changes: bool,
}

impl Default for Panels {
    fn default() -> Self {
        Self {
            view: SidebarView::Files,
            shows_sidebar: true,
            shows_chat_with_files: true,
            shows_chat_with_changes: false,
        }
    }
}

impl Panels {
    fn shows_chat(&self) -> bool {
        match self.view {
            SidebarView::Files => self.shows_chat_with_files,
            SidebarView::Changes => self.shows_chat_with_changes,
        }
    }

    fn toggle_chat(&mut self) {
        let shows_chat = match self.view {
            SidebarView::Files => &mut self.shows_chat_with_files,
            SidebarView::Changes => &mut self.shows_chat_with_changes,
        };
        *shows_chat = !*shows_chat;
    }
}

impl Workspace {
    pub fn shows_chat(&self) -> bool {
        self.panels.shows_chat()
    }

    pub fn is_under_window_buttons(&self) -> bool {
        cfg!(target_os = "macos") && !self.shows_chat()
    }

    pub fn show_sidebar(&mut self, view: SidebarView, cx: &mut Context<Self>) {
        self.panels.view = view;
        self.panels.shows_sidebar = true;
        self.reset_full_name(cx);
        cx.notify();
    }

    pub(super) fn toggle_chat(&mut self, cx: &mut Context<Self>) {
        self.panels.toggle_chat();
        cx.notify();
    }

    pub(super) fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.panels.shows_sidebar = !self.panels.shows_sidebar;
        self.reset_full_name(cx);
        cx.notify();
    }

    pub(super) fn limit_sidebar(&self, width: Pixels, window: &Window) -> Pixels {
        let chat = if self.shows_chat() {
            chat_sidebar::WIDTH
        } else {
            Pixels::ZERO
        };
        sidebar::fit_width(width, window.viewport_size().width, chat)
    }
}
