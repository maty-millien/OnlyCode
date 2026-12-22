use gpui::{App, AppContext, Empty, QuitMode, TaskExt, TitlebarOptions, WindowOptions};
use gpui_platform::application;

pub fn run() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            let options = WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("OnlyCode".into()),
                    ..Default::default()
                }),
                ..Default::default()
            };
            cx.open_window(options, |_, cx| cx.new(|_| Empty))
                .detach_and_log_err(cx);
            cx.activate(true);
        });
}
