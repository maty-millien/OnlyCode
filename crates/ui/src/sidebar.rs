use gpui::{Action, ClickEvent, Context, Div, Empty, Pixels, div, prelude::*, px};

use crate::{
    change_list, entry_list, icon,
    island::{self, MARGIN},
    menu::{ShowChanges, ShowFiles},
    reveal::Frame,
    theme, tooltip,
    workspace::Workspace,
};

pub const DEFAULT_WIDTH: Pixels = px(260.);
const MIN_WIDTH: Pixels = px(160.);
const MIN_MAIN_AREA_WIDTH: Pixels = px(200.);
const RESIZE_HANDLE_WIDTH: Pixels = px(12.);
pub const PADDING: Pixels = px(20.);
pub const ROW_MARGIN: Pixels = px(8.);
pub const ROW_PADDING: Pixels = px(12.);

const FOLDER: &[u8] = include_bytes!("../../../assets/icons/interface/folder.svg");
const COMPARE: &[u8] = include_bytes!("../../../assets/icons/interface/git-compare.svg");

pub struct ResizeSidebar;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarView {
    Files,
    Changes,
}

pub fn fit_width(width: Pixels, window_width: Pixels, chat_width: Pixels) -> Pixels {
    width
        .min(window_width - chat_width - MIN_MAIN_AREA_WIDTH - MARGIN * 4.)
        .max(MIN_WIDTH)
}

pub fn render(
    workspace: &Workspace,
    width: Pixels,
    frame: Frame,
    cx: &mut Context<Workspace>,
) -> Option<impl IntoElement + use<>> {
    let project = workspace.project.as_ref()?;
    let content = match workspace.panels.view {
        SidebarView::Files => {
            let count = project.entries().len();
            entry_list::render(count, frame, &workspace.scroll, cx).into_any_element()
        }
        SidebarView::Changes => change_list::render(workspace, cx).into_any_element(),
    };
    Some(
        island::render()
            .w(width)
            .flex_none()
            .debug_selector(|| "sidebar".into())
            .on_scroll(cx.listener(|this, _, _, cx| this.reset_full_name(cx)))
            .mr(MARGIN)
            .pb_4()
            .child(render_header(project.name(), workspace, cx))
            .child(content)
            .child(render_resize_handle(cx)),
    )
}

fn render_header(name: String, workspace: &Workspace, cx: &mut Context<Workspace>) -> Div {
    let count = workspace.review.read(cx).files.len();
    let shown = workspace.panels.view;
    div()
        .flex()
        .items_center()
        .pl(PADDING)
        .pr_3()
        .pt(px(10.))
        .pb(px(6.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_weight(gpui::FontWeight::BOLD)
                .child(name),
        )
        .child(render_tab(SidebarView::Files, shown, None, cx))
        .child(render_tab(
            SidebarView::Changes,
            shown,
            (count > 0).then_some(count),
            cx,
        ))
}

fn render_tab(
    view: SidebarView,
    shown: SidebarView,
    count: Option<usize>,
    cx: &mut Context<Workspace>,
) -> impl IntoElement + use<> {
    let (name, icon, label, action): (_, _, _, &dyn Action) = match view {
        SidebarView::Files => ("folder", FOLDER, "Files", &ShowFiles),
        SidebarView::Changes => ("git-compare", COMPARE, "Changes", &ShowChanges),
    };
    div()
        .id(name)
        .debug_selector(|| format!("show-{view:?}"))
        .flex_none()
        .flex()
        .items_center()
        .gap_1()
        .px_2()
        .py_1()
        .rounded_md()
        .cursor_pointer()
        .when(view == shown, |tab| tab.bg(theme::hover()))
        .hover(|style| style.bg(theme::hover()))
        .tooltip(tooltip::for_action(label, action))
        .on_click(cx.listener(move |this, _, _, cx| this.show_sidebar(view, cx)))
        .child(icon::render(&format!("tab-{name}"), icon))
        .children(count.map(|count| count.to_string()))
}

fn render_resize_handle(cx: &mut Context<Workspace>) -> impl IntoElement + use<> {
    div()
        .id("resize-sidebar")
        .debug_selector(|| "resize-sidebar".into())
        .absolute()
        .top_0()
        .left(-RESIZE_HANDLE_WIDTH / 2.)
        .h_full()
        .w(RESIZE_HANDLE_WIDTH)
        .occlude()
        .cursor_col_resize()
        .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
            if event.click_count() == 2 {
                this.fit_sidebar(window, cx);
            }
        }))
        .on_drag(ResizeSidebar, |_, _, _, cx| cx.new(|_| Empty))
}
