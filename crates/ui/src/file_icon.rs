use std::{io, path::Path, sync::Arc};

use gpui::{AnyElement, App, Global, Image, ImageFormat, Pixels, div, img, prelude::*, px, rgb};
use icons::{Color, Icon, IconPack};

use crate::{icon, menu};

pub const SIZE: Pixels = px(20.);
const DEFAULT_PACK: &str = "onlycode";

struct ActivePack(IconPack);

impl Global for ActivePack {}

pub fn init(cx: &mut App) {
    use_pack(DEFAULT_PACK, cx).expect("the default icon pack is part of the app");
}

pub fn use_pack(name: &str, cx: &mut App) -> io::Result<()> {
    cx.set_global(ActivePack(IconPack::load(name)?));
    menu::update(cx);
    cx.refresh_windows();
    Ok(())
}

pub fn active_pack(cx: &App) -> &str {
    cx.global::<ActivePack>().0.name()
}

pub fn render_file(path: &Path, cx: &App) -> AnyElement {
    render(cx.global::<ActivePack>().0.file_icon(path))
}

pub fn render_folder(path: &Path, is_open: bool, cx: &App) -> Option<AnyElement> {
    let pack = &cx.global::<ActivePack>().0;
    pack.folder_icon(path, is_open).map(render)
}

fn render(icon: Icon) -> AnyElement {
    match icon.color {
        Color::Inherited => icon::render(icon.name, icon.svg)
            .size(SIZE)
            .into_any_element(),
        Color::Tint(color) => icon::render(icon.name, icon.svg)
            .size(SIZE)
            .text_color(rgb(color))
            .into_any_element(),
        Color::Original => render_image(icon).into_any_element(),
    }
}

fn render_image(icon: Icon) -> impl IntoElement + use<> {
    let image = Image::from_bytes(ImageFormat::Svg, icon.svg.to_vec());
    div()
        .debug_selector(|| format!("icon-{}", icon.name))
        .size(SIZE)
        .flex_none()
        .child(img(Arc::new(image)).size_full())
}
