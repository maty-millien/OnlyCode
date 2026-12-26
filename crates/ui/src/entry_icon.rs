use std::f32::consts::FRAC_PI_2;

use gpui::{AnyElement, App, IntoElement, Styled, Svg, Transformation, radians};
use project::Entry;

use crate::{file_icon, icon};

const CHEVRON: &[u8] = include_bytes!("../../../assets/icons/interface/chevron-right.svg");
const FOLDER: &[u8] = include_bytes!("../../../assets/icons/interface/folder.svg");
const OPEN_FOLDER: &[u8] = include_bytes!("../../../assets/icons/interface/folder-open.svg");

pub fn render(entry: &Entry, is_expanded: bool, cx: &App) -> AnyElement {
    if entry.is_directory {
        let icon = file_icon::render_folder(&entry.path, is_expanded, cx);
        icon.unwrap_or_else(|| render_plain_folder(is_expanded).into_any_element())
    } else {
        file_icon::render_file(&entry.path, cx)
    }
}

fn render_plain_folder(is_expanded: bool) -> Svg {
    let folder = if is_expanded {
        icon::render("folder-open", OPEN_FOLDER)
    } else {
        icon::render("folder", FOLDER)
    };
    folder.size(file_icon::SIZE)
}

pub fn render_chevron(turn: f32) -> Svg {
    let rotation = Transformation::rotate(radians(FRAC_PI_2 * turn));
    icon::render("chevron", CHEVRON).with_transformation(rotation)
}
