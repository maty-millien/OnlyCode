use gpui::{Context, Window};

use super::Workspace;
use crate::menu::{CloseTab, NextTab, PreviousTab};

impl Workspace {
    pub fn activate_tab(&mut self, index: usize, cx: &mut Context<Self>) {
        self.open_files.activate(index);
        self.show_active_tab(cx);
    }

    pub fn close_tab(&mut self, index: usize, cx: &mut Context<Self>) {
        self.open_files.close(index);
        self.show_tabs(cx);
    }

    pub(super) fn close_shown_item(
        &mut self,
        _: &CloseTab,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.open_diff.is_some() {
            self.close_diff(cx);
            self.show_tabs(cx);
        } else {
            self.close_tab(self.open_files.active_index(), cx);
        }
    }

    pub(super) fn next_tab(&mut self, _: &NextTab, _: &mut Window, cx: &mut Context<Self>) {
        self.open_files.activate_next();
        self.show_active_tab(cx);
    }

    pub(super) fn previous_tab(&mut self, _: &PreviousTab, _: &mut Window, cx: &mut Context<Self>) {
        self.open_files.activate_previous();
        self.show_active_tab(cx);
    }

    fn show_active_tab(&mut self, cx: &mut Context<Self>) {
        if self.open_files.active().is_some() {
            self.close_diff(cx);
            self.show_tabs(cx);
        }
    }

    fn show_tabs(&mut self, cx: &mut Context<Self>) {
        self.error = None;
        cx.notify();
    }
}
