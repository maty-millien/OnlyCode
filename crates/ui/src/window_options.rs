use gpui::{TitlebarOptions, WindowOptions, point, px, size};

pub fn main_window() -> WindowOptions {
    WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some("OnlyCode".into()),
            appears_transparent: cfg!(target_os = "macos"),
            traffic_light_position: Some(point(px(24.), px(22.))),
        }),
        window_min_size: Some(size(px(660.), px(400.))),
        ..Default::default()
    }
}
