use gpui::{AnyElement, App, IntoElement, Svg};
use project::Entry;

use crate::{file_icon, icon};

const CHEVRON_DOWN: &[u8] = include_bytes!("../../../assets/icons/interface/chevron-down.svg");
const CHEVRON_RIGHT: &[u8] = include_bytes!("../../../assets/icons/interface/chevron-right.svg");
const FOLDER: &[u8] = include_bytes!("../../../assets/icons/interface/folder.svg");
const OPEN_FOLDER: &[u8] = include_bytes!("../../../assets/icons/interface/folder-open.svg");

pub fn render(entry: &Entry, cx: &App) -> AnyElement {
    if entry.is_directory {
        let icon = file_icon::render_folder(&entry.path, entry.is_expanded, cx);
        icon.unwrap_or_else(|| render_plain_folder(entry.is_expanded).into_any_element())
    } else {
        file_icon::render_file(&entry.path, cx)
    }
}

fn render_plain_folder(is_expanded: bool) -> Svg {
    if is_expanded {
        icon::render("folder-open", OPEN_FOLDER)
    } else {
        icon::render("folder", FOLDER)
    }
}

pub fn render_chevron(is_expanded: bool) -> Svg {
    let (name, data) = if is_expanded {
        ("chevron-down", CHEVRON_DOWN)
    } else {
        ("chevron-right", CHEVRON_RIGHT)
    };
    icon::render(name, data)
}
