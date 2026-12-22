use std::ops::Range;

use project::FileDiff;

struct Segment {
    start: f32,
    old: Range<f32>,
    new: Range<f32>,
}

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
    pub fn new(diff: &FileDiff) -> Self {
        let mut alignment = Self {
            segments: Vec::new(),
            total: 0.,
            old_count: diff.old.len() as f32,
            new_count: diff.new.len() as f32,
        };
        let (mut old, mut new) = (0, 0);
        for hunk in &diff.hunks {
            alignment.push(old..hunk.old.lines.start, new..hunk.new.lines.start);
            alignment.push(hunk.old.lines.clone(), hunk.new.lines.clone());
            (old, new) = (hunk.old.lines.end, hunk.new.lines.end);
        }
        alignment.push(old..diff.old.len(), new..diff.new.len());
        alignment
    }

    pub fn tops(&self, position: f32, height: f32) -> (f32, f32) {
        let anchor = height / 3.;
        let (old, new) = self.lines_at(position + anchor);
        let clamp = |line: f32, count: f32| (line - anchor).clamp(0., (count - height).max(0.));
        (clamp(old, self.old_count), clamp(new, self.new_count))
    }

    pub fn start_of_change(&self, index: usize) -> f32 {
        let segment = self.segments.get(index * 2 + 1);
        segment.map_or(0., |segment| segment.start)
    }

    pub fn change_at(&self, position: f32) -> Option<usize> {
        (self.segment_at(position) + 1)
            .checked_sub(2)
            .map(|index| index / 2)
    }

    pub fn new_line_at(&self, position: f32) -> f32 {
        self.lines_at(position).1
    }

    pub fn position_of_new_line(&self, line: f32) -> f32 {
        let after = self.segments.partition_point(|it| it.new.start <= line);
        let Some(segment) = self.segments.get(after.saturating_sub(1)) else {
            return 0.;
        };
        let lines = (segment.new.end - segment.new.start).max(1.);
        let progress = ((line - segment.new.start) / lines).clamp(0., 1.);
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
        let segment = &self.segments[self.segment_at(position)];
        let progress = segment.progress(position);
        let advance = |lines: &Range<f32>| lines.start + (lines.end - lines.start) * progress;
        (advance(&segment.old), advance(&segment.new))
    }
}

#[cfg(test)]
mod tests;
