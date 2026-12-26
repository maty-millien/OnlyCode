mod content;
mod context_menu;
mod drawing;
mod layout;
mod loading;
mod navigating;
mod pane;
mod reverting;
mod reviewing;
mod row_list;
pub mod rows;
mod scrolling;
mod search;
mod selection;
mod side;
pub mod viewport;

use std::{path::PathBuf, sync::Arc};

use gpui::{
    Context, Entity, EventEmitter, MouseButton, ScrollEvent, SharedString, Task, Window, div,
    prelude::*,
};
use project::{FileDiff, Version, Whitespace};

use crate::{code::Metrics, review::Review, theme};
use content::Content;
use context_menu::ContextMenu;
pub use navigating::Start;
use pane::Pane;
pub use rows::folding::Folding;
use scrolling::Scrolling;
use search::Search;
use selection::{Selection, selecting::Drag};
use side::Side;

pub enum Event {
    OpenFile,
    Revert(Arc<FileDiff>, usize),
}

pub struct DiffView {
    pub path: PathBuf,
    review: Entity<Review>,
    version: Option<(Version, Whitespace)>,
    content: Option<Result<Content, SharedString>>,
    start: Option<Start>,
    scrolling: Scrolling,
    folding: Folding,
    selection: Option<Selection>,
    drag: Option<Drag>,
    search: Search,
    menu: Option<ContextMenu>,
    loading: Option<Task<()>>,
    is_slow: bool,
}

impl EventEmitter<Event> for DiffView {}

impl DiffView {
    pub fn new(
        path: PathBuf,
        review: Entity<Review>,
        start: Start,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&review, |_, _, cx| cx.notify()).detach();
        let mut view = Self {
            path,
            review,
            version: None,
            content: None,
            start: Some(start),
            scrolling: Scrolling::default(),
            folding: Folding::default(),
            selection: None,
            drag: None,
            search: Search::default(),
            menu: None,
            loading: None,
            is_slow: false,
        };
        view.refresh(cx);
        view.watch_slowness(cx);
        view
    }

    pub fn folding(&self) -> &Folding {
        &self.folding
    }

    pub fn restore_folding(&mut self, folding: Folding) {
        self.folding = folding;
    }

    pub fn has_file(&self) -> bool {
        self.content().is_none_or(|content| content.has_file)
    }

    fn content(&self) -> Option<&Content> {
        self.content.as_ref()?.as_ref().ok()
    }

    fn pane_mut(&mut self, side: Side) -> Option<&mut Pane> {
        let content = self.content.as_mut()?.as_mut().ok()?;
        Some(match side {
            Side::Old => &mut content.old,
            Side::New => &mut content.new,
        })
    }

    fn scroll(&mut self, event: &ScrollEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.scrolling
            .scroll(event.delta.pixel_delta(window.line_height()));
        cx.notify();
    }
}

impl Render for DiffView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let metrics = Metrics::read(cx);
        let stop = |view: &mut Self| view.drag = None;
        div()
            .debug_selector(|| "diff-view".into())
            .relative()
            .flex_1()
            .min_h_0()
            .mb_4()
            .flex()
            .font_family(theme::CODE_FONT)
            .text_size(metrics.font_size)
            .line_height(metrics.line_height)
            .on_mouse_move(cx.listener(Self::drag))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(move |view, _, _, _| stop(view)),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(move |view, _, _, _| stop(view)),
            )
            .child(self.scrolling.viewport.measure())
            .child(self.render_content(window, cx).size_full())
            .children(search::bar::render(self, cx))
            .children(self.render_menu(cx))
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
pub use tests::show_everything;
