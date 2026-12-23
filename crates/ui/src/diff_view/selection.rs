pub mod selecting;

use std::ops::Range;

use super::side::Side;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct TextPoint {
    pub line: usize,
    pub offset: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Selection {
    pub side: Side,
    anchor: Range<TextPoint>,
    head: TextPoint,
}

impl Selection {
    pub fn new(side: Side, anchor: Range<TextPoint>) -> Self {
        Self {
            side,
            head: anchor.end,
            anchor,
        }
    }

    pub fn extend(&mut self, head: TextPoint) {
        self.head = head;
    }

    pub fn is_empty(&self) -> bool {
        self.ends().is_empty()
    }

    pub fn ends(&self) -> Range<TextPoint> {
        self.anchor.start.min(self.head)..self.anchor.end.max(self.head)
    }

    pub fn range_in(&self, side: Side, line: usize, length: usize) -> Option<Range<usize>> {
        let Range { start, end } = self.ends();
        if side != self.side || line < start.line || line > end.line {
            return None;
        }
        let from = if line == start.line { start.offset } else { 0 };
        let to = if line == end.line { end.offset } else { length };
        (from < to).then_some(from..to)
    }
}

pub fn word_at(line: &str, offset: usize) -> Range<usize> {
    let is_word = |character: char| character.is_alphanumeric() || character == '_';
    let before = line[..offset].trim_end_matches(is_word).len();
    let after = line.len() - line[offset..].trim_start_matches(is_word).len();
    if before < after {
        return before..after;
    }
    let next = line[offset..].chars().next().map_or(0, char::len_utf8);
    offset..offset + next
}

#[cfg(test)]
mod tests;
