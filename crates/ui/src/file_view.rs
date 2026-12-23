use std::ops::Range;

use gpui::{
    App, Context, Div, ListHorizontalSizingBehavior, Pixels, ScrollStrategy, Task,
    UniformListScrollHandle, div, point, prelude::*, px, uniform_list,
};
use highlight::Span;
use project::File;

use crate::{
    code::{self, Metrics},
    diff_view::{
        rows::{
            Row, Rows,
            wrapping::{Piece, Wrapper},
        },
        viewport::Viewport,
    },
    highlighting, settings, tabs, theme,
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
        let highlighting =
            highlighting::start(file.clone(), cx, |workspace: &mut Workspace, batch| {
                if let Some(view) = &mut workspace.open_file {
                    view.highlights.extend(batch);
                }
            });
        for line in &mut file.lines {
            *line = tabs::expand(line);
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

    pub fn scroll_to_line(&mut self, line: usize) {
        self.target_line = Some(line);
    }

    pub fn arrange(&mut self, cx: &App) {
        if self.viewport.width() == Pixels::ZERO {
            return;
        }
        let metrics = Metrics::read(cx);
        let wraps_lines = settings::get(cx).wraps_lines;
        let width = wraps_lines.then(|| self.text_width(metrics));
        let layout = Layout { width, metrics };
        if self.layout != Some(layout) {
            let top_line = self.top_line();
            self.rows = self.wrap_lines(layout, cx);
            self.layout = Some(layout);
            self.restore_top_line(top_line, layout);
        }
        if let Some(line) = self.target_line.take() {
            let row = self.rows.row_of(line as f32) as usize;
            self.scroll.scroll_to_item(row, ScrollStrategy::Center);
        }
    }

    fn text_width(&self, metrics: Metrics) -> Pixels {
        let number_width = metrics.number_width(self.file.lines.len());
        (self.viewport.width() - SIDE_PADDING * 2. - number_width - NUMBER_GAP).floor()
    }

    fn wrap_lines(&self, layout: Layout, cx: &App) -> Rows {
        let mut wrapper = Wrapper::new(layout.width, layout.metrics, cx);
        let mut rows = Rows::default();
        for (index, line) in self.file.lines.iter().enumerate() {
            let pieces = wrapper.wrap(line);
            let count = pieces.len();
            rows.push_line(index, pieces, count);
        }
        rows
    }

    fn top_line(&self) -> f32 {
        let top = -self.scroll.0.borrow().base_handle.offset().y;
        let height = self.layout.map(|layout| layout.metrics.line_height);
        height.map_or(0., |height| self.rows.line_at(top / height))
    }

    fn restore_top_line(&self, line: f32, layout: Layout) {
        let handle = &self.scroll.0.borrow().base_handle;
        let top = layout.metrics.line_height * self.rows.row_of(line);
        let left = layout.width.map_or(handle.offset().x, |_| Pixels::ZERO);
        handle.set_offset(point(left, -top));
    }

    pub fn render(&self, cx: &mut Context<Workspace>) -> impl IntoElement + use<> {
        let metrics = Metrics::read(cx);
        let list = uniform_list(
            "lines",
            self.rows.len(),
            cx.processor(move |workspace, range: Range<usize>, _, cx| {
                let view = workspace.open_file.as_ref();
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
