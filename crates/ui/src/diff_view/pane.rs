use std::{collections::HashMap, ops::Range};

use gpui::{Context, ScrollHandle, Task, UniformListScrollHandle};
use highlight::Span;
use project::{File, FileDiff};

use super::{DiffView, side::Side};
use crate::{
    highlighting::{self, Batch},
    tab_characters,
};

pub struct Change {
    pub index: usize,
    pub words: Vec<Range<usize>>,
}

pub struct Pane {
    pub side: Side,
    pub lines: Vec<String>,
    pub changes: HashMap<usize, Change>,
    pub highlights: Vec<Vec<Span>>,
    highlighted: usize,
    pub scroll: UniformListScrollHandle,
    _highlighting: Task<()>,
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
            lines: side.source(diff).to_vec(),
        };
        let changes = find_changes(side, diff, &file.lines);
        let lines: Vec<String> = file
            .lines
            .iter()
            .map(|line| tab_characters::expand(line))
            .collect();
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
            scroll: last.map_or_else(UniformListScrollHandle::new, |last| last.scroll),
            lines,
            _highlighting: highlighting,
        }
    }

    pub fn scroll(&self) -> ScrollHandle {
        self.scroll.0.borrow().base_handle.clone()
    }

    pub fn is_reviewed(&self, line: usize, reviewed: &[bool]) -> bool {
        let change = self.changes.get(&line);
        change.is_some_and(|change| reviewed.get(change.index) == Some(&true))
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

fn find_changes(side: Side, diff: &FileDiff, lines: &[String]) -> HashMap<usize, Change> {
    let mut changes = HashMap::new();
    for (index, hunk) in diff.hunks.iter().enumerate() {
        let part = match side {
            Side::Old => &hunk.old,
            Side::New => &hunk.new,
        };
        for line in part.lines.clone() {
            let words = part
                .words
                .iter()
                .filter(|(word_line, _)| *word_line == line);
            let words = words.map(|(_, range)| (range.clone(), ())).collect();
            let words = tab_characters::shift(&lines[line], words).into_iter();
            let words = words.map(|(range, ())| range).collect();
            changes.insert(line, Change { index, words });
        }
    }
    changes
}
