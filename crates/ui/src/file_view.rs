use std::path::Path;

use gpui::{
    Context, Div, FontWeight, ListHorizontalSizingBehavior, Pixels, UniformListScrollHandle, div,
    prelude::*, px, uniform_list,
};
use project::File;

use crate::{theme, workspace::Workspace};

const LINE_HEIGHT: Pixels = px(20.);
const FONT_SIZE: Pixels = px(13.);
const DIGIT_WIDTH: Pixels = px(8.);
const TAB: &str = "    ";

pub struct FileView {
    pub file: File,
    longest_line: Option<usize>,
    scroll: UniformListScrollHandle,
}

impl FileView {
    pub fn new(mut file: File) -> Self {
        for line in &mut file.lines {
            *line = line.replace('\t', TAB);
        }
        let lines = file.lines.iter().enumerate();
        Self {
            longest_line: lines
                .max_by_key(|(_, line)| line.chars().count())
                .map(|(index, _)| index),
            file,
            scroll: UniformListScrollHandle::new(),
        }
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
            .pt(px(14.))
            .pb_2()
            .font_weight(FontWeight::BOLD)
            .truncate()
            .child(path)
    }

    fn render_lines(&self, cx: &mut Context<Workspace>) -> impl IntoElement + use<> {
        uniform_list(
            "lines",
            self.file.lines.len(),
            cx.processor(|workspace, range: std::ops::Range<usize>, _, _| {
                let lines = workspace
                    .open_file
                    .as_ref()
                    .map_or(&[][..], |view| &view.file.lines);
                let number_width = DIGIT_WIDTH * lines.len().to_string().len() as f32;
                let visible = lines.iter().enumerate();
                visible
                    .skip(range.start)
                    .take(range.len())
                    .map(|(index, line)| render_line(index, line, number_width))
                    .collect()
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
}

fn render_line(index: usize, line: &str, number_width: Pixels) -> Div {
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
        .child(div().flex_none().child(line.to_owned()))
}
