use gpui::{
    AnyElement, ClipboardItem, Context, MouseButton, MouseDownEvent, Pixels, Point, Window,
    anchored, deferred, div, prelude::*, px,
};

use super::{DiffView, Event, side::Side};
use crate::theme;

#[derive(Clone)]
pub struct ContextMenu {
    position: Point<Pixels>,
    line: usize,
    change: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Item {
    Copy,
    CopyLocation,
    OpenFile,
    ToggleReviewed,
    Revert,
}

impl Item {
    fn label(self) -> &'static str {
        match self {
            Self::Copy => "Copy",
            Self::CopyLocation => "Copy Path and Line",
            Self::OpenFile => "Open File",
            Self::ToggleReviewed => "Mark as Reviewed or Unread",
            Self::Revert => "Revert Change",
        }
    }
}

impl DiffView {
    pub(super) fn open_menu(
        &mut self,
        side: Side,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let point = self.point_at(side, event.position, window, cx);
        let Some((content, point)) = self.content().zip(point) else {
            return;
        };
        let change = content.pane(side).changes.get(&point.line);
        let change = change.map(|change| change.index);
        self.menu = Some(ContextMenu {
            position: event.position,
            line: point.line,
            change,
        });
        cx.notify();
    }

    pub fn close_menu(&mut self, cx: &mut Context<Self>) -> bool {
        cx.notify();
        self.menu.take().is_some()
    }

    pub(super) fn render_menu(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let menu = self.menu.as_ref()?;
        let items = self.menu_items(menu.change.is_some()).into_iter();
        let list = div()
            .debug_selector(|| "context-menu".into())
            .occlude()
            .min_w(px(180.))
            .p_1()
            .rounded_md()
            .border_1()
            .border_color(theme::border())
            .bg(theme::background())
            .font_family(".SystemUIFont")
            .text_sm()
            .on_mouse_down_out(cx.listener(|view, _, _, cx| {
                view.close_menu(cx);
            }))
            .children(items.map(|item| {
                div()
                    .id(item.label())
                    .debug_selector(|| format!("menu-{item:?}"))
                    .px_2()
                    .py_1()
                    .rounded_md()
                    .cursor_pointer()
                    .hover(|style| style.bg(theme::hover()))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |view, _, _, cx| view.choose_item(item, cx)))
                    .child(item.label())
            }));
        let menu = anchored()
            .position(menu.position)
            .snap_to_window_with_margin(px(8.))
            .child(list);
        Some(deferred(menu).with_priority(1).into_any_element())
    }

    fn menu_items(&self, is_on_change: bool) -> Vec<Item> {
        let has_selection = self.selection.as_ref().is_some_and(|it| !it.is_empty());
        let can_revert = self.content().is_some_and(super::Content::can_revert);
        [
            (Item::Copy, has_selection),
            (Item::CopyLocation, true),
            (Item::OpenFile, self.has_file()),
            (Item::ToggleReviewed, is_on_change),
            (Item::Revert, is_on_change && can_revert),
        ]
        .into_iter()
        .filter_map(|(item, is_shown)| is_shown.then_some(item))
        .collect()
    }

    fn choose_item(&mut self, item: Item, cx: &mut Context<Self>) {
        let Some(menu) = self.menu.take() else {
            return;
        };
        cx.notify();
        match (item, menu.change) {
            (Item::Copy, _) => self.copy(cx),
            (Item::CopyLocation, _) => {
                let location = format!("{}:{}", self.path.display(), menu.line + 1);
                cx.write_to_clipboard(ClipboardItem::new_string(location));
            }
            (Item::OpenFile, _) => cx.emit(Event::OpenFile),
            (Item::ToggleReviewed, Some(change)) => {
                self.toggle(change, cx);
            }
            (Item::Revert, Some(change)) => self.revert(change, cx),
            (Item::ToggleReviewed | Item::Revert, None) => {}
        }
    }
}
