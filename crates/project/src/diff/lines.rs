use std::{ops::Range, time::Instant};

use similar::{DiffTag, TextDiff};

use super::{Hunk, HunkSide, Whitespace};

pub fn compare(
    old: &[String],
    new: &[String],
    whitespace: Whitespace,
    deadline: Instant,
) -> Vec<Hunk> {
    let (old, new) = (join(old, whitespace), join(new, whitespace));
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

fn join(lines: &[String], whitespace: Whitespace) -> String {
    let lines = lines.iter().map(|line| match whitespace {
        Whitespace::Compared => line.replace('\r', " ") + "\n",
        Whitespace::Ignored => line.split_whitespace().collect::<String>() + "\n",
    });
    lines.collect()
}

fn side(lines: Range<usize>) -> HunkSide {
    HunkSide {
        lines,
        words: Vec::new(),
    }
}
