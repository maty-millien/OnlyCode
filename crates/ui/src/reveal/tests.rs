use super::*;

const FOLDER: usize = 2;
const CHILDREN: usize = 4;

fn rows(frame: Frame) -> Vec<(usize, f32)> {
    let slots = 0..FOLDER + CHILDREN + 3;
    slots
        .flat_map(|slot| {
            let (index, shift) = frame.row(slot);
            let partial = frame.partial_row(slot);
            let partial = partial.map(|(index, _)| (index, (slot + 1) as f32));
            [Some((index, slot as f32 + shift)), partial]
        })
        .flatten()
        .collect()
}

#[test]
fn rows_follow_the_folder_as_it_opens_and_closes() {
    let start = Instant::now();
    let opening = Reveal::open(FOLDER, CHILDREN, 100., start);
    let closing = Reveal::close(FOLDER, CHILDREN, 100., start);
    assert_eq!(
        rows(opening.frame(start))[..4],
        [(0, 0.), (1, 1.), (2, 2.), (7, 3.)]
    );
    assert_eq!(opening.frame(start).hidden_rows(), 4.);

    let middle = start + Duration::from_millis(20);
    for frame in [opening.frame(middle), closing.frame(middle)] {
        let visible = CHILDREN as f32 - frame.hidden_rows();
        assert!(visible > 0. && visible < CHILDREN as f32);
        let height = frame.partial_row(FOLDER + visible as usize).unwrap().1;
        assert_eq!(height, visible.fract());
        let next = rows(frame).into_iter().find(|(index, _)| *index == 7);
        assert!((next.unwrap().1 - (3. + visible)).abs() < 0.001);
        assert_eq!(frame.opacity(FOLDER), 1.);
        assert_eq!(frame.opacity(FOLDER + 1), visible / CHILDREN as f32);
        assert_eq!(frame.opacity(FOLDER + CHILDREN), visible / CHILDREN as f32);
        assert_eq!(frame.opacity(FOLDER + CHILDREN + 1), 1.);
        assert_eq!(frame.turn(FOLDER, true), visible / CHILDREN as f32);
        assert_eq!([frame.turn(1, true), frame.turn(1, false)], [1., 0.]);
    }
    assert_eq!(Frame::default().turn(0, true), 1.);
    assert!(opening.frame(middle).is_expanded(FOLDER, true));
    assert!(!closing.frame(middle).is_expanded(FOLDER, true));
    assert!(closing.frame(middle).is_expanded(1, true));

    assert!(!closing.is_finished(start + CLOSE_DURATION - Duration::from_millis(1)));
    assert!(closing.is_finished(start + CLOSE_DURATION));
    assert!(!opening.is_finished(start + CLOSE_DURATION));
    assert!(opening.is_finished(start + OPEN_DURATION));
    assert_eq!(opening.frame(start + OPEN_DURATION).hidden_rows(), 0.);
}

#[test]
fn reversing_continues_from_the_current_position() {
    let start = Instant::now();
    let middle = start + Duration::from_millis(20);
    let mut reveal = Reveal::open(FOLDER, CHILDREN, 100., start);
    let before = reveal.frame(middle).hidden_rows();
    reveal.reverse(middle);
    assert!(reveal.is_closing());
    assert_eq!(reveal.frame(middle).hidden_rows(), before);
    assert_eq!(reveal.frame(middle + CLOSE_DURATION).hidden_rows(), 4.);
}

#[test]
fn only_the_visible_distance_is_animated() {
    let start = Instant::now();
    let closing = |rows_below| Reveal::close(FOLDER, 500, rows_below, start).frame(start);
    assert_eq!(closing(10.).hidden_rows(), 490.);
    assert_eq!(closing(-3.).hidden_rows(), 499.);
}

#[test]
fn indexes_skip_the_rows_that_disappear() {
    let start = Instant::now();
    let opening = Reveal::open(FOLDER, CHILDREN, 100., start);
    let closing = Reveal::close(FOLDER, CHILDREN, 100., start);
    assert_eq!(opening.index_once_finished(3), Some(3));
    let expected = [
        (1, Some(1)),
        (2, Some(2)),
        (3, None),
        (6, None),
        (7, Some(3)),
    ];
    for (index, after) in expected {
        assert_eq!(closing.index_once_finished(index), after, "{index}");
    }
}
