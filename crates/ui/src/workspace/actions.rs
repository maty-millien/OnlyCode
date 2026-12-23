use gpui::{Context, Div, KeyDownEvent, prelude::*};

use super::Workspace;
use crate::{
    diff_view::DiffView,
    keymap::{DIFF_CONTEXT, SEARCH_CONTEXT},
    menu::*,
    settings::{self, Settings},
    sidebar::SidebarView,
};

impl Workspace {
    pub(super) fn handle_actions(&self, root: Div, cx: &mut Context<Self>) -> Div {
        let root = self.handle_panel_actions(root, cx);
        let root = self.handle_setting_actions(root, cx);
        let Some(diff) = &self.open_diff else {
            return root;
        };
        let is_searching = diff.read(cx).is_searching();
        let context = if is_searching {
            SEARCH_CONTEXT
        } else {
            DIFF_CONTEXT
        };
        let root = self.handle_review_actions(root.key_context(context), cx);
        if is_searching {
            self.handle_search_actions(root, cx)
        } else {
            root
        }
    }

    fn handle_panel_actions(&self, root: Div, cx: &mut Context<Self>) -> Div {
        root.on_action(cx.listener(|this, _: &HideFullName, _, cx| this.dismiss(cx)))
            .on_action(cx.listener(|this, _: &ToggleChat, _, cx| this.toggle_chat(cx)))
            .on_action(cx.listener(|this, _: &ToggleSidebar, _, cx| this.toggle_sidebar(cx)))
            .on_action(cx.listener(|this, _: &UndoRevert, _, cx| this.undo_revert(cx)))
            .on_action(cx.listener(|this, _: &ShowFiles, _, cx| {
                this.show_sidebar(SidebarView::Files, cx);
            }))
            .on_action(cx.listener(|this, _: &ShowChanges, _, cx| {
                this.show_sidebar(SidebarView::Changes, cx);
            }))
    }

    fn handle_setting_actions(&self, root: Div, cx: &mut Context<Self>) -> Div {
        root.on_action(cx.listener(|this, _: &ToggleFolds, _, cx| {
            this.change_settings(cx, Settings::toggle_folds);
        }))
        .on_action(cx.listener(|this, _: &ToggleWrap, _, cx| {
            this.change_settings(cx, |it| it.wraps_lines = !it.wraps_lines);
        }))
        .on_action(cx.listener(|this, _: &ToggleWhitespace, _, cx| {
            this.change_settings(cx, Settings::toggle_whitespace);
        }))
        .on_action(cx.listener(|this, _: &ZoomIn, _, cx| {
            this.change_settings(cx, |it| it.zoom(1.));
        }))
        .on_action(cx.listener(|this, _: &ZoomOut, _, cx| {
            this.change_settings(cx, |it| it.zoom(-1.));
        }))
        .on_action(cx.listener(|this, _: &ResetZoom, _, cx| {
            this.change_settings(cx, Settings::reset_zoom);
        }))
    }

    pub fn change_settings(&mut self, cx: &mut Context<Self>, update: impl FnOnce(&mut Settings)) {
        let last = settings::get(cx).whitespace;
        settings::change(cx, update);
        crate::menu::update(cx);
        if settings::get(cx).whitespace != last {
            self.refresh_changes(cx).detach();
        }
    }

    fn handle_review_actions(&self, root: Div, cx: &mut Context<Self>) -> Div {
        root.on_action(cx.listener(|this, _: &NextChange, _, cx| this.go_to_next_change(cx)))
            .on_action(cx.listener(|this, _: &PreviousChange, _, cx| {
                this.go_to_previous_change(cx);
            }))
            .on_action(cx.listener(|this, _: &NextFile, _, cx| this.go_to_file(1, cx)))
            .on_action(cx.listener(|this, _: &PreviousFile, _, cx| this.go_to_file(-1, cx)))
            .on_action(cx.listener(|this, _: &OpenFile, _, cx| this.open_shown_file(cx)))
            .on_action(cx.listener(|this, _: &ToggleReviewed, _, cx| this.toggle_reviewed(cx)))
            .on_action(cx.listener(|this, _: &RevertChange, _, cx| {
                this.update_diff(cx, DiffView::revert_current);
            }))
            .on_action(cx.listener(|this, _: &Copy, _, cx| {
                this.update_diff(cx, |diff, cx| diff.copy(cx));
            }))
            .on_action(cx.listener(|this, _: &Find, _, cx| {
                this.update_diff(cx, DiffView::open_search);
            }))
    }

    fn handle_search_actions(&self, root: Div, cx: &mut Context<Self>) -> Div {
        root.on_action(cx.listener(|this, _: &CloseSearch, _, cx| {
            this.update_diff(cx, DiffView::close_search);
        }))
        .on_action(cx.listener(|this, _: &FindNext, _, cx| {
            this.update_diff(cx, |diff, cx| diff.go_to_match(1, cx));
        }))
        .on_action(cx.listener(|this, _: &FindPrevious, _, cx| {
            this.update_diff(cx, |diff, cx| diff.go_to_match(-1, cx));
        }))
        .on_action(cx.listener(|this, _: &Paste, _, cx| {
            let text = cx.read_from_clipboard().and_then(|item| item.text());
            this.update_diff(cx, |diff, cx| diff.type_text(&text.unwrap_or_default(), cx));
        }))
        .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| this.type_key(event, cx)))
    }

    fn type_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        if keystroke.key == "backspace" {
            self.update_diff(cx, DiffView::delete_character);
        } else if let Some(text) = &keystroke.key_char
            && !keystroke.modifiers.platform
            && !keystroke.modifiers.control
        {
            self.update_diff(cx, |diff, cx| diff.type_text(text, cx));
        }
    }

    fn dismiss(&mut self, cx: &mut Context<Self>) {
        self.dismiss_full_name(cx);
        self.hide_notice(cx);
        self.update_diff(cx, |diff, cx| {
            diff.close_menu(cx);
        });
    }
}
