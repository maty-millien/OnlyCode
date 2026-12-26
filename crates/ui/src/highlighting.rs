use futures::{
    StreamExt,
    channel::mpsc::{UnboundedSender, unbounded},
};
use gpui::{AppContext, Context, Task};
use highlight::{Highlighter, Span};
use project::File;

use crate::tab_characters;

const LINES_PER_BATCH: usize = 500;

pub type Batch = Vec<Vec<Span>>;

pub fn start<T: 'static>(
    file: File,
    cx: &mut Context<T>,
    show: impl Fn(&mut T, Batch) + 'static,
) -> Task<()> {
    let (sender, mut batches) = unbounded();
    let work = cx.background_spawn(async move { send_batches(&file, &sender) });
    cx.spawn(async move |view, cx| {
        while let Some(batch) = batches.next().await {
            let update = view.update(cx, |view, cx| {
                show(view, batch);
                cx.notify();
            });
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
