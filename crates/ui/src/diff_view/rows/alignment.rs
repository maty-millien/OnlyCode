use std::ops::Range;

use super::RowHunk;
use crate::diff_view::side::Side;

struct Segment {
    start: f32,
    old: Range<f32>,
    new: Range<f32>,
}

#[derive(Default)]
pub struct Alignment {
    segments: Vec<Segment>,
    pub total: f32,
    old_count: f32,
    new_count: f32,
}

impl Segment {
    fn length(&self) -> f32 {
        (self.old.end - self.old.start).max(self.new.end - self.new.start)
    }

    fn progress(&self, position: f32) -> f32 {
        ((position - self.start) / self.length().max(1.)).clamp(0., 1.)
    }
}

impl Alignment {
    pub fn new(hunks: &[RowHunk], old_count: usize, new_count: usize) -> Self {
        let mut alignment = Self {
            segments: Vec::new(),
            total: 0.,
            old_count: old_count as f32,
            new_count: new_count as f32,
        };
        let (mut old, mut new) = (0, 0);
        for hunk in hunks {
            alignment.push(old..hunk.old.start, new..hunk.new.start);
            alignment.push(hunk.old.clone(), hunk.new.clone());
            (old, new) = (hunk.old.end, hunk.new.end);
        }
        alignment.push(old..old_count, new..new_count);
        alignment
    }

    pub fn tops(&self, position: f32, height: f32) -> (f32, f32) {
        let anchor = height / 3.;
        let (old, new) = self.lines_at(position + anchor);
        let clamp = |line: f32, count: f32| (line - anchor).clamp(0., (count - height).max(0.));
        (clamp(old, self.old_count), clamp(new, self.new_count))
    }

    pub fn change(&self, index: usize) -> Range<f32> {
        let segment = self.segments.get(index * 2 + 1);
        segment.map_or(0.0..0., |it| it.start..it.start + it.length())
    }

    pub fn change_at(&self, position: f32) -> Option<usize> {
        (self.segment_at(position) + 1)
            .checked_sub(2)
            .map(|index| index / 2)
    }

    pub fn row_at(&self, side: Side, position: f32) -> f32 {
        let (old, new) = self.lines_at(position);
        match side {
            Side::Old => old,
            Side::New => new,
        }
    }

    pub fn position_of_row(&self, side: Side, row: f32) -> f32 {
        let rows = |segment: &Segment| match side {
            Side::Old => segment.old.clone(),
            Side::New => segment.new.clone(),
        };
        let after = self.segments.partition_point(|it| rows(it).start <= row);
        let Some(segment) = self.segments.get(after.saturating_sub(1)) else {
            return 0.;
        };
        let rows = rows(segment);
        let progress = ((row - rows.start) / (rows.end - rows.start).max(1.)).clamp(0., 1.);
        segment.start + segment.length() * progress
    }

    fn push(&mut self, old: Range<usize>, new: Range<usize>) {
        let segment = Segment {
            start: self.total,
            old: old.start as f32..old.end as f32,
            new: new.start as f32..new.end as f32,
        };
        self.total += segment.length();
        self.segments.push(segment);
    }

    fn segment_at(&self, position: f32) -> usize {
        let after = self.segments.partition_point(|it| it.start <= position);
        after.saturating_sub(1)
    }

    fn lines_at(&self, position: f32) -> (f32, f32) {
        let Some(segment) = self.segments.get(self.segment_at(position)) else {
            return (0., 0.);
        };
        let progress = segment.progress(position);
        let advance = |lines: &Range<f32>| lines.start + (lines.end - lines.start) * progress;
        (advance(&segment.old), advance(&segment.new))
    }
}

#[cfg(test)]
mod tests;
