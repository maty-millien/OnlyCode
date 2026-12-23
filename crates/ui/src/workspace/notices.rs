use std::time::Duration;

use gpui::{Context, Div, Task, div, prelude::*, px};

use super::Workspace;
use crate::theme;

const DURATION: Duration = Duration::from_secs(6);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeKind {
    LeaveFile(isize),
    Reverted,
}

pub struct Notice {
    text: String,
    kind: NoticeKind,
    _hide: Task<()>,
}

impl Workspace {
    pub(super) fn show_notice(&mut self, text: String, kind: NoticeKind, cx: &mut Context<Self>) {
        let hide = cx.spawn(async move |this, cx| {
            cx.background_executor().timer(DURATION).await;
            this.update(cx, |this, cx| this.hide_notice(cx)).ok();
        });
        self.notice = Some(Notice {
            text,
            kind,
            _hide: hide,
        });
        cx.notify();
    }

    pub(super) fn hide_notice(&mut self, cx: &mut Context<Self>) {
        if self.notice.take().is_some() {
            cx.notify();
        }
    }

    pub(super) fn shows_notice(&self, kind: NoticeKind) -> bool {
        self.notice.as_ref().is_some_and(|it| it.kind == kind)
    }

    pub fn render_notice(&self, cx: &mut Context<Self>) -> Option<Div> {
        let notice = self.notice.as_ref()?;
        let undo = (notice.kind == NoticeKind::Reverted).then(|| {
            div()
                .id("undo-revert")
                .debug_selector(|| "undo-revert".into())
                .cursor_pointer()
                .text_color(theme::accent())
                .on_click(cx.listener(|this, _, _, cx| this.undo_revert(cx)))
                .child("Undo")
        });
        let label = div()
            .debug_selector(|| format!("notice-{:?}", notice.kind))
            .flex()
            .gap_3()
            .px_4()
            .py_2()
            .rounded_full()
            .border_1()
            .border_color(theme::border())
            .bg(theme::background())
            .occlude()
            .child(notice.text.clone())
            .children(undo);
        Some(
            div()
                .absolute()
                .bottom(px(40.))
                .left_0()
                .right_0()
                .flex()
                .justify_center()
                .child(label),
        )
    }
}
