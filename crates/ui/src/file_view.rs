mod arranging;

use std::ops::Range;

use gpui::{
    App, Context, Div, ListHorizontalSizingBehavior, Pixels, Task, UniformListScrollHandle, div,
    prelude::*, px, uniform_list,
};
use highlight::Span;
use project::File;

use crate::{
    code::{self, Metrics},
    diff_view::{
        rows::{Row, Rows, wrapping::Piece},
        viewport::Viewport,
    },
    highlighting, settings, tab_characters, theme,
    workspace::Workspace,
};

const SIDE_PADDING: Pixels = px(20.);
const NUMBER_GAP: Pixels = px(32.);

#[derive(Clone, Copy, PartialEq)]
struct Layout {
    width: Option<Pixels>,
    metrics: Metrics,
}

pub struct FileView {
    pub file: File,
    pub highlights: Vec<Vec<Span>>,
    _highlighting: Task<()>,
    longest_line: Option<usize>,
    scroll: UniformListScrollHandle,
    viewport: Viewport,
    layout: Option<Layout>,
    rows: Rows,
    target_line: Option<usize>,
}

impl FileView {
    pub fn new(mut file: File, cx: &mut Context<Workspace>) -> Self {
        let path = file.path.clone();
        let highlighting =
            highlighting::start(file.clone(), cx, move |workspace: &mut Workspace, batch| {
                if let Some(view) = workspace.open_files.find_mut(&path) {
                    view.highlights.extend(batch);
                }
            });
        for line in &mut file.lines {
            *line = tab_characters::expand(line);
        }
        Self {
            highlights: Vec::new(),
            _highlighting: highlighting,
            longest_line: code::longest_line(&file.lines),
            file,
            scroll: UniformListScrollHandle::new(),
            viewport: Viewport::default(),
            layout: None,
            rows: Rows::default(),
            target_line: None,
        }
    }

    pub fn render(&self, cx: &mut Context<Workspace>) -> impl IntoElement + use<> {
        let metrics = Metrics::read(cx);
        let list = uniform_list(
            "lines",
            self.rows.len(),
            cx.processor(move |workspace, range: Range<usize>, _, cx| {
                let view = workspace.open_files.active();
                view.map_or_else(Vec::new, |view| view.render_visible(range, metrics, cx))
            }),
        );
        let list = if settings::get(cx).wraps_lines {
            list
        } else {
            list.with_width_from_item(self.longest_line)
                .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained)
        };
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .mb_4()
            .flex()
            .flex_col()
            .font_family(theme::CODE_FONT)
            .text_size(metrics.font_size)
            .line_height(metrics.line_height)
            .child(self.viewport.measure())
            .child(list.track_scroll(&self.scroll).flex_1())
    }

    fn render_visible(&self, range: Range<usize>, metrics: Metrics, cx: &App) -> Vec<Div> {
        let number_width = metrics.number_width(self.file.lines.len());
        let advance = metrics.advance(cx);
        range
            .filter_map(|row| match self.rows.get(row)? {
                Row::Line { line, piece } => Some(
                    self.render_row(*line, piece, number_width, advance)
                        .h(metrics.line_height),
                ),
                Row::Filler | Row::Fold(_) => None,
            })
            .collect()
    }

    fn render_row(&self, line: usize, piece: &Piece, number_width: Pixels, advance: Pixels) -> Div {
        let start = piece.range.start;
        let spans = self.highlights.get(line).map_or(&[][..], Vec::as_slice);
        let spans = code::clip(spans, &piece.range);
        let text = &self.file.lines[line][piece.range.clone()];
        let number = (start == 0).then(|| (line + 1).to_string());
        div()
            .debug_selector(|| match start {
                0 => format!("line-{line}"),
                _ => format!("line-{line}-from-{start}"),
            })
            .flex()
            .px(SIDE_PADDING)
            .whitespace_nowrap()
            .child(
                div()
                    .w(number_width)
                    .mr(NUMBER_GAP)
                    .flex_none()
                    .text_right()
                    .text_color(theme::line_number())
                    .children(number),
            )
            .child(
                div()
                    .flex_none()
                    .pl(advance * piece.indent as f32)
                    .child(code::render(text, &spans)),
            )
    }
}
