use gpui::{Rgba, rgb};
use project::Status;

pub fn background() -> Rgba {
    rgb(0x1e1e1e)
}

pub fn sidebar() -> Rgba {
    rgb(0x252526)
}

pub fn border() -> Rgba {
    rgb(0x3c3c3c)
}

pub fn hover() -> Rgba {
    rgb(0x37373d)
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
