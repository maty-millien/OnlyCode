use gpui::{TitlebarOptions, WindowOptions, point, px};

pub fn main_window() -> WindowOptions {
    WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some("OnlyCode".into()),
            appears_transparent: cfg!(target_os = "macos"),
            traffic_light_position: Some(point(px(20.), px(20.))),
        }),
        ..Default::default()
    }
}
