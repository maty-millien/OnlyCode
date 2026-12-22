use std::time::{Duration, Instant};

use gpui::{Context, Pixels, Task, Window, px};
use project::Entry;

use super::Workspace;
use crate::{
    entry_list::{self, ROW_HEIGHT},
    island::MARGIN,
    sidebar,
};

pub(super) const SHOW_DELAY: Duration = Duration::from_millis(500);
const WARM_PERIOD: Duration = Duration::from_millis(200);

#[derive(Clone, Copy, PartialEq)]
pub enum Part {
    Row,
    Label,
}

pub struct FullName {
    index: usize,
    hovered: Option<Part>,
    max_width: Pixels,
    is_visible: bool,
    _show: Option<Task<()>>,
}

impl Workspace {
    pub fn visible_full_name(&self, index: usize) -> Option<Pixels> {
        let full_name = self.full_name.as_ref()?;
        (full_name.is_visible && full_name.index == index).then_some(full_name.max_width)
    }

    pub fn hover_name(
        &mut self,
        index: usize,
        part: Part,
        is_hovered: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        let current = self.full_name.as_mut().filter(|it| it.index == index);
        match (current, is_hovered) {
            (Some(current), true) => current.hovered = Some(part),
            (Some(current), false) if current.hovered == Some(part) => self.hide_full_name(cx),
            (None, true) => self.start_full_name(index, part, window, cx),
            _ => {}
        }
    }

    fn hide_full_name(&mut self, cx: &mut Context<Self>) {
        if self.full_name.take().is_some_and(|it| it.is_visible) {
            self.full_name_hidden_at = Some(cx.background_executor().now());
            cx.notify();
        }
    }

    pub fn reset_full_name(&mut self, cx: &mut Context<Self>) {
        self.hide_full_name(cx);
        self.full_name_hidden_at = None;
    }

    pub(super) fn dismiss_full_name(&mut self, cx: &mut Context<Self>) {
        if let Some(full_name) = &mut self.full_name {
            full_name.is_visible = false;
            full_name.hovered = Some(Part::Row);
            full_name._show = None;
            cx.notify();
        }
    }

    pub fn fit_sidebar(&mut self, window: &Window, cx: &mut Context<Self>) {
        let widths = self
            .visible_entries()
            .map(|entry| entry_list::fitting_width(entry, window));
        if let Some(width) = widths.reduce(Pixels::max) {
            self.sidebar_width = sidebar::fit_width(width.ceil(), window.viewport_size().width);
            cx.notify();
        }
    }

    fn start_full_name(
        &mut self,
        index: usize,
        part: Part,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.hide_full_name(cx);
        if !self.is_name_cut(index, window) {
            return;
        }
        let is_visible = self.is_warm(cx.background_executor().now());
        self.full_name = Some(FullName {
            index,
            hovered: Some(part),
            max_width: window.viewport_size().width - MARGIN * 2.,
            is_visible,
            _show: (!is_visible).then(|| Self::show_later(cx)),
        });
        cx.notify();
    }

    fn show_later(cx: &Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SHOW_DELAY).await;
            this.update(cx, Self::show_full_name).ok();
        })
    }

    fn show_full_name(&mut self, cx: &mut Context<Self>) {
        if let Some(full_name) = &mut self.full_name {
            full_name.is_visible = true;
            cx.notify();
        }
    }

    fn is_warm(&self, now: Instant) -> bool {
        let hidden_at = self.full_name_hidden_at;
        hidden_at.is_some_and(|hidden_at| now.duration_since(hidden_at) < WARM_PERIOD)
    }

    fn is_name_cut(&self, index: usize, window: &Window) -> bool {
        let mut entries = self.project.iter().flat_map(|project| project.entries());
        let sidebar_width = sidebar::fit_width(self.sidebar_width, window.viewport_size().width);
        entries
            .nth(index)
            .is_some_and(|entry| entry_list::fitting_width(entry, window) > sidebar_width)
    }

    fn visible_entries(&self) -> impl Iterator<Item = &Entry> {
        let scroll = &self.scroll.0.borrow().base_handle;
        let first = (-scroll.offset().y).max(px(0.)) / ROW_HEIGHT;
        let last = first + scroll.bounds().size.height / ROW_HEIGHT;
        let entries = self.project.iter().flat_map(|project| project.entries());
        entries
            .take(last.ceil() as usize)
            .skip(first.floor() as usize)
    }
}
