use std::path::Path;

use futures::{
    StreamExt,
    channel::mpsc::{UnboundedSender, unbounded},
};
use gpui::{AppContext, Context, Task};
use highlight::{Highlighter, Span};
use project::File;

use crate::{tab_characters, workspace::Workspace};

const LINES_PER_BATCH: usize = 500;

type Batch = Vec<Vec<Span>>;

pub fn start(file: File, cx: &mut Context<Workspace>) -> Task<()> {
    let path = file.path.clone();
    let (sender, mut batches) = unbounded();
    let work = cx.background_spawn(async move { send_batches(&file, &sender) });
    cx.spawn(async move |workspace, cx| {
        while let Some(batch) = batches.next().await {
            let update = workspace.update(cx, |workspace, cx| show(workspace, &path, batch, cx));
            update.ok();
        }
        work.await;
    })
}

fn send_batches(file: &File, sender: &UnboundedSender<Batch>) {
    let first_line = file.lines.first().map_or("", String::as_str);
    let Some(mut highlighter) = Highlighter::new(&file.path, first_line) else {
        return;
    };
    for lines in file.lines.chunks(LINES_PER_BATCH) {
        let spans = lines
            .iter()
            .map(|line| tab_characters::shift(line, highlighter.highlight(line)));
        if sender.unbounded_send(spans.collect()).is_err() {
            return;
        }
    }
}

fn show(workspace: &mut Workspace, path: &Path, batch: Batch, cx: &mut Context<Workspace>) {
    if let Some(view) = workspace.open_files.find_mut(path) {
        view.highlights.extend(batch);
        cx.notify();
    }
}
