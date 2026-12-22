use std::time::{Duration, Instant};

use gpui::ease_out_quint;

const OPEN_DURATION: Duration = Duration::from_millis(200);
const CLOSE_DURATION: Duration = Duration::from_millis(150);

pub struct Reveal {
    pub folder: usize,
    children: usize,
    limit: f32,
    from: f32,
    is_closing: bool,
    start: Instant,
}

impl Reveal {
    pub fn open(folder: usize, children: usize, rows_below: f32, now: Instant) -> Self {
        Self {
            folder,
            children,
            limit: rows_below.clamp(1., children.max(1) as f32),
            from: 0.,
            is_closing: false,
            start: now,
        }
    }

    pub fn close(folder: usize, children: usize, rows_below: f32, now: Instant) -> Self {
        let reveal = Self::open(folder, children, rows_below, now);
        Self {
            from: reveal.limit,
            is_closing: true,
            ..reveal
        }
    }

    pub fn reverse(&mut self, now: Instant) {
        self.from = self.visible(now);
        self.is_closing = !self.is_closing;
        self.start = now;
    }

    pub fn is_closing(&self) -> bool {
        self.is_closing
    }

    pub fn is_finished(&self, now: Instant) -> bool {
        self.progress(now) >= 1.
    }

    pub fn index_once_finished(&self, index: usize) -> Option<usize> {
        if !self.is_closing || index <= self.folder {
            Some(index)
        } else {
            let after = index.checked_sub(self.children)?;
            (after > self.folder).then_some(after)
        }
    }

    pub fn frame(&self, now: Instant) -> Frame {
        let visible = self.visible(now);
        Frame {
            folder: self.folder,
            children: self.children,
            visible,
            progress: visible / self.limit,
            is_closing: self.is_closing,
        }
    }

    fn visible(&self, now: Instant) -> f32 {
        let target = if self.is_closing { 0. } else { self.limit };
        self.from + (target - self.from) * ease_out_quint()(self.progress(now))
    }

    fn progress(&self, now: Instant) -> f32 {
        let duration = if self.is_closing {
            CLOSE_DURATION
        } else {
            OPEN_DURATION
        };
        let elapsed = now.saturating_duration_since(self.start);
        (elapsed.as_secs_f32() / duration.as_secs_f32()).min(1.)
    }
}

#[derive(Clone, Copy, Default)]
pub struct Frame {
    folder: usize,
    children: usize,
    visible: f32,
    progress: f32,
    is_closing: bool,
}

impl Frame {
    pub fn hidden_rows(&self) -> f32 {
        self.children as f32 - self.visible
    }

    pub fn row(&self, slot: usize) -> (usize, f32) {
        if slot <= self.last_full_row() {
            (slot, 0.)
        } else {
            let hidden = self.children - self.visible as usize;
            (slot + hidden, self.visible.fract())
        }
    }

    pub fn partial_row(&self, slot: usize) -> Option<(usize, f32)> {
        let height = self.visible.fract();
        (slot == self.last_full_row() && height > 0.).then_some((slot + 1, height))
    }

    pub fn opacity(&self, index: usize) -> f32 {
        let is_child = index > self.folder && index <= self.folder + self.children;
        if is_child { self.progress } else { 1. }
    }

    pub fn is_expanded(&self, index: usize, is_expanded: bool) -> bool {
        is_expanded && !(self.is_moving(index) && self.is_closing)
    }

    pub fn turn(&self, index: usize, is_expanded: bool) -> f32 {
        if self.is_moving(index) {
            self.progress
        } else {
            f32::from(is_expanded)
        }
    }

    fn is_moving(&self, index: usize) -> bool {
        self.children > 0 && index == self.folder
    }

    fn last_full_row(&self) -> usize {
        self.folder + self.visible as usize
    }
}

#[cfg(test)]
mod tests;
