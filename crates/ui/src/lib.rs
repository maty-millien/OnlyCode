mod chat_sidebar;
mod entry_icon;
mod file_view;
mod highlighting;
mod icon;
mod island;
mod main_area;
mod menu;
mod mock_chats;
mod open_files;
mod sidebar;
mod status_badge;
mod tab_bar;
mod tab_characters;
mod tab_folder;
mod theme;
mod workspace;

use std::path::PathBuf;

use gpui::{
    App, AppContext, Focusable, QuitMode, TaskExt, TitlebarOptions, WindowOptions, point, px, size,
};
use gpui_platform::application;
use workspace::Workspace;

pub fn run(folder: Option<PathBuf>) {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx| start(folder, cx));
}

fn start(folder: Option<PathBuf>, cx: &mut App) {
    menu::init(cx);
    open_main_window(folder, cx);
    cx.activate(true);
}

fn open_main_window(folder: Option<PathBuf>, cx: &mut App) {
    let options = WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some("OnlyCode".into()),
            appears_transparent: cfg!(target_os = "macos"),
            traffic_light_position: Some(point(px(24.), px(22.))),
        }),
        window_min_size: Some(size(px(660.), px(400.))),
        ..Default::default()
    };
    cx.open_window(options, |window, cx| {
        let workspace = cx.new(|cx| Workspace::new(folder, cx));
        workspace.focus_handle(cx).focus(window, cx);
        workspace
    })
    .detach_and_log_err(cx);
}
