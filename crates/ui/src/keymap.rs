use gpui::{App, KeyBinding};

use crate::menu::*;

#[cfg(target_os = "macos")]
macro_rules! main {
    ($key:literal) => {
        concat!("cmd-", $key)
    };
}

#[cfg(not(target_os = "macos"))]
macro_rules! main {
    ($key:literal) => {
        concat!("ctrl-", $key)
    };
}

pub const OPEN_FOLDER: &str = main!("o");
pub const CLOSE_TAB: &str = main!("w");
pub const NEXT_TAB: &str = "ctrl-tab";
pub const PREVIOUS_TAB: &str = "ctrl-shift-tab";
pub const DIFF_CONTEXT: &str = "Diff";
pub const SEARCH_CONTEXT: &str = "Search";
const DIFF: Option<&str> = Some(DIFF_CONTEXT);
const SEARCH: Option<&str> = Some(SEARCH_CONTEXT);
#[cfg(target_os = "macos")]
pub const REVERT: &str = "ctrl-cmd-right";
#[cfg(not(target_os = "macos"))]
pub const REVERT: &str = "ctrl-alt-r";

pub fn init(cx: &mut App) {
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.bind_keys(global_keys());
    cx.bind_keys(diff_keys());
    cx.bind_keys(search_keys());
}

fn global_keys() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new(OPEN_FOLDER, OpenFolder, None),
        KeyBinding::new(CLOSE_TAB, CloseTab, None),
        KeyBinding::new(NEXT_TAB, NextTab, None),
        KeyBinding::new(PREVIOUS_TAB, PreviousTab, None),
        KeyBinding::new(main!("q"), Quit, None),
        KeyBinding::new("escape", HideFullName, None),
        KeyBinding::new("f7", NextChange, None),
        KeyBinding::new("shift-f7", PreviousChange, None),
        KeyBinding::new(main!("b"), ToggleChat, None),
        KeyBinding::new(main!("alt-b"), ToggleSidebar, None),
        KeyBinding::new(main!("="), ZoomIn, None),
        KeyBinding::new(main!("+"), ZoomIn, None),
        KeyBinding::new(main!("-"), ZoomOut, None),
        KeyBinding::new(main!("0"), ResetZoom, None),
        KeyBinding::new(main!("z"), UndoRevert, None),
    ]
}

fn diff_keys() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("space", ToggleReviewed, DIFF),
        KeyBinding::new("alt-right", NextFile, DIFF),
        KeyBinding::new("alt-left", PreviousFile, DIFF),
        KeyBinding::new("f4", OpenFile, DIFF),
        KeyBinding::new(main!("c"), Copy, DIFF),
        KeyBinding::new(main!("f"), Find, DIFF),
        KeyBinding::new(REVERT, RevertChange, DIFF),
    ]
}

fn search_keys() -> Vec<KeyBinding> {
    vec![
        KeyBinding::new("escape", CloseSearch, SEARCH),
        KeyBinding::new("enter", FindNext, SEARCH),
        KeyBinding::new("shift-enter", FindPrevious, SEARCH),
        KeyBinding::new(main!("c"), Copy, SEARCH),
        KeyBinding::new(main!("v"), Paste, SEARCH),
        KeyBinding::new(main!("f"), Find, SEARCH),
        KeyBinding::new("f4", OpenFile, SEARCH),
    ]
}
