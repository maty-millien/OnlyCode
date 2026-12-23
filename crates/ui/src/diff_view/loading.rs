use std::{io, time::Duration};

use gpui::{AppContext, Context};
use project::{FileDiff, Version};

use super::{DiffView, content::Content, pane::Pane, side::Side};
use crate::settings;

const SLOW: Duration = Duration::from_millis(300);

impl DiffView {
    pub fn reload(&mut self, cx: &mut Context<Self>) {
        self.loading = None;
        self.refresh(cx);
    }

    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.loading.is_some() {
            return;
        }
        let (path, last_version) = (self.path.clone(), self.version.clone());
        let whitespace = settings::get(cx).whitespace;
        let work = cx.background_spawn(async move {
            let version = (Version::read(&path), whitespace);
            let is_new = last_version.as_ref() != Some(&version);
            is_new.then(|| (version, FileDiff::read(&path, whitespace)))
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

    pub(super) fn watch_slowness(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SLOW).await;
            this.update(cx, |this, cx| {
                this.is_slow = true;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn show(&mut self, diff: io::Result<FileDiff>, cx: &mut Context<Self>) {
        let last = self.content.take().and_then(Result::ok);
        self.selection = None;
        self.menu = None;
        self.content = Some(match diff {
            Ok(diff) => Ok(self.prepare(diff, last, cx)),
            Err(error) => Err(error.to_string().into()),
        });
        self.find_matches();
        cx.notify();
    }

    fn prepare(
        &mut self,
        diff: FileDiff,
        last: Option<Content>,
        cx: &mut Context<Self>,
    ) -> Content {
        let chosen = self.scrolling.chosen();
        let chosen = chosen.and_then(|index| last.as_ref()?.changes.get(index).copied());
        if let Some(last) = last.as_ref().filter(|last| last.flow.alignment.total > 0.) {
            self.scrolling.keep_place(&last.flow);
        }
        let (old, new) = last.map(|last| (last.old, last.new)).unzip();
        let old = Pane::new(Side::Old, &diff, old, cx);
        let new = Pane::new(Side::New, &diff, new, cx);
        let content = Content::new(diff, old, new);
        let chosen = content.changes.iter().position(|id| Some(*id) == chosen);
        self.scrolling.choose(chosen);
        content
    }
}
