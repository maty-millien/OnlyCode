use std::rc::Rc;

use gpui::{Context, Div, SharedString, Window, div, prelude::*};

use super::{
    DiffView, content::Columns, drawing::blocks::Blocks, drawing::gutter::Gutter,
    drawing::overview, row_list, side::Side,
};
use crate::{code::Metrics, theme};

pub fn render_message(message: SharedString) -> Div {
    div()
        .debug_selector(|| "diff-message".into())
        .px_5()
        .font_family(".SystemUIFont")
        .text_sm()
        .text_color(theme::line_number_on_change())
        .child(message)
}

impl DiffView {
    pub(super) fn render_content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let message = match &self.content {
            None => self.is_slow.then(|| "Comparing…".into()),
            Some(Err(message)) => Some(message.clone()),
            Some(Ok(content)) => content.message(),
        };
        match message {
            Some(message) => render_message(message),
            None => {
                self.arrange(window, cx);
                self.render_columns(cx).unwrap_or_else(div)
            }
        }
    }

    fn arrange(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let width = self.scrolling.viewport.width();
        let metrics = Metrics::read(cx);
        let Some(Ok(content)) = &mut self.content else {
            return;
        };
        if width == gpui::Pixels::ZERO {
            return;
        }
        let gutter = Gutter::new(content, metrics).width;
        let free = width - gutter - overview::WIDTH;
        let pane = match content.columns() {
            Columns::Both => free / 2.,
            Columns::Only(_) => free,
        };
        let text = (pane - row_list::TEXT_LEFT - row_list::TEXT_RIGHT).floor();
        if let Some(last) = content.update_flow(text, &self.folding, cx) {
            self.scrolling.keep_place(&last);
        }
        self.resolve_start(cx);
        self.scroll_to_pointer(window, cx);
        if let Some(Ok(content)) = &self.content {
            self.scrolling.apply(content, metrics.line_height);
        }
    }

    fn render_columns(&self, cx: &mut Context<Self>) -> Option<Div> {
        let content = self.content()?;
        let metrics = Metrics::read(cx);
        let reviewed: Rc<[bool]> = self.reviewed(cx).into();
        let viewport = (self.scrolling.position, self.scrolling.height());
        let gutter = Gutter::new(content, metrics);
        let gutter = gutter.render(content, &reviewed, self.scrolling.current(), cx);
        let pane =
            |side, cx: &mut Context<Self>| row_list::render(self, side, reviewed.clone(), cx);
        let columns = div().relative().flex().on_scroll(cx.listener(Self::scroll));
        let columns = columns.child(Blocks::new(content, reviewed.clone(), metrics).render());
        let columns = match content.columns() {
            Columns::Both => columns
                .children(pane(Side::Old, cx))
                .child(gutter)
                .children(pane(Side::New, cx)),
            Columns::Only(side) => columns.child(gutter).children(pane(side, cx)),
        };
        Some(columns.child(overview::render(content, reviewed.clone(), viewport, cx)))
    }
}
