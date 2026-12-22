mod chat_sidebar;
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
mod main_area;
mod menu;
mod mock_chats;
mod motion;
mod reveal;
mod sidebar;
mod tabs;
mod theme;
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
    menu::init(cx);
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
