use std::path::Path;

use project::{Hunk, Side};

use super::*;

type Lines = (Range<usize>, Range<usize>);

fn align(old_count: usize, new_count: usize, hunks: &[Lines]) -> Alignment {
    let side = |lines: &Range<usize>| Side {
        lines: lines.clone(),
        words: Vec::new(),
    };
    let hunks = hunks.iter().map(|(old, new)| Hunk {
        old: side(old),
        new: side(new),
    });
    Alignment::new(&FileDiff {
        path: Path::new("a.txt").into(),
        old: vec![String::new(); old_count],
        new: vec![String::new(); new_count],
        hunks: hunks.collect(),
        only_line_endings_differ: false,
    })
}

#[test]
fn one_side_waits_while_the_other_one_passes() {
    let alignment = align(100, 110, &[(20..20, 20..40), (50..60, 70..70)]);
    assert_eq!(alignment.total, 120.);
    let height = 30.;
    let expected = [
        (0., (0., 0.)),
        (5., (5., 5.)),
        (10., (10., 10.)),
        (20., (10., 20.)),
        (30., (10., 30.)),
        (40., (20., 40.)),
        (60., (40., 60.)),
        (65., (45., 60.)),
        (70., (50., 60.)),
        (90., (70., 80.)),
    ];
    for (position, tops) in expected {
        assert_eq!(alignment.tops(position, height), tops, "at {position}");
    }
    let added_at_the_end = align(50, 100, &[(50..50, 50..100)]);
    assert_eq!(added_at_the_end.tops(60., height), (20., 60.));
    assert_eq!(
        align(5, 100, &[(5..5, 5..100)]).tops(40., height),
        (0., 40.)
    );
}

#[test]
fn finds_changes_and_places() {
    let alignment = align(100, 110, &[(20..20, 20..40), (50..60, 70..70)]);
    assert_eq!(
        [0, 1].map(|index| alignment.start_of_change(index)),
        [20., 70.]
    );
    let changes = [0., 19., 20., 39., 41., 69., 70., 119.].map(|line| alignment.change_at(line));
    let (first, second) = (Some(0), Some(1));
    assert_eq!(
        changes,
        [None, None, first, first, first, first, second, second]
    );

    for (line, position) in [(0., 0.), (30., 30.), (60., 60.), (70., 80.), (90., 100.)] {
        assert_eq!(alignment.position_of_new_line(line), position);
        assert_eq!(alignment.new_line_at(position), line);
    }
    let removed = align(10, 0, &[(0..10, 0..0)]);
    assert_eq!(removed.tops(4., 3.), (4., 0.));
}
