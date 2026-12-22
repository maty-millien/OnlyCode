use gpui::{Context, Div, Pixels, Stateful, div, prelude::*, px};

use crate::{
    icon,
    island::{self, MARGIN},
    mock_chats, theme,
    workspace::Workspace,
};

pub const WIDTH: Pixels = px(260.);
const WINDOW_BUTTONS_HEIGHT: Pixels = px(50.);
const ACTIONS: [Action; 3] = [
    Action {
        label: "New chat",
        icon: (
            "edit",
            include_bytes!("../../../assets/icons/interface/edit.svg"),
        ),
    },
    Action {
        label: "Search",
        icon: (
            "search",
            include_bytes!("../../../assets/icons/interface/search.svg"),
        ),
    },
    Action {
        label: "Plugins",
        icon: (
            "puzzle",
            include_bytes!("../../../assets/icons/interface/puzzle.svg"),
        ),
    },
];
const SETTINGS: Action = Action {
    label: "Settings",
    icon: (
        "settings",
        include_bytes!("../../../assets/icons/interface/settings.svg"),
    ),
};

struct Action {
    label: &'static str,
    icon: (&'static str, &'static [u8]),
}

pub fn render(selected: usize, cx: &mut Context<Workspace>) -> impl IntoElement + use<> {
    island::render()
        .w(WIDTH)
        .flex_none()
        .debug_selector(|| "chat-sidebar".into())
        .ml(MARGIN)
        .pt(WINDOW_BUTTONS_HEIGHT)
        .child(div().px_2().children(ACTIONS.map(render_action)))
        .child(render_heading())
        .child(render_chats(selected, cx))
        .child(div().p_2().child(render_action(SETTINGS)))
}

fn render_row(id: impl Into<gpui::ElementId>) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .px_2()
        .py_1()
        .rounded_md()
        .hover(|style| style.bg(theme::hover()))
}

fn render_action(action: Action) -> impl IntoElement {
    let (icon_name, icon_data) = action.icon;
    render_row(action.label)
        .debug_selector(|| format!("action-{}", action.label))
        .child(icon::render(icon_name, icon_data))
        .child(action.label)
}

fn render_heading() -> Div {
    div()
        .px_4()
        .pt_5()
        .pb_1()
        .text_color(theme::icon())
        .child("Recents")
}

fn render_chats(selected: usize, cx: &mut Context<Workspace>) -> impl IntoElement + use<> {
    let titles = mock_chats::TITLES.iter().enumerate();
    div()
        .id("chats")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .px_2()
        .children(titles.map(|(index, title)| render_chat(index, title, index == selected, cx)))
}

fn render_chat(
    index: usize,
    title: &'static str,
    is_selected: bool,
    cx: &mut Context<Workspace>,
) -> impl IntoElement + use<> {
    render_row(("chat", index))
        .debug_selector(|| {
            let state = if is_selected { "selected-" } else { "" };
            format!("{state}chat-{index}")
        })
        .cursor_pointer()
        .when(is_selected, |row| row.bg(theme::hover()))
        .on_click(cx.listener(move |this, _, _, cx| this.select_chat(index, cx)))
        .child(div().min_w_0().truncate().child(title))
}
