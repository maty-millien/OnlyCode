use std::{ops::Range, path::Path};

use gpui::{
    AnyElement, Context, Div, Entity, ListHorizontalSizingBehavior, Pixels, StyledText, Task,
    UniformListScrollHandle, div, prelude::*, uniform_list,
};
use highlight::Span;
use project::File;

use crate::{
    code::{self, LINE_HEIGHT},
    diff_view::DiffView,
    file_header, highlighting, tabs, theme,
    workspace::Workspace,
};

pub struct FileView {
    pub file: File,
    pub highlights: Vec<Vec<Span>>,
    pub diff: Option<Entity<DiffView>>,
    pub shows_diff: bool,
    _highlighting: Task<()>,
    longest_line: Option<usize>,
    scroll: UniformListScrollHandle,
}

impl FileView {
    pub fn new(
        mut file: File,
        diff: Option<Entity<DiffView>>,
        cx: &mut Context<Workspace>,
    ) -> Self {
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
            shows_diff: diff.is_some(),
            diff,
            _highlighting: highlighting,
            longest_line: code::longest_line(&file.lines),
            file,
            scroll: UniformListScrollHandle::new(),
        }
    }

    pub fn shown_diff(&self) -> Option<&Entity<DiffView>> {
        self.diff.as_ref().filter(|_| self.shows_diff)
    }

    pub fn render(&self, root: &Path, cx: &mut Context<Workspace>) -> Div {
        div()
            .debug_selector(|| "file-view".into())
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(file_header::render(self, root, cx))
            .child(self.render_content(cx))
    }

    fn render_content(&self, cx: &mut Context<Workspace>) -> AnyElement {
        match self.shown_diff() {
            Some(diff) => diff.clone().into_any_element(),
            None => self.render_lines(cx).into_any_element(),
        }
    }

    fn render_lines(&self, cx: &mut Context<Workspace>) -> impl IntoElement + use<> {
        uniform_list(
            "lines",
            self.file.lines.len(),
            cx.processor(|workspace, range: Range<usize>, _, _| {
                let view = workspace.open_file.as_ref();
                view.map_or_else(Vec::new, |view| view.render_visible(range))
            }),
        )
        .with_width_from_item(self.longest_line)
        .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained)
        .track_scroll(&self.scroll)
        .flex_1()
        .mb_4()
        .font_family(theme::CODE_FONT)
        .text_size(code::FONT_SIZE)
        .line_height(LINE_HEIGHT)
    }

    fn render_visible(&self, range: Range<usize>) -> Vec<Div> {
        let lines = &self.file.lines;
        let number_width = code::number_width(lines.len());
        let visible = lines.iter().enumerate();
        visible
            .skip(range.start)
            .take(range.len())
            .map(|(index, line)| {
                let spans = self.highlights.get(index).map_or(&[][..], Vec::as_slice);
                render_line(index, code::render(line, spans), number_width)
            })
            .collect()
    }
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
