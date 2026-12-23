use gpui::{App, Global};
use project::Whitespace;

const FONT_SIZE: f32 = 13.;
const FONT_SIZES: std::ops::RangeInclusive<f32> = 10.0..=24.0;

#[derive(Clone, Copy, PartialEq)]
pub struct Settings {
    pub font_size: f32,
    pub wraps_lines: bool,
    pub folds_lines: bool,
    pub whitespace: Whitespace,
}

impl Global for Settings {}

impl Default for Settings {
    fn default() -> Self {
        Self {
            font_size: FONT_SIZE,
            wraps_lines: true,
            folds_lines: true,
            whitespace: Whitespace::Compared,
        }
    }
}

impl Settings {
    pub fn zoom(&mut self, step: f32) {
        self.font_size = (self.font_size + step).clamp(*FONT_SIZES.start(), *FONT_SIZES.end());
    }

    pub fn reset_zoom(&mut self) {
        self.font_size = FONT_SIZE;
    }

    pub fn toggle_folds(&mut self) {
        self.folds_lines = !self.folds_lines;
    }

    pub fn toggle_whitespace(&mut self) {
        self.whitespace = match self.whitespace {
            Whitespace::Compared => Whitespace::Ignored,
            Whitespace::Ignored => Whitespace::Compared,
        };
    }
}

pub fn get(cx: &App) -> Settings {
    cx.try_global().copied().unwrap_or_default()
}

pub fn change(cx: &mut App, update: impl FnOnce(&mut Settings)) {
    let mut settings = get(cx);
    update(&mut settings);
    cx.set_global(settings);
    cx.refresh_windows();
}
