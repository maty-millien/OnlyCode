use gpui::{App, KeyBinding, Menu, MenuItem, actions};

actions!(onlycode, [OpenFolder, Quit]);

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
        KeyBinding::new(QUIT_KEY, Quit, None),
    ]);
    cx.set_menus([
        Menu::new("OnlyCode").items([MenuItem::action("Quit OnlyCode", Quit)]),
        Menu::new("File").items([MenuItem::action("Open Folder…", OpenFolder)]),
    ]);
}
