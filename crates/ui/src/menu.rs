use gpui::{Action, App, KeyBinding, Menu, MenuItem, actions};
use icons::IconPack;

use crate::file_icon;

actions!(
    onlycode,
    [HideFullName, NextChange, OpenFolder, PreviousChange, Quit]
);

#[derive(Clone, PartialEq, Action)]
#[action(namespace = onlycode, no_json)]
pub struct UseIconPack {
    pub name: String,
}

#[cfg(target_os = "macos")]
pub const OPEN_FOLDER_KEY: &str = "cmd-o";
#[cfg(not(target_os = "macos"))]
pub const OPEN_FOLDER_KEY: &str = "ctrl-o";

#[cfg(target_os = "macos")]
const QUIT_KEY: &str = "cmd-q";
#[cfg(not(target_os = "macos"))]
const QUIT_KEY: &str = "ctrl-q";

pub fn init(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.bind_keys([
        KeyBinding::new(OPEN_FOLDER_KEY, OpenFolder, None),
        KeyBinding::new("f7", NextChange, None),
        KeyBinding::new("shift-f7", PreviousChange, None),
        KeyBinding::new("escape", HideFullName, None),
        KeyBinding::new(QUIT_KEY, Quit, None),
    ]);
}

pub fn update(cx: &mut App) {
    cx.set_menus([
        Menu::new("OnlyCode").items([MenuItem::action("Quit OnlyCode", Quit)]),
        Menu::new("File").items([MenuItem::action("Open Folder…", OpenFolder)]),
        Menu::new("View").items([MenuItem::submenu(icon_pack_menu(cx))]),
    ]);
}

fn icon_pack_menu(cx: &App) -> Menu {
    let items = IconPack::available().into_iter().map(|name| {
        let is_active = name == file_icon::active_pack(cx);
        MenuItem::action(name.clone(), UseIconPack { name }).checked(is_active)
    });
    Menu::new("File Icons").items(items)
}
