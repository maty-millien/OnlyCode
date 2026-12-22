use gpui::App;

pub fn init(cx: &mut App) {
    cx.set_reduce_motion(is_reduced());
}

#[cfg(target_os = "macos")]
fn is_reduced() -> bool {
    objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
}

#[cfg(not(target_os = "macos"))]
fn is_reduced() -> bool {
    false
}
