use std::{collections::HashMap, ops::Range};

use gpui::{
    Context, Div, ListHorizontalSizingBehavior, ScrollHandle, Task, UniformListScrollHandle, div,
    prelude::*, uniform_list,
};
use highlight::Span;
use project::{ChangeKind, File, FileDiff};

use super::DiffView;
use crate::{
    code::{self, LINE_HEIGHT},
    highlighting::{self, Batch},
    tabs, theme,
};

#[derive(Clone, Copy)]
pub enum Side {
    Old,
    New,
}

pub struct Pane {
    side: Side,
    pub lines: Vec<String>,
    changes: HashMap<usize, Vec<Range<usize>>>,
    highlights: Vec<Vec<Span>>,
    highlighted: usize,
    longest_line: Option<usize>,
    scroll: UniformListScrollHandle,
    _highlighting: Task<()>,
}

impl Side {
    fn name(self) -> &'static str {
        match self {
            Self::Old => "old",
            Self::New => "new",
        }
    }
}

impl Pane {
    pub fn new(
        side: Side,
        diff: &FileDiff,
        last: Option<Self>,
        cx: &mut Context<DiffView>,
    ) -> Self {
        let file = File {
            path: diff.path.clone(),
            lines: match side {
                Side::Old => diff.old.clone(),
                Side::New => diff.new.clone(),
            },
        };
        let changes = find_changes(side, diff, &file.lines);
        let lines: Vec<String> = file.lines.iter().map(|line| tabs::expand(line)).collect();
        let highlighting = highlighting::start(file, cx, move |view: &mut DiffView, batch| {
            if let Some(pane) = view.pane_mut(side) {
                pane.add_highlights(batch);
            }
        });
        Self {
            side,
            changes,
            highlights: last
                .as_ref()
                .map_or_else(Vec::new, |last| last.reuse(&lines)),
            highlighted: 0,
            longest_line: code::longest_line(&lines),
            scroll: last.map_or_else(UniformListScrollHandle::new, |last| last.scroll),
            lines,
            _highlighting: highlighting,
        }
    }

    pub fn scroll(&self) -> ScrollHandle {
        self.scroll.0.borrow().base_handle.clone()
    }

    pub fn render(&self, cx: &mut Context<DiffView>) -> impl IntoElement + use<> {
        let side = self.side;
        uniform_list(
            side.name(),
            self.lines.len(),
            cx.processor(move |view, range: Range<usize>, _, _| {
                let pane = view.pane(side);
                pane.map_or_else(Vec::new, |pane| {
                    range.map(|index| pane.render_line(index)).collect()
                })
            }),
        )
        .with_width_from_item(self.longest_line)
        .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained)
        .track_scroll(&self.scroll)
        .flex_1()
        .min_w_0()
        .h_full()
    }

    fn render_line(&self, index: usize) -> Div {
        let (line, side) = (&self.lines[index], self.side.name());
        let spans = self.highlights.get(index).map_or(&[][..], Vec::as_slice);
        let code = match self.changes.get(&index) {
            Some(words) => {
                code::render_change(line, spans, words, theme::change(ChangeKind::Modified))
            }
            None => code::render(line, spans),
        };
        div()
            .debug_selector(|| format!("{side}-line-{index}"))
            .h(LINE_HEIGHT)
            .flex()
            .pl_5()
            .pr_4()
            .whitespace_nowrap()
            .child(div().flex_none().child(code))
    }

    #[cfg(test)]
    pub fn colored_lines(&self) -> Vec<bool> {
        let highlights = self.highlights.iter();
        highlights.map(|spans| !spans.is_empty()).collect()
    }

    fn add_highlights(&mut self, batch: Batch) {
        for spans in batch {
            match self.highlights.get_mut(self.highlighted) {
                Some(last) => *last = spans,
                None => self.highlights.push(spans),
            }
            self.highlighted += 1;
        }
    }

    fn reuse(&self, lines: &[String]) -> Vec<Vec<Span>> {
        let last = self.lines.iter().zip(&self.highlights);
        let pairs = lines.iter().zip(last);
        pairs
            .map(|(line, (last_line, spans))| {
                if line == last_line {
                    spans.clone()
                } else {
                    Vec::new()
                }
            })
            .collect()
    }
}

fn find_changes(
    side: Side,
    diff: &FileDiff,
    lines: &[String],
) -> HashMap<usize, Vec<Range<usize>>> {
    let mut changes: HashMap<usize, Vec<_>> = HashMap::new();
    for hunk in &diff.hunks {
        let part = match side {
            Side::Old => &hunk.old,
            Side::New => &hunk.new,
        };
        changes.extend(part.lines.clone().map(|line| (line, Vec::new())));
        for (line, range) in &part.words {
            changes.entry(*line).or_default().push((range.clone(), ()));
        }
    }
    let shifted = changes.into_iter().map(|(line, words)| {
        let words = tabs::shift(&lines[line], words);
        (line, words.into_iter().map(|(range, ())| range).collect())
    });
    shifted.collect()
}
