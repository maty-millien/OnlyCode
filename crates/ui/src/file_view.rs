use std::ops::Range;

use gpui::{
    Context, Div, ListHorizontalSizingBehavior, Pixels, ScrollStrategy, StyledText, Task,
    UniformListScrollHandle, div, prelude::*, uniform_list,
};
use highlight::Span;
use project::File;

use crate::{
    code::{self, Metrics},
    highlighting, tabs, theme,
    workspace::Workspace,
};

pub struct FileView {
    pub file: File,
    pub highlights: Vec<Vec<Span>>,
    _highlighting: Task<()>,
    longest_line: Option<usize>,
    scroll: UniformListScrollHandle,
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
        }
    }

    pub fn scroll_to_line(&self, line: usize) {
        self.scroll.scroll_to_item(line, ScrollStrategy::Center);
    }

    pub fn render(&self, cx: &mut Context<Workspace>) -> impl IntoElement + use<> {
        let metrics = Metrics::read(cx);
        uniform_list(
            "lines",
            self.file.lines.len(),
            cx.processor(move |workspace, range: Range<usize>, _, _| {
                let view = workspace.open_file.as_ref();
                view.map_or_else(Vec::new, |view| view.render_visible(range, metrics))
            }),
        )
        .with_width_from_item(self.longest_line)
        .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained)
        .track_scroll(&self.scroll)
        .flex_1()
        .mb_4()
        .font_family(theme::CODE_FONT)
        .text_size(metrics.font_size)
        .line_height(metrics.line_height)
    }

    fn render_visible(&self, range: Range<usize>, metrics: Metrics) -> Vec<Div> {
        let lines = &self.file.lines;
        let number_width = metrics.number_width(lines.len());
        let visible = lines.iter().enumerate();
        visible
            .skip(range.start)
            .take(range.len())
            .map(|(index, line)| {
                let spans = self.highlights.get(index).map_or(&[][..], Vec::as_slice);
                render_line(index, code::render(line, spans), number_width).h(metrics.line_height)
            })
            .collect()
    }
}

fn render_line(index: usize, code: StyledText, number_width: Pixels) -> Div {
    div()
        .debug_selector(|| format!("line-{index}"))
        .flex()
        .px_5()
        .whitespace_nowrap()
        .child(
            div()
                .w(number_width)
                .mr_8()
                .flex_none()
                .text_right()
                .text_color(theme::line_number())
                .child((index + 1).to_string()),
        )
        .child(div().flex_none().child(code))
}
