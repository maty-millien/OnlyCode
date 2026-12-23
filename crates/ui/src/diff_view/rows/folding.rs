use std::{collections::HashMap, ops::Range};

use crate::diff_view::side::Side;

const CONTEXT: usize = 4;
const STEP: usize = 20;
const MIN_HIDDEN: usize = 2;

pub type Key = (Option<u64>, Option<u64>);

#[derive(Clone, Debug, PartialEq)]
pub struct Fold {
    pub key: Key,
    pub old: Range<usize>,
    pub new: Range<usize>,
}

impl Fold {
    pub fn lines(&self, side: Side) -> &Range<usize> {
        match side {
            Side::Old => &self.old,
            Side::New => &self.new,
        }
    }
}

#[derive(Clone, Default)]
pub struct Folding {
    revealed: HashMap<Key, usize>,
    pub revision: usize,
}

impl Folding {
    pub fn reveal_more(&mut self, key: Key) {
        *self.revealed.entry(key).or_default() += STEP;
        self.revision += 1;
    }

    pub fn reveal_all(&mut self, key: Key) {
        self.revealed.insert(key, usize::MAX / 2);
        self.revision += 1;
    }

    pub fn hidden(&self, key: Key, count: usize) -> Option<Range<usize>> {
        let revealed = self.revealed.get(&key).copied().unwrap_or(0);
        let (before, after) = match key {
            (Some(_), Some(_)) => (CONTEXT + revealed / 2, CONTEXT + revealed / 2),
            (Some(_), None) => (CONTEXT + revealed, 0),
            (None, _) => (0, CONTEXT + revealed),
        };
        let hidden = before..count.saturating_sub(after);
        (hidden.end >= hidden.start + MIN_HIDDEN).then_some(hidden)
    }
}

pub fn enclosing(lines: &[String], shown: usize) -> Option<&str> {
    let indent = |line: &str| line.len() - line.trim_start().len();
    let first = lines[shown..].iter().find(|line| !line.trim().is_empty())?;
    let mut above = lines[..shown].iter().rev();
    let parent =
        above.find(|line| indent(line) < indent(first) && line.contains(char::is_alphanumeric));
    parent.map(|line| line.trim())
}

#[cfg(test)]
mod tests;
