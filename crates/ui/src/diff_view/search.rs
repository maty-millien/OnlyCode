pub mod bar;

use std::ops::Range;

use gpui::Context;

use super::{DiffView, content::Content, scrolling::Target, side::Side};
use crate::{code::Background, theme};

#[derive(Clone, Debug, PartialEq)]
pub struct Match {
    pub side: Side,
    pub line: usize,
    pub range: Range<usize>,
}

#[derive(Default)]
pub struct Search {
    pub query: Option<String>,
    pub matches: Vec<Match>,
    pub current: usize,
}

impl Search {
    pub fn backgrounds(&self, side: Side, line: usize) -> Vec<Background> {
        let start = self
            .matches
            .partition_point(|it| (it.side, it.line) < (side, line));
        let found = self.matches[start..].iter().enumerate();
        found
            .take_while(|(_, it)| it.side == side && it.line == line)
            .map(|(index, it)| {
                let color = theme::found(start + index == self.current);
                (it.range.clone(), color)
            })
            .collect()
    }
}

impl DiffView {
    pub fn is_searching(&self) -> bool {
        self.search.query.is_some()
    }

    pub fn open_search(&mut self, cx: &mut Context<Self>) {
        self.search.query.get_or_insert_default();
        cx.notify();
    }

    pub fn close_search(&mut self, cx: &mut Context<Self>) {
        self.search = Search::default();
        cx.notify();
    }

    pub fn type_text(&mut self, text: &str, cx: &mut Context<Self>) {
        if let Some(query) = &mut self.search.query {
            query.extend(text.chars().filter(|character| !character.is_control()));
            self.search_again(cx);
        }
    }

    pub fn delete_character(&mut self, cx: &mut Context<Self>) {
        if let Some(query) = &mut self.search.query {
            query.pop();
            self.search_again(cx);
        }
    }

    pub fn go_to_match(&mut self, step: isize, cx: &mut Context<Self>) {
        let count = self.search.matches.len();
        if count > 0 {
            let next = (self.search.current + count).saturating_add_signed(step);
            self.search.current = next % count;
            self.show_match(cx);
        }
    }

    pub(super) fn find_matches(&mut self) {
        let query = self.search.query.as_deref().unwrap_or_default();
        let content = self
            .content
            .as_ref()
            .and_then(|content| content.as_ref().ok());
        self.search.matches = content.map_or_else(Vec::new, |content| find(content, query));
        let last = self.search.matches.len().saturating_sub(1);
        self.search.current = self.search.current.min(last);
    }

    fn search_again(&mut self, cx: &mut Context<Self>) {
        self.search.current = 0;
        self.find_matches();
        self.show_match(cx);
    }

    fn show_match(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        let Some(found) = self.search.matches.get(self.search.current).cloned() else {
            return;
        };
        let folds = self
            .content()
            .map_or(&[][..], |content| &content.flow.folds);
        let fold = folds
            .iter()
            .find(|fold| fold.lines(found.side).contains(&found.line));
        if let Some(key) = fold.map(|fold| fold.key) {
            self.folding.reveal_all(key);
        }
        self.scrolling.scroll_to(self.scrolling.position);
        self.scrolling
            .go_to(Target::Line(found.side, found.line as f32));
    }
}

fn find(content: &Content, query: &str) -> Vec<Match> {
    let query: Vec<char> = query.chars().flat_map(char::to_lowercase).collect();
    if query.is_empty() {
        return Vec::new();
    }
    let sides = [Side::Old, Side::New].into_iter();
    let lines = sides.flat_map(|side| {
        let pane = content.pane(side);
        let lines = pane.lines.iter().enumerate();
        lines
            .filter(move |(line, _)| side == Side::New || pane.changes.contains_key(line))
            .map(move |(line, text)| (side, line, text))
    });
    lines
        .flat_map(|(side, line, text)| {
            let ranges = find_in_line(text, &query).into_iter();
            ranges.map(move |range| Match { side, line, range })
        })
        .collect()
}

fn find_in_line(line: &str, query: &[char]) -> Vec<Range<usize>> {
    let mut ranges: Vec<Range<usize>> = Vec::new();
    for (start, _) in line.char_indices() {
        if ranges.last().is_some_and(|last| start < last.end) {
            continue;
        }
        let mut expected = query.iter();
        for (offset, character) in line[start..].char_indices() {
            if !character
                .to_lowercase()
                .all(|it| expected.next() == Some(&it))
            {
                break;
            }
            if expected.as_slice().is_empty() {
                ranges.push(start..start + offset + character.len_utf8());
                break;
            }
        }
    }
    ranges
}
