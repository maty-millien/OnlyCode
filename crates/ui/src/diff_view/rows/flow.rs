use std::{ops::Range, rc::Rc};

use project::Hunk;

use super::{
    RowHunk, Rows,
    alignment::Alignment,
    folding::{Fold, Folding},
    wrapping::Wrapper,
};
use crate::diff_view::side::Side;

#[derive(Default)]
pub struct Flow {
    pub old: Rc<Rows>,
    pub new: Rc<Rows>,
    pub hunks: Rc<[RowHunk]>,
    pub folds: Vec<Fold>,
    pub alignment: Alignment,
}

pub struct Source<'a> {
    pub old: &'a [String],
    pub new: &'a [String],
    pub hunks: &'a [Hunk],
    pub changes: &'a [u64],
}

struct Builder<'a> {
    source: Source<'a>,
    folding: Option<&'a Folding>,
    wrapper: Wrapper,
    old: Rows,
    new: Rows,
    folds: Vec<Fold>,
}

impl Flow {
    pub fn new(source: Source, folding: Option<&Folding>, wrapper: Wrapper) -> Self {
        let builder = Builder {
            source,
            folding,
            wrapper,
            old: Rows::default(),
            new: Rows::default(),
            folds: Vec::new(),
        };
        builder.build()
    }

    pub fn rows(&self, side: Side) -> &Rc<Rows> {
        match side {
            Side::Old => &self.old,
            Side::New => &self.new,
        }
    }

    pub fn main_side(&self) -> Side {
        if self.new.len() == 0 {
            Side::Old
        } else {
            Side::New
        }
    }

    pub fn line_at(&self, position: f32) -> f32 {
        let side = self.main_side();
        self.rows(side)
            .line_at(self.alignment.row_at(side, position))
    }

    pub fn position_of(&self, side: Side, line: f32) -> f32 {
        let row = self.rows(side).row_of(line);
        self.alignment.position_of_row(side, row)
    }
}

impl Builder<'_> {
    fn build(mut self) -> Flow {
        let (mut old, mut new) = (0, 0);
        for index in 0..=self.source.hunks.len() {
            let hunk = self.source.hunks.get(index);
            let ends = hunk.map_or((self.source.old.len(), self.source.new.len()), |hunk| {
                (hunk.old.lines.start, hunk.new.lines.start)
            });
            self.push_unchanged(index, old..ends.0, new..ends.1);
            if let Some(hunk) = hunk {
                self.push_change(hunk);
                (old, new) = (hunk.old.lines.end, hunk.new.lines.end);
            }
        }
        let hunks: Rc<[RowHunk]> = self.source.hunks.iter().map(|it| self.locate(it)).collect();
        Flow {
            alignment: Alignment::new(&hunks, self.old.len(), self.new.len()),
            hunks,
            old: self.old.into(),
            new: self.new.into(),
            folds: self.folds,
        }
    }

    fn push_unchanged(&mut self, index: usize, old: Range<usize>, new: Range<usize>) {
        let changes = self.source.changes;
        let before = index.checked_sub(1).map(|before| changes[before]);
        let key = (before, changes.get(index).copied());
        let folding = self.folding;
        let hidden = folding.and_then(|folding| folding.hidden(key, old.len()));
        let hidden = hidden.unwrap_or(old.len()..old.len());
        self.push_pairs(&old, &new, 0..hidden.start);
        if !hidden.is_empty() {
            let shift = |lines: &Range<usize>| lines.start + hidden.start..lines.start + hidden.end;
            let (old, new) = (shift(&old), shift(&new));
            self.old.push_fold(self.folds.len(), &old);
            self.new.push_fold(self.folds.len(), &new);
            self.folds.push(Fold { key, old, new });
        }
        self.push_pairs(&old, &new, hidden.end..old.len());
    }

    fn push_pairs(&mut self, old: &Range<usize>, new: &Range<usize>, pairs: Range<usize>) {
        for pair in pairs {
            let (old, new) = (old.start + pair, new.start + pair);
            let old_pieces = self.wrapper.wrap(&self.source.old[old]);
            let new_pieces = self.wrapper.wrap(&self.source.new[new]);
            let count = old_pieces.len().max(new_pieces.len());
            self.old.push_line(old, old_pieces, count);
            self.new.push_line(new, new_pieces, count);
        }
    }

    fn push_change(&mut self, hunk: &Hunk) {
        for line in hunk.old.lines.clone() {
            let pieces = self.wrapper.wrap(&self.source.old[line]);
            let count = pieces.len();
            self.old.push_line(line, pieces, count);
        }
        for line in hunk.new.lines.clone() {
            let pieces = self.wrapper.wrap(&self.source.new[line]);
            let count = pieces.len();
            self.new.push_line(line, pieces, count);
        }
    }

    fn locate(&self, hunk: &Hunk) -> RowHunk {
        RowHunk {
            kind: hunk.kind(),
            old: self.old.rows_of(&hunk.old.lines),
            new: self.new.rows_of(&hunk.new.lines),
        }
    }
}
