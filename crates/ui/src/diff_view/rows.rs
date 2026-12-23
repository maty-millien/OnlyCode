pub mod alignment;
pub mod flow;
pub mod folding;
pub mod wrapping;

use std::ops::Range;

use project::ChangeKind;

use super::rows::wrapping::Piece;

#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    Line { line: usize, piece: Piece },
    Filler,
    Fold(usize),
}

pub struct RowHunk {
    pub kind: ChangeKind,
    pub old: Range<usize>,
    pub new: Range<usize>,
}

#[derive(Default)]
pub struct Rows {
    rows: Vec<Row>,
    starts: Vec<f32>,
    line_count: usize,
}

impl Rows {
    pub fn push_line(&mut self, line: usize, pieces: Vec<Piece>, count: usize) {
        let pieces = pieces.into_iter().map(|piece| Row::Line { line, piece });
        let rows = pieces.chain(std::iter::repeat(Row::Filler)).take(count);
        for (index, row) in rows.enumerate() {
            self.starts.push(line as f32 + index as f32 / count as f32);
            self.rows.push(row);
        }
        self.line_count = line + 1;
    }

    pub fn push_fold(&mut self, index: usize, lines: &Range<usize>) {
        self.starts.push(lines.start as f32);
        self.rows.push(Row::Fold(index));
        self.line_count = lines.end;
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn get(&self, row: usize) -> Option<&Row> {
        self.rows.get(row)
    }

    pub fn line_at(&self, row: f32) -> f32 {
        let index = (row.max(0.) as usize).min(self.len());
        let (start, end) = (self.start(index), self.start(index + 1));
        start + (end - start) * (row - index as f32).clamp(0., 1.)
    }

    pub fn row_of(&self, line: f32) -> f32 {
        let after = self.starts.partition_point(|start| *start <= line);
        let index = after.saturating_sub(1);
        if line >= self.line_count as f32 || self.rows.is_empty() {
            return self.len() as f32;
        }
        let (start, end) = (self.start(index), self.start(index + 1));
        index as f32 + (line - start) / (end - start)
    }

    pub fn rows_of(&self, lines: &Range<usize>) -> Range<usize> {
        self.row_of(lines.start as f32) as usize..self.row_of(lines.end as f32) as usize
    }

    pub fn longest(&self) -> Option<usize> {
        let lengths = self.rows.iter().map(|row| match row {
            Row::Line { piece, .. } => piece.range.len(),
            Row::Filler | Row::Fold(_) => 0,
        });
        let longest = lengths.enumerate().max_by_key(|(_, length)| *length);
        longest.map(|(index, _)| index)
    }

    fn start(&self, row: usize) -> f32 {
        let start = self.starts.get(row).copied();
        start.unwrap_or(self.line_count as f32)
    }
}
