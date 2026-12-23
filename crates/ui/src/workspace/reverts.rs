use std::{io, sync::Arc};

use gpui::{AppContext, Context};
use project::{FileDiff, Revert};

use super::{Workspace, notices::NoticeKind};
use crate::diff_view::DiffView;

impl Workspace {
    pub(super) fn revert(diff: Arc<FileDiff>, index: usize, cx: &mut Context<Self>) {
        let work = cx.background_spawn(async move { Revert::apply(&diff, index) });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| this.finish_revert(result, cx))
                .ok();
        })
        .detach();
    }

    fn finish_revert(&mut self, result: io::Result<Revert>, cx: &mut Context<Self>) {
        let result = result.map(|revert| {
            self.reverts.push(revert);
            self.show_notice("Change reverted".into(), NoticeKind::Reverted, cx);
        });
        self.show_result(result, cx);
        self.update_diff(cx, DiffView::reload);
        self.refresh_changes(cx).detach();
    }

    pub(super) fn undo_revert(&mut self, cx: &mut Context<Self>) {
        let Some(revert) = self.reverts.pop() else {
            return;
        };
        self.hide_notice(cx);
        self.show_result(revert.undo(), cx);
        self.update_diff(cx, DiffView::reload);
        self.refresh_changes(cx).detach();
    }
}
