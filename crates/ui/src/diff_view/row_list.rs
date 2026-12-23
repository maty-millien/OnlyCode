use std::{ops::Range, rc::Rc};

use gpui::{
    AnyElement, ClickEvent, Context, Div, ListHorizontalSizingBehavior, MouseButton, div,
    prelude::*, px, uniform_list,
};
use project::ChangeKind;

use super::{
    DiffView, pane::Pane, rows::Row, rows::folding::enclosing, rows::wrapping::Piece, side::Side,
};
use crate::{
    code::{self, Background, Metrics},
    settings, theme,
};

pub const TEXT_LEFT: gpui::Pixels = px(20.);
pub const TEXT_RIGHT: gpui::Pixels = px(12.);
const REVIEWED_OPACITY: f32 = 0.7;

pub fn render(
    view: &DiffView,
    side: Side,
    reviewed: Rc<[bool]>,
    cx: &mut Context<DiffView>,
) -> Option<impl IntoElement + use<>> {
    let content = view.content()?;
    let (pane, rows) = (content.pane(side), content.flow.rows(side));
    let list = uniform_list(
        side.name(),
        rows.len(),
        cx.processor(move |view, range: Range<usize>, _, cx| {
            range
                .filter_map(|row| view.render_row(side, row, &reviewed, cx))
                .collect()
        }),
    );
    let list = if settings::get(cx).wraps_lines {
        list
    } else {
        list.with_width_from_item(rows.longest())
            .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained)
    };
    let list = list.track_scroll(&pane.scroll).size_full();
    Some(
        div()
            .flex_1()
            .min_w_0()
            .h_full()
            .cursor_text()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |view, event, window, cx| {
                    view.start_selection(side, event, window, cx);
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |view, event, window, cx| {
                    view.open_menu(side, event, window, cx);
                }),
            )
            .child(list),
    )
}

impl DiffView {
    fn render_row(
        &self,
        side: Side,
        row: usize,
        reviewed: &[bool],
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let content = self.content()?;
        let height = Metrics::read(cx).line_height;
        Some(match content.flow.rows(side).get(row)? {
            Row::Line { line, piece } => {
                let pane = content.pane(side);
                let is_reviewed = pane.is_reviewed(*line, reviewed);
                let backgrounds = self.backgrounds(pane, *line, is_reviewed);
                let indent = Metrics::read(cx).advance(cx) * piece.indent as f32;
                render_piece(pane, *line, piece, backgrounds)
                    .h(height)
                    .pl(TEXT_LEFT + indent)
                    .when(is_reviewed, |line| line.opacity(REVIEWED_OPACITY))
                    .into_any_element()
            }
            Row::Filler => div().h(height).into_any_element(),
            Row::Fold(index) => self
                .render_fold(side, *index, cx)?
                .h(height)
                .into_any_element(),
        })
    }

    fn backgrounds(&self, pane: &Pane, line: usize, is_reviewed: bool) -> Vec<Background> {
        let color = theme::change(ChangeKind::Modified, is_reviewed);
        let words = pane.changes.get(&line).into_iter();
        let words = words.flat_map(|change| change.words.iter().map(|word| (word.clone(), color)));
        let found = code::cover(words.collect(), self.search.backgrounds(pane.side, line));
        let text = &pane.lines[line];
        let selected = self.selection.as_ref();
        let selected = selected.and_then(|it| it.range_in(pane.side, line, text.len()));
        let selected = selected.map(|range| (range, theme::selection()));
        code::cover(found, selected.into_iter().collect())
    }

    fn render_fold(
        &self,
        side: Side,
        index: usize,
        cx: &mut Context<Self>,
    ) -> Option<impl Styled + IntoElement + use<>> {
        let content = self.content()?;
        let fold = content.flow.folds.get(index)?;
        let key = fold.key;
        let label = match side {
            Side::Old => format!("{} unchanged lines", fold.old.len()),
            Side::New => enclosing(&content.new.lines, fold.new.end)
                .unwrap_or_default()
                .to_owned(),
        };
        Some(
            div()
                .id(("fold", index))
                .debug_selector(|| format!("{}-fold-{index}", side.name()))
                .w_full()
                .pl(TEXT_LEFT)
                .truncate()
                .cursor_pointer()
                .text_color(theme::line_number_on_change())
                .hover(|style| style.text_color(theme::text()))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |view, event: &ClickEvent, _, cx| {
                    view.reveal(key, event.modifiers().alt, cx);
                }))
                .child(label),
        )
    }
}

fn render_piece(pane: &Pane, line: usize, piece: &Piece, backgrounds: Vec<Background>) -> Div {
    let side = pane.side.name();
    let start = piece.range.start;
    let spans = pane.highlights.get(line).map_or(&[][..], Vec::as_slice);
    let spans = code::clip(spans, &piece.range);
    let backgrounds = code::clip(&backgrounds, &piece.range);
    let text = &pane.lines[line][piece.range.clone()];
    let code = if pane.changes.contains_key(&line) || !backgrounds.is_empty() {
        code::render_change(text, &spans, &backgrounds)
    } else {
        code::render(text, &spans)
    };
    div()
        .debug_selector(|| match start {
            0 => format!("{side}-line-{line}"),
            _ => format!("{side}-line-{line}-from-{start}"),
        })
        .flex()
        .pr(TEXT_RIGHT)
        .whitespace_nowrap()
        .child(div().flex_none().child(code))
}
