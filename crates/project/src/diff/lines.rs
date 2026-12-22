use std::{ops::Range, time::Instant};

use similar::{DiffTag, TextDiff};

use super::{Hunk, Side};

pub fn compare(old: &[String], new: &[String], deadline: Instant) -> Vec<Hunk> {
    let (old, new) = (join(old), join(new));
    let diff = TextDiff::configure()
        .deadline(deadline)
        .indent_heuristic(true)
        .diff_lines(&old, &new);
    let changes = diff.ops().iter().filter(|it| it.tag() != DiffTag::Equal);
    changes
        .map(|change| Hunk {
            old: side(change.old_range()),
            new: side(change.new_range()),
        })
        .collect()
}

fn join(lines: &[String]) -> String {
    let lines = lines.iter().map(|line| line.replace('\r', " ") + "\n");
    lines.collect()
}

fn side(lines: Range<usize>) -> Side {
    Side {
        lines,
        words: Vec::new(),
    }
}
