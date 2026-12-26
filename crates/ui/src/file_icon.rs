use std::{cell::RefCell, collections::HashMap, io, path::Path, sync::Arc};

use gpui::{AnyElement, App, Global, Pixels, RenderImage, div, img, prelude::*, px, rgb};
use icons::{Color, Icon, IconPack};

use crate::{icon, menu};

pub const SIZE: Pixels = px(20.);
const DEFAULT_PACK: &str = "onlycode";

struct ActivePack {
    pack: IconPack,
    images: RefCell<HashMap<String, Arc<RenderImage>>>,
}

impl Global for ActivePack {}

pub fn init(cx: &mut App) {
    use_pack(DEFAULT_PACK, cx).expect("the default icon pack is part of the app");
}

pub fn use_pack(name: &str, cx: &mut App) -> io::Result<()> {
    cx.set_global(ActivePack {
        pack: IconPack::load(name)?,
        images: RefCell::default(),
    });
    menu::update(cx);
    cx.refresh_windows();
    Ok(())
}

pub fn active_pack(cx: &App) -> &str {
    cx.global::<ActivePack>().pack.name()
}

pub fn render_file(path: &Path, cx: &App) -> AnyElement {
    render(cx.global::<ActivePack>().pack.file_icon(path), cx)
}

pub fn render_folder(path: &Path, is_open: bool, cx: &App) -> Option<AnyElement> {
    let pack = &cx.global::<ActivePack>().pack;
    pack.folder_icon(path, is_open).map(|icon| render(icon, cx))
}

fn render(icon: Icon, cx: &App) -> AnyElement {
    match icon.color {
        Color::Inherited => icon::render(icon.name, icon.svg)
            .size(SIZE)
            .into_any_element(),
        Color::Tint(color) => icon::render(icon.name, icon.svg)
            .size(SIZE)
            .text_color(rgb(color))
            .into_any_element(),
        Color::Original => render_image(icon, cx).into_any_element(),
    }
}

fn render_image(icon: Icon, cx: &App) -> impl IntoElement + use<> {
    let image = find_image(&icon, cx);
    div()
        .debug_selector(|| format!("icon-{}", icon.name))
        .size(SIZE)
        .flex_none()
        .children(image.map(|image| img(image).size_full()))
}

fn find_image(icon: &Icon, cx: &App) -> Option<Arc<RenderImage>> {
    let mut images = cx.global::<ActivePack>().images.borrow_mut();
    if let Some(image) = images.get(icon.name) {
        return Some(image.clone());
    }
    let image = cx.svg_renderer().render_single_frame(icon.svg, 1.).ok()?;
    images.insert(icon.name.to_owned(), image.clone());
    Some(image)
}
