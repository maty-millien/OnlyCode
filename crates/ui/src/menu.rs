use gpui::{App, KeyBinding, Menu, MenuItem, actions};

actions!(onlycode, [CloseTab, NextTab, OpenFolder, PreviousTab, Quit]);

#[cfg(target_os = "macos")]
pub const OPEN_FOLDER_KEY: &str = "cmd-o";
#[cfg(not(target_os = "macos"))]
pub const OPEN_FOLDER_KEY: &str = "ctrl-o";

#[cfg(target_os = "macos")]
pub const CLOSE_TAB_KEY: &str = "cmd-w";
#[cfg(not(target_os = "macos"))]
pub const CLOSE_TAB_KEY: &str = "ctrl-w";

pub const NEXT_TAB_KEY: &str = "ctrl-tab";
pub const PREVIOUS_TAB_KEY: &str = "ctrl-shift-tab";

#[cfg(target_os = "macos")]
const QUIT_KEY: &str = "cmd-q";
#[cfg(not(target_os = "macos"))]
const QUIT_KEY: &str = "ctrl-q";

pub fn init(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.bind_keys([
        KeyBinding::new(OPEN_FOLDER_KEY, OpenFolder, None),
        KeyBinding::new(CLOSE_TAB_KEY, CloseTab, None),
        KeyBinding::new(NEXT_TAB_KEY, NextTab, None),
        KeyBinding::new(PREVIOUS_TAB_KEY, PreviousTab, None),
        KeyBinding::new(QUIT_KEY, Quit, None),
    ]);
    cx.set_menus([
        Menu::new("OnlyCode").items([MenuItem::action("Quit OnlyCode", Quit)]),
        Menu::new("File").items([
            MenuItem::action("Open Folder…", OpenFolder),
            MenuItem::action("Close Tab", CloseTab),
        ]),
        Menu::new("Window").items([
            MenuItem::action("Next Tab", NextTab),
            MenuItem::action("Previous Tab", PreviousTab),
        ]),
    ]);
}
