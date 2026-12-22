use std::ops::Range;

use gpui::{HighlightStyle, Pixels, Rgba, StyledText, combine_highlights, px};
use highlight::{Span, Token};

use crate::theme;

pub const LINE_HEIGHT: Pixels = px(20.);
pub const FONT_SIZE: Pixels = px(13.);
const DIGIT_WIDTH: Pixels = px(8.);

pub fn render(line: &str, spans: &[Span]) -> StyledText {
    StyledText::new(line.to_owned()).with_highlights(color(spans, theme::token))
}

pub fn render_change(
    line: &str,
    spans: &[Span],
    words: &[Range<usize>],
    word_background: Rgba,
) -> StyledText {
    let words = words.iter().map(|range| {
        let background_color = Some(word_background.into());
        let style = HighlightStyle {
            background_color,
            ..Default::default()
        };
        (range.clone(), style)
    });
    let highlights = combine_highlights(color(spans, theme::token_on_change), words);
    StyledText::new(line.to_owned()).with_highlights(highlights)
}

pub fn number_width(line_count: usize) -> Pixels {
    DIGIT_WIDTH * line_count.to_string().len() as f32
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
