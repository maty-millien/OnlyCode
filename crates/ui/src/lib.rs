mod button;
mod change_list;
mod chat_sidebar;
mod checkbox;
mod code;
mod diff_view;
mod entry_icon;
mod entry_list;
mod entry_name;
mod file_header;
mod file_icon;
mod file_view;
mod highlighting;
mod icon;
mod island;
mod keymap;
mod main_area;
mod menu;
mod mock_chats;
mod motion;
mod open_files;
#[cfg(test)]
mod painting;
mod reveal;
mod review;
mod settings;
mod sidebar;
mod tab_bar;
mod tab_characters;
mod tab_folder;
mod theme;
mod tooltip;
mod window_options;
mod workspace;

use std::path::PathBuf;

use gpui::{App, AppContext, Focusable, QuitMode, TaskExt};
use gpui_platform::application;
use workspace::Workspace;

pub fn run(folder: Option<PathBuf>) {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx| {
            motion::init(cx);
            start(folder, cx);
        });
}

fn start(folder: Option<PathBuf>, cx: &mut App) {
    keymap::init(cx);
    file_icon::init(cx);
    open_main_window(folder, cx);
    cx.activate(true);
}

fn open_main_window(folder: Option<PathBuf>, cx: &mut App) {
    cx.open_window(window_options::main_window(), |window, cx| {
        let workspace = cx.new(|cx| Workspace::new(folder, cx));
        workspace.focus_handle(cx).focus(window, cx);
        workspace
    })
    .detach_and_log_err(cx);
}
