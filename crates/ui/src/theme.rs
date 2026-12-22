use gpui::{Rgba, rgb};
use project::Status;

pub fn background() -> Rgba {
    rgb(0x181c26)
}

pub fn sidebar() -> Rgba {
    rgb(0x1f2430)
}

pub fn border() -> Rgba {
    rgb(0x363c4a)
}

pub fn hover() -> Rgba {
    rgb(0x2b3142)
}

pub fn text() -> Rgba {
    rgb(0xd4d4d4)
}

pub fn error() -> Rgba {
    rgb(0xf48771)
}

pub fn status(status: Status) -> Rgba {
    match status {
        Status::Added => rgb(0x8cc98f),
        Status::Modified => rgb(0xe2c08d),
        Status::Conflicted => rgb(0xf07178),
    }
}

pub fn line_number() -> Rgba {
    rgb(0x5c6475)
}

pub fn icon() -> Rgba {
    rgb(0x9d9d9d)
}

#[cfg(target_os = "macos")]
pub const CODE_FONT: &str = "Menlo";
#[cfg(target_os = "windows")]
pub const CODE_FONT: &str = "Consolas";
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub const CODE_FONT: &str = "DejaVu Sans Mono";
