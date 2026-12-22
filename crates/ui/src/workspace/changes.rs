use std::time::Duration;

use gpui::{Context, Task, prelude::*};
use project::Changes;

use super::Workspace;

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
            this.update(cx, |this, cx| this.show_changes(changes, cx))
                .ok();
        })
    }

    fn show_changes(&mut self, changes: Changes, cx: &mut Context<Self>) {
        if let Some(project) = &mut self.project
            && project.update_changes(changes)
        {
            cx.notify();
        }
    }
}
