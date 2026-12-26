use gpui::{Action, App, Menu, MenuItem, actions};
use icons::IconPack;
use project::Whitespace;

use crate::{file_icon, settings};

actions!(
    onlycode,
    [
        CloseSearch,
        CloseTab,
        Copy,
        Find,
        FindNext,
        FindPrevious,
        HideFullName,
        NextChange,
        NextFile,
        NextTab,
        OpenFile,
        OpenFolder,
        Paste,
        PreviousChange,
        PreviousFile,
        PreviousTab,
        Quit,
        ResetZoom,
        RevertChange,
        ShowChanges,
        ShowFiles,
        ToggleChat,
        ToggleFolds,
        ToggleReviewed,
        ToggleSidebar,
        ToggleWhitespace,
        ToggleWrap,
        UndoRevert,
        ZoomIn,
        ZoomOut
    ]
);

#[derive(Clone, PartialEq, Action)]
#[action(namespace = onlycode, no_json)]
pub struct UseIconPack {
    pub name: String,
}

pub fn update(cx: &mut App) {
    cx.set_menus([
        Menu::new("OnlyCode").items([MenuItem::action("Quit OnlyCode", Quit)]),
        Menu::new("File").items([
            MenuItem::action("Open Folder…", OpenFolder),
            MenuItem::action("Close Tab", CloseTab),
        ]),
        Menu::new("Edit").items([
            MenuItem::action("Undo Revert", UndoRevert),
            MenuItem::separator(),
            MenuItem::action("Copy", Copy),
            MenuItem::action("Find…", Find),
        ]),
        view_menu(cx),
        review_menu(cx),
        Menu::new("Window").items([
            MenuItem::action("Next Tab", NextTab),
            MenuItem::action("Previous Tab", PreviousTab),
        ]),
    ]);
}

fn view_menu(cx: &App) -> Menu {
    Menu::new("View").items([
        MenuItem::submenu(icon_pack_menu(cx)),
        MenuItem::separator(),
        MenuItem::action("Files", ShowFiles),
        MenuItem::action("Changes", ShowChanges),
        MenuItem::action("Show or Hide Chats", ToggleChat),
        MenuItem::action("Show or Hide Files and Changes", ToggleSidebar),
        MenuItem::separator(),
        MenuItem::action("Bigger Code", ZoomIn),
        MenuItem::action("Smaller Code", ZoomOut),
        MenuItem::action("Default Code Size", ResetZoom),
    ])
}

fn review_menu(cx: &App) -> Menu {
    let settings = settings::get(cx);
    let ignores_whitespace = settings.whitespace == Whitespace::Ignored;
    Menu::new("Review").items([
        MenuItem::action("Mark as Reviewed", ToggleReviewed),
        MenuItem::action("Revert Change", RevertChange),
        MenuItem::separator(),
        MenuItem::action("Next Change", NextChange),
        MenuItem::action("Previous Change", PreviousChange),
        MenuItem::action("Next File", NextFile),
        MenuItem::action("Previous File", PreviousFile),
        MenuItem::action("Open File", OpenFile),
        MenuItem::separator(),
        MenuItem::action("Hide Unchanged Lines", ToggleFolds).checked(settings.folds_lines),
        MenuItem::action("Wrap Long Lines", ToggleWrap).checked(settings.wraps_lines),
        MenuItem::action("Ignore Whitespace", ToggleWhitespace).checked(ignores_whitespace),
    ])
}

fn icon_pack_menu(cx: &App) -> Menu {
    let items = IconPack::available().into_iter().map(|name| {
        let is_active = name == file_icon::active_pack(cx);
        MenuItem::action(name.clone(), UseIconPack { name }).checked(is_active)
    });
    Menu::new("File Icons").items(items)
}
