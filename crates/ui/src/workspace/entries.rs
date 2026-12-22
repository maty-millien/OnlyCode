use std::{io, time::Instant};

use gpui::{Context, Pixels, Window};
use project::File;

use super::Workspace;
use crate::{
    entry_list::ROW_HEIGHT,
    file_view::FileView,
    reveal::{Frame, Reveal},
};

impl Workspace {
    pub fn open_entry(&mut self, index: usize, cx: &mut Context<Self>) {
        self.dismiss_full_name(cx);
        if let Some(reveal) = self.reveal.as_mut().filter(|it| it.folder == index) {
            reveal.reverse(cx.background_executor().now());
            cx.notify();
        } else if let Some(index) = self.finish_reveal(index) {
            self.open_settled_entry(index, cx);
        }
    }

    pub(super) fn next_frame(&mut self, window: &Window, cx: &Context<Self>) -> Frame {
        let now = cx.background_executor().now();
        if self.reveal.as_ref().is_some_and(|it| it.is_finished(now)) {
            self.finish_reveal(0);
        }
        let Some(reveal) = &self.reveal else {
            return Frame::default();
        };
        window.request_animation_frame();
        let frame = reveal.frame(now);
        self.keep_scroll_inside(frame);
        frame
    }

    fn open_settled_entry(&mut self, index: usize, cx: &mut Context<Self>) {
        let mut entries = self.project.iter().flat_map(|project| project.entries());
        let result = match entries.nth(index) {
            Some(entry) if entry.is_expanded => {
                self.close_directory(index, cx);
                Ok(())
            }
            Some(entry) if entry.is_directory => self.expand_directory(index, cx),
            Some(entry) => {
                File::read(&entry.path).map(|file| self.open_file = Some(FileView::new(file, cx)))
            }
            None => Ok(()),
        };
        self.show_result(result, cx);
    }

    fn expand_directory(&mut self, index: usize, cx: &Context<Self>) -> io::Result<()> {
        self.toggle_directory(index)?;
        self.reveal = self.start_reveal(index, Reveal::open, cx);
        Ok(())
    }

    fn close_directory(&mut self, index: usize, cx: &Context<Self>) {
        self.reveal = self.start_reveal(index, Reveal::close, cx);
        if self.reveal.is_none() {
            self.toggle_directory(index).ok();
        }
    }

    fn start_reveal(
        &self,
        folder: usize,
        start: impl Fn(usize, usize, f32, Instant) -> Reveal,
        cx: &Context<Self>,
    ) -> Option<Reveal> {
        let children = self.project.as_ref()?.descendant_count(folder);
        let now = cx.background_executor().now();
        let is_animated = children > 0 && !cx.reduce_motion();
        is_animated.then(|| start(folder, children, self.rows_below(folder), now))
    }

    fn finish_reveal(&mut self, index: usize) -> Option<usize> {
        let Some(reveal) = self.reveal.take() else {
            return Some(index);
        };
        if reveal.is_closing() {
            self.full_name = None;
            self.toggle_directory(reveal.folder).ok();
        }
        reveal.index_once_finished(index)
    }

    fn toggle_directory(&mut self, index: usize) -> io::Result<()> {
        let project = self.project.as_mut();
        project.map_or(Ok(()), |project| project.toggle_directory(index))
    }

    pub(super) fn rows_below(&self, index: usize) -> f32 {
        let scroll = &self.scroll.0.borrow().base_handle;
        let bottom = scroll.bounds().size.height - scroll.offset().y;
        bottom / ROW_HEIGHT - (index + 1) as f32
    }

    fn keep_scroll_inside(&self, frame: Frame) {
        let count = self.project.iter().flat_map(|it| it.entries()).count();
        let content = ROW_HEIGHT * (count as f32 - frame.hidden_rows());
        let scroll = &self.scroll.0.borrow().base_handle;
        let mut offset = scroll.offset();
        let lowest = (scroll.bounds().size.height - content).min(Pixels::ZERO);
        offset.y = offset.y.max(lowest);
        scroll.set_offset(offset);
    }
}
