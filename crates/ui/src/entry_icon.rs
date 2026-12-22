use gpui::Svg;
use project::Entry;

use crate::icon;

const CHEVRON_DOWN: &[u8] = include_bytes!("../icons/chevron-down.svg");
const CHEVRON_RIGHT: &[u8] = include_bytes!("../icons/chevron-right.svg");
const FOLDER: &[u8] = include_bytes!("../icons/folder.svg");
const OPEN_FOLDER: &[u8] = include_bytes!("../icons/folder-open.svg");
const FILE: &[u8] = include_bytes!("../icons/file.svg");

pub fn render(entry: &Entry) -> Svg {
    let (name, data) = match (entry.is_directory, entry.is_expanded) {
        (true, true) => ("folder-open", OPEN_FOLDER),
        (true, false) => ("folder", FOLDER),
        (false, _) => ("file", FILE),
    };
    icon::render(name, data)
}

pub fn render_chevron(is_expanded: bool) -> Svg {
    let (name, data) = if is_expanded {
        ("chevron-down", CHEVRON_DOWN)
    } else {
        ("chevron-right", CHEVRON_RIGHT)
    };
    icon::render(name, data)
}
