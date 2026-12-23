use std::ops::Range;

use gpui::{App, IndentAdjustment, LineFragment, LineWrapperHandle, Pixels, font};

use crate::{code::Metrics, theme};

const HANGING_COLUMNS: u32 = 2;
const MIN_COLUMNS: f32 = 10.;

#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub range: Range<usize>,
    pub indent: u32,
}

pub struct Wrapper {
    lines: LineWrapperHandle,
    advance: Pixels,
    width: Option<Pixels>,
}

impl Wrapper {
    pub fn new(width: Option<Pixels>, metrics: Metrics, cx: &App) -> Self {
        let advance = metrics.advance(cx);
        Self {
            lines: cx
                .text_system()
                .line_wrapper(font(theme::CODE_FONT), metrics.font_size),
            advance,
            width: width.map(|width| width.max(advance * MIN_COLUMNS)),
        }
    }

    pub fn wrap(&mut self, line: &str) -> Vec<Piece> {
        let mut pieces = Vec::new();
        let mut piece = Piece {
            range: 0..line.len(),
            indent: 0,
        };
        let longest = self.advance * line.len() as f32;
        if let Some(width) = self.width.filter(|width| longest > *width) {
            let fragments = [LineFragment::text(line)];
            let indent = IndentAdjustment::ExtraColumns(HANGING_COLUMNS);
            for boundary in self.lines.wrap_line(&fragments, width, indent) {
                piece.range.end = boundary.ix;
                pieces.push(piece);
                piece = Piece {
                    range: boundary.ix..line.len(),
                    indent: boundary.next_indent,
                };
            }
        }
        pieces.push(piece);
        pieces
    }
}
