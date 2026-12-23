use std::ops::Range;

use gpui::{App, HighlightStyle, Pixels, Rgba, StyledText, combine_highlights, font, px};
use highlight::{Span, Token};

use crate::{settings, theme};

const LINE_HEIGHT: f32 = 1.54;
const DIGIT_WIDTH: f32 = 0.615;

pub type Background = (Range<usize>, Rgba);

#[derive(Clone, Copy, PartialEq)]
pub struct Metrics {
    pub font_size: Pixels,
    pub line_height: Pixels,
}

impl Metrics {
    pub fn read(cx: &App) -> Self {
        let font_size = settings::get(cx).font_size;
        Self {
            font_size: px(font_size),
            line_height: px((font_size * LINE_HEIGHT).round()),
        }
    }

    pub fn number_width(self, line_count: usize) -> Pixels {
        let digits = line_count.to_string().len() as f32;
        (self.font_size * DIGIT_WIDTH).ceil() * digits
    }

    pub fn advance(self, cx: &App) -> Pixels {
        let system = cx.text_system();
        let font = system.resolve_font(&font(theme::CODE_FONT));
        let advance = system.advance(font, self.font_size, '0');
        advance.map_or(self.font_size * DIGIT_WIDTH, |size| size.width)
    }
}

pub fn render(line: &str, spans: &[Span]) -> StyledText {
    StyledText::new(line.to_owned()).with_highlights(color(spans, theme::token))
}

pub fn render_change(line: &str, spans: &[Span], backgrounds: &[Background]) -> StyledText {
    let backgrounds = backgrounds.iter().map(|(range, color)| {
        let background_color = Some((*color).into());
        let style = HighlightStyle {
            background_color,
            ..Default::default()
        };
        (range.clone(), style)
    });
    let highlights = combine_highlights(color(spans, theme::token_on_change), backgrounds);
    StyledText::new(line.to_owned()).with_highlights(highlights)
}

pub fn clip<T: Clone>(parts: &[(Range<usize>, T)], range: &Range<usize>) -> Vec<(Range<usize>, T)> {
    let inside = parts.iter().filter_map(|(part, value)| {
        let (start, end) = (part.start.max(range.start), part.end.min(range.end));
        (start < end).then(|| (start - range.start..end - range.start, value.clone()))
    });
    inside.collect()
}

pub fn cover(base: Vec<Background>, top: Vec<Background>) -> Vec<Background> {
    let mut parts = base;
    for (cover, _) in &top {
        let split = parts.into_iter().flat_map(|(part, color)| {
            [
                part.start..part.end.min(cover.start),
                part.start.max(cover.end)..part.end,
            ]
            .map(|range| (range, color))
        });
        parts = split.filter(|(range, _)| range.start < range.end).collect();
    }
    parts.extend(top);
    parts.sort_by_key(|(range, _)| range.start);
    parts
}

pub fn longest_line(lines: &[String]) -> Option<usize> {
    let lengths = lines.iter().map(|line| line.chars().count()).enumerate();
    lengths
        .max_by_key(|(_, length)| *length)
        .map(|(index, _)| index)
}

fn color(
    spans: &[Span],
    find: fn(Token) -> Rgba,
) -> impl Iterator<Item = (Range<usize>, HighlightStyle)> {
    let spans = spans.iter();
    spans.map(move |(range, token)| (range.clone(), HighlightStyle::color(find(*token).into())))
}
