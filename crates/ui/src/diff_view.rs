mod alignment;
mod blocks;
mod layout;
mod pane;
mod scrolling;

use std::{path::PathBuf, rc::Rc};

use gpui::{Context, Div, ScrollEvent, SharedString, Task, Window, div, prelude::*};
use project::{FileDiff, Hunk, Version};

use crate::{code, theme};
use alignment::Alignment;
use layout::{render_message, render_panes};
use pane::{Pane, Side};
use scrolling::Scrolling;

pub struct DiffView {
    path: PathBuf,
    version: Option<Version>,
    content: Option<Result<Content, SharedString>>,
    scrolling: Scrolling,
    loading: Option<Task<()>>,
}

struct Content {
    old: Pane,
    new: Pane,
    hunks: Rc<[Hunk]>,
    alignment: Alignment,
    only_line_endings_differ: bool,
}

impl DiffView {
    pub fn new(path: PathBuf, cx: &mut Context<Self>) -> Self {
        let mut view = Self {
            path,
            version: None,
            content: None,
            scrolling: Scrolling::default(),
            loading: None,
        };
        view.refresh(cx);
        view
    }

    pub fn change_count(&self) -> Option<usize> {
        self.content().map(|content| content.hunks.len())
    }

    pub fn go_to_next_change(&mut self, cx: &mut Context<Self>) {
        self.scrolling.go_to_next_change(self.change_count());
        cx.notify();
    }

    pub fn go_to_previous_change(&mut self, cx: &mut Context<Self>) {
        self.scrolling.go_to_previous_change();
        cx.notify();
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.loading.is_some() {
            return;
        }
        let (path, last_version) = (self.path.clone(), self.version.clone());
        let work = cx.background_spawn(async move {
            let version = Version::read(&path);
            let is_new = last_version.as_ref() != Some(&version);
            is_new.then(|| (version, FileDiff::read(&path)))
        });
        self.loading = Some(cx.spawn(async move |this, cx| {
            let loaded = work.await;
            this.update(cx, |this, cx| {
                this.loading = None;
                if let Some((version, diff)) = loaded {
                    this.version = Some(version);
                    this.show(diff, cx);
                }
            })
            .ok();
        }));
    }

    fn show(&mut self, diff: std::io::Result<FileDiff>, cx: &mut Context<Self>) {
        let last = self.content.take().and_then(Result::ok);
        self.content = Some(match diff {
            Ok(diff) => Ok(self.prepare(diff, last, cx)),
            Err(error) => Err(error.to_string().into()),
        });
        cx.notify();
    }

    fn prepare(
        &mut self,
        diff: FileDiff,
        last: Option<Content>,
        cx: &mut Context<Self>,
    ) -> Content {
        let alignment = Alignment::new(&diff);
        let (old, new) = match last {
            Some(last) => {
                self.scrolling.keep_place(&last.alignment, &alignment);
                (Some(last.old), Some(last.new))
            }
            None => (None, None),
        };
        Content {
            old: Pane::new(Side::Old, &diff, old, cx),
            new: Pane::new(Side::New, &diff, new, cx),
            hunks: diff.hunks.into(),
            alignment,
            only_line_endings_differ: diff.only_line_endings_differ,
        }
    }

    fn content(&self) -> Option<&Content> {
        self.content.as_ref()?.as_ref().ok()
    }

    fn pane_mut(&mut self, side: Side) -> Option<&mut Pane> {
        let content = self.content.as_mut()?.as_mut().ok()?;
        Some(match side {
            Side::Old => &mut content.old,
            Side::New => &mut content.new,
        })
    }

    fn pane(&self, side: Side) -> Option<&Pane> {
        let content = self.content()?;
        Some(match side {
            Side::Old => &content.old,
            Side::New => &content.new,
        })
    }

    fn scroll(&mut self, event: &ScrollEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.scrolling
            .scroll(event.delta.pixel_delta(window.line_height()));
        cx.notify();
    }

    fn render_content(&mut self, cx: &mut Context<Self>) -> Div {
        match &self.content {
            None => div(),
            Some(Err(message)) => render_message(message.clone()),
            Some(Ok(content)) if content.hunks.is_empty() => {
                render_message(if content.only_line_endings_differ {
                    "Only the line endings changed".into()
                } else {
                    "No changes since the last commit".into()
                })
            }
            Some(Ok(content)) => {
                self.scrolling.apply(content);
                render_panes(content, cx)
            }
        }
    }
}

impl Render for DiffView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .debug_selector(|| "diff-view".into())
            .relative()
            .flex_1()
            .min_h_0()
            .mb_4()
            .flex()
            .font_family(theme::CODE_FONT)
            .text_size(code::FONT_SIZE)
            .line_height(code::LINE_HEIGHT)
            .child(self.scrolling.measure())
            .child(self.render_content(cx).size_full())
    }
}

#[cfg(test)]
mod tests;
