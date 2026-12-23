use std::{path::Path, time::Duration};

use gpui::{Context, Task, prelude::*};
use project::Changes;

use super::Workspace;
use crate::settings;

pub const REFRESH_INTERVAL: Duration = Duration::from_secs(2);

impl Workspace {
    pub fn watch_changes(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(REFRESH_INTERVAL).await;
                let Ok(refresh) = this.update(cx, |this, cx| this.refresh_changes(cx)) else {
                    break;
                };
                refresh.await;
            }
        })
        .detach();
    }

    pub fn refresh_changes(&self, cx: &mut Context<Self>) -> Task<()> {
        let Some(project) = &self.project else {
            return Task::ready(());
        };
        self.refresh_diff(cx);
        let root = project.root().to_path_buf();
        let changes = cx.background_spawn(async move { Changes::read(&root) });
        cx.spawn(async move |this, cx| {
            let changes = changes.await;
            let review = this.update(cx, |this, cx| this.show_changes(changes, cx));
            if let Ok(review) = review {
                review.await;
            }
        })
    }

    fn show_changes(&mut self, changes: Changes, cx: &mut Context<Self>) -> Task<()> {
        if !self.shows_root(changes.root()) {
            return Task::ready(());
        }
        let review = self.refresh_review(changes.clone(), cx);
        if let Some(project) = &mut self.project
            && project.update_changes(changes)
        {
            cx.notify();
        }
        review
    }

    fn refresh_review(&self, changes: Changes, cx: &mut Context<Self>) -> Task<()> {
        let root = changes.root().to_path_buf();
        let last = self.review.read(cx).files.clone();
        let whitespace = settings::get(cx).whitespace;
        let files = cx.background_spawn(async move { changes.read_files(whitespace, &last) });
        cx.spawn(async move |this, cx| {
            let files = files.await;
            this.update(cx, |this, cx| {
                if this.shows_root(&root) {
                    this.review
                        .update(cx, |review, cx| review.set_files(files, cx));
                }
            })
            .ok();
        })
    }

    fn shows_root(&self, root: &Path) -> bool {
        let project = self.project.as_ref();
        project.is_some_and(|project| project.root() == root)
    }
}
