use std::{ops::Range, path::Path};

use gpui::{
    Context, Div, HighlightStyle, ListHorizontalSizingBehavior, Pixels, StyledText, Task,
    UniformListScrollHandle, div, prelude::*, px, uniform_list,
};
use highlight::Span;
use project::File;

use crate::{highlighting, tab_characters, theme, workspace::Workspace};

const LINE_HEIGHT: Pixels = px(20.);
const FONT_SIZE: Pixels = px(13.);
const DIGIT_WIDTH: Pixels = px(8.);

pub struct FileView {
    pub file: File,
    pub highlights: Vec<Vec<Span>>,
    _highlighting: Task<()>,
    longest_line: Option<usize>,
    scroll: UniformListScrollHandle,
}

impl FileView {
    pub fn new(mut file: File, cx: &mut Context<Workspace>) -> Self {
        let highlighting = highlighting::start(file.clone(), cx);
        for line in &mut file.lines {
            *line = tab_characters::expand(line);
        }
        let lines = file.lines.iter().enumerate();
        Self {
            highlights: Vec::new(),
            _highlighting: highlighting,
            longest_line: lines
                .max_by_key(|(_, line)| line.chars().count())
                .map(|(index, _)| index),
            file,
            scroll: UniformListScrollHandle::new(),
        }
    }

    pub fn reload(&mut self, view: Self) {
        let scroll = self.scroll.clone();
        *self = Self { scroll, ..view };
    }

    pub fn render(&self, root: &Path, cx: &mut Context<Workspace>) -> Div {
        div()
            .debug_selector(|| "file-view".into())
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(self.render_header(root))
            .child(self.render_lines(cx))
    }

    fn render_header(&self, root: &Path) -> Div {
        let path = self.file.path.strip_prefix(root);
        let path = path.unwrap_or(&self.file.path).display().to_string();
        div()
            .px_5()
            .py_2()
            .text_xs()
            .text_color(theme::icon())
            .truncate()
            .child(path)
    }

    fn render_lines(&self, cx: &mut Context<Workspace>) -> impl IntoElement + use<> {
        uniform_list(
            "lines",
            self.file.lines.len(),
            cx.processor(|workspace, range: Range<usize>, _, _| {
                let view = workspace.open_files.active();
                view.map_or_else(Vec::new, |view| view.render_visible(range))
            }),
        )
        .with_width_from_item(self.longest_line)
        .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained)
        .track_scroll(&self.scroll)
        .flex_1()
        .mb_4()
        .font_family(theme::CODE_FONT)
        .text_size(FONT_SIZE)
        .line_height(LINE_HEIGHT)
    }

    fn render_visible(&self, range: Range<usize>) -> Vec<Div> {
        let lines = &self.file.lines;
        let number_width = DIGIT_WIDTH * lines.len().to_string().len() as f32;
        let visible = lines.iter().enumerate();
        visible
            .skip(range.start)
            .take(range.len())
            .map(|(index, line)| {
                let spans = self.highlights.get(index).map_or(&[][..], Vec::as_slice);
                render_line(index, render_code(line, spans), number_width)
            })
            .collect()
    }
}

fn render_code(line: &str, spans: &[Span]) -> StyledText {
    let highlights = spans.iter().map(|(range, token)| {
        let color = theme::token(*token).into();
        (range.clone(), HighlightStyle::color(color))
    });
    StyledText::new(line.to_owned()).with_highlights(highlights)
}

fn render_line(index: usize, code: StyledText, number_width: Pixels) -> Div {
    div()
        .debug_selector(|| format!("line-{index}"))
        .h(LINE_HEIGHT)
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
