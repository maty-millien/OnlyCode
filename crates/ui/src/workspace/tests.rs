mod acting;
mod diffs;
mod file_tabs;
mod folders;
mod names;
mod painting;
mod reading;
mod reviews;
mod support;

use std::{fs, process::Command, time::Duration};

use gpui::{
    Entity, Modifiers, MouseButton, ScrollDelta, ScrollEvent, TestAppContext, VisualTestContext,
    point, px, size,
};
use highlight::Token;
use tempfile::TempDir;

use super::*;
use crate::{entry_list::ROW_HEIGHT, keymap, menu};
use support::*;

#[gpui::test]
fn opens_a_folder_and_toggles_its_directories(cx: &mut TestAppContext) {
    let folder = sample_folder();
    let (workspace, window) = open_window(Some("/missing-folder".into()), cx);
    assert!(error(&workspace, &window).is_some());

    let (workspace, mut window) = open_window(None, cx);
    let cx = &mut window;
    let failure = Err(std::io::Error::other("no file picker").into());
    workspace.update(cx, |workspace, cx| workspace.open_choice(failure, cx));
    assert_eq!(error(&workspace, cx).as_deref(), Some("no file picker"));

    assert_eq!(
        cx.debug_bounds("chat-sidebar").unwrap().left(),
        island::MARGIN
    );
    assert!(cx.debug_bounds("selected-chat-0").is_some());
    click("chat-2", cx);
    assert!(cx.debug_bounds("selected-chat-2").is_some());
    assert!(cx.debug_bounds("selected-chat-0").is_none());

    let settings = cx.debug_bounds("action-Settings").unwrap();
    let last_chat = cx.debug_bounds("chat-17").unwrap();
    assert!(settings.top() >= last_chat.bottom());

    click("open-folder", cx);
    choose(&folder, cx);
    assert_eq!(error(&workspace, cx), None);
    assert!(cx.debug_bounds("open-folder").is_none());
    assert_eq!(names(&workspace, cx), ["app", "README.md"]);
    let folder_icon = cx.debug_bounds("icon-folder-app").unwrap();
    let file_icon = cx.debug_bounds("icon-readme").unwrap();
    assert_eq!(file_icon.left(), folder_icon.left());
    assert_eq!(file_icon.size, folder_icon.size);
    click("entry-0", cx);
    assert!(cx.debug_bounds("icon-folder-app-open").is_some());
    click("entry-0", cx);
    assert!(cx.debug_bounds("icon-chevron").is_none());
    assert!(cx.debug_bounds("icon-folder-open").is_none());

    use_icon_pack("plain", cx);
    let folder_icon = cx.debug_bounds("icon-folder").unwrap();
    let file_icon = cx.debug_bounds("icon-file").unwrap();
    assert_eq!(file_icon.left(), folder_icon.left());
    assert_eq!(file_icon.size, folder_icon.size);
    assert_eq!(file_icon.size.width, file_icon::SIZE);
    assert!(cx.debug_bounds("icon-readme").is_none());
    assert_eq!(checked_icon_packs(cx), ["plain"]);
    use_icon_pack("missing", cx);
    assert!(error(&workspace, cx).is_some());
    use_icon_pack("file-icons", cx);
    assert_eq!(error(&workspace, cx), None);
    assert!(cx.debug_bounds("icon-book").is_some());
    let window_width = cx.update(|window, _| window.viewport_size().width);
    assert_eq!(
        cx.debug_bounds("entry-0").unwrap().right(),
        window_width - island::MARGIN - sidebar::ROW_MARGIN
    );

    assert_eq!(sidebar_width(cx), sidebar::DEFAULT_WIDTH);
    let island = cx.debug_bounds("sidebar").unwrap();
    let window_height = cx.update(|window, _| window.viewport_size().height);
    assert_eq!(island.top(), island::MARGIN);
    assert_eq!(island.bottom(), window_height - island::MARGIN);
    let handle = cx.debug_bounds("resize-sidebar").unwrap();
    let sidebar_edge = cx.debug_bounds("sidebar").unwrap().left();
    assert_eq!(handle.center().x, sidebar_edge);
    drag_sidebar_to(window_width - px(400.), cx);
    assert_eq!(sidebar_width(cx), px(400.) - island::MARGIN);
    drag_sidebar_to(window_width - px(20.), cx);
    assert_eq!(sidebar_width(cx), px(160.));
    drag_sidebar_to(px(10.), cx);
    assert_eq!(
        sidebar_width(cx),
        window_width - chat_sidebar::WIDTH - px(200.) - island::MARGIN * 4.
    );
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.run_until_parked();
    assert_eq!(
        sidebar_width(cx),
        px(600.) - chat_sidebar::WIDTH - island::MARGIN * 4.
    );
    let window_width = px(800.);

    let long_failure = Err(std::io::Error::other("long error ".repeat(100)).into());
    workspace.update(cx, |workspace, cx| workspace.open_choice(long_failure, cx));
    cx.run_until_parked();
    assert_eq!(
        cx.debug_bounds("entry-0").unwrap().right(),
        window_width - island::MARGIN - sidebar::ROW_MARGIN
    );

    click("entry-0", cx);
    assert_eq!(names(&workspace, cx), ["app", "main.rs", "README.md"]);
    assert!(cx.debug_bounds("icon-folder").is_none());
    assert!(cx.debug_bounds("icon-folder-open").is_some());
    let icon = cx.debug_bounds("icon-folder-open").unwrap();
    let guide = cx.debug_bounds("guide-1-0").unwrap();
    assert_eq!(guide.center().x, icon.center().x);
    let row = cx.debug_bounds("entry-0").unwrap();
    assert_eq!(icon.left(), row.left() + sidebar::ROW_PADDING);
    let sidebar = cx.debug_bounds("sidebar").unwrap();
    assert_eq!(row.left() - sidebar.left(), sidebar::ROW_MARGIN);
    let (folder_name, file_name) = (cx.debug_bounds("name-0"), cx.debug_bounds("name-1"));
    let indent = file_name.unwrap().left() - folder_name.unwrap().left();
    assert_eq!(indent, px(28.));
    let row = cx.debug_bounds("entry-1").unwrap();
    assert_eq!(guide.top() - row.top(), px(4.));
    assert_eq!(row.bottom() - guide.bottom(), px(4.));
    assert!(cx.debug_bounds("guide-0-0").is_none());

    cx.simulate_keystrokes(keymap::OPEN_FOLDER);
    assert!(cx.did_prompt_for_paths());
    cx.simulate_path_prompt_response(|_| None);
    cx.run_until_parked();
    assert_eq!(names(&workspace, cx), ["app", "main.rs", "README.md"]);

    click("entry-0", cx);
    assert_eq!(names(&workspace, cx), ["app", "README.md"]);

    fs::remove_dir_all(folder.path().join("app")).unwrap();
    click("entry-0", cx);
    assert!(error(&workspace, cx).is_some());

    let repository = sample_folder();
    git(&repository, &["init"]);
    git(&repository, &["add", "README.md", "app"]);
    cx.simulate_keystrokes(keymap::OPEN_FOLDER);
    choose(&repository, cx);
    assert!(cx.debug_bounds("status-0-Added").is_some());
    assert!(cx.debug_bounds("status-1-Added").is_some());
    click("entry-0", cx);
    assert!(cx.debug_bounds("status-0-Added").is_some());
    click("entry-0", cx);

    let identity = ["-c", "user.name=a", "-c", "user.email=a"];
    let commit = ["-c", "commit.gpgsign=false", "commit", "-m", "first"];
    git(&repository, &[&identity[..], &commit[..]].concat());
    refresh_changes(cx);
    assert!(cx.debug_bounds("status-0-Added").is_none());
    assert!(cx.debug_bounds("status-1-Added").is_none());

    fs::write(repository.path().join("README.md"), "edited").unwrap();
    fs::write(repository.path().join("app/main.rs"), "edited").unwrap();
    refresh_changes(cx);
    assert!(cx.debug_bounds("status-1-Modified").is_some());
    assert!(cx.debug_bounds("status-0-Modified").is_some());

    assert!(cx.debug_bounds("file-view").is_none());
    click("entry-1", cx);
    assert!(cx.debug_bounds("file-view").is_some());
    assert!(cx.debug_bounds("line-0").is_some());
    assert!(cx.debug_bounds("line-1").is_none());
    let readme = repository.path().canonicalize().unwrap().join("README.md");
    workspace.read_with(cx, |workspace, cx| {
        assert!(workspace.is_open(&readme, cx));
        assert!(!workspace.is_open(repository.path(), cx));
    });

    let text = format!("{}\t`b`\t`c`", "- a\n".repeat(600));
    fs::write(&readme, text).unwrap();
    click("entry-1", cx);
    let highlights = highlights(&workspace, cx);
    assert_eq!(highlights.len(), 601);
    let strings = ["`b`", "`c`"].map(|text| (text.to_owned(), Token::String));
    assert_eq!(highlights[600], strings);

    fs::write(&readme, [0xff]).unwrap();
    click("entry-1", cx);
    assert!(cx.debug_bounds("error").is_some());
    assert!(cx.debug_bounds("file-view").is_some());

    cx.simulate_keystrokes(keymap::OPEN_FOLDER);
    choose(&repository, cx);
    assert!(cx.debug_bounds("error").is_none());
    assert!(cx.debug_bounds("file-view").is_none());
}
