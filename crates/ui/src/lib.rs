mod menu;
mod sidebar;
mod status_badge;
mod theme;
mod workspace;

use std::path::PathBuf;

use gpui::{
    App, AppContext, Focusable, QuitMode, TaskExt, TitlebarOptions, WindowOptions, point, px,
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
            traffic_light_position: Some(point(px(16.), px(16.))),
        }),
        ..Default::default()
    };
    cx.open_window(options, |window, cx| {
        let workspace = cx.new(|cx| Workspace::new(folder, cx));
        workspace.focus_handle(cx).focus(window, cx);
        workspace
    })
    .detach_and_log_err(cx);
}
