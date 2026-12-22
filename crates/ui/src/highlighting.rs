use futures::{
    StreamExt,
    channel::mpsc::{UnboundedSender, unbounded},
};
use gpui::{AppContext, Context, Task};
use highlight::{Highlighter, Span};
use project::File;

use crate::{tabs, workspace::Workspace};

const LINES_PER_BATCH: usize = 500;

type Batch = Vec<Vec<Span>>;

pub fn start(file: File, cx: &mut Context<Workspace>) -> Task<()> {
    let (sender, mut batches) = unbounded();
    let work = cx.background_spawn(async move { send_batches(&file, &sender) });
    cx.spawn(async move |workspace, cx| {
        while let Some(batch) = batches.next().await {
            let update = workspace.update(cx, |workspace, cx| show(workspace, batch, cx));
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
            .map(|line| tabs::shift(line, highlighter.highlight(line)));
        if sender.unbounded_send(spans.collect()).is_err() {
            return;
        }
    }
}

fn show(workspace: &mut Workspace, batch: Batch, cx: &mut Context<Workspace>) {
    if let Some(view) = &mut workspace.open_file {
        view.highlights.extend(batch);
        cx.notify();
    }
}
