use std::ops::Range;

const TAB: &str = "    ";

pub fn expand(line: &str) -> String {
    line.replace('\t', TAB)
}

pub fn shift<T>(line: &str, mut spans: Vec<(Range<usize>, T)>) -> Vec<(Range<usize>, T)> {
    let mut added = 0;
    let mut tabs = line.match_indices('\t').map(|(tab, _)| tab).peekable();
    let mut shifted = |offset: usize| {
        while tabs.next_if(|tab| *tab < offset).is_some() {
            added += TAB.len() - 1;
        }
        offset + added
    };
    for (range, _) in &mut spans {
        *range = shifted(range.start)..shifted(range.end);
    }
    spans
}

pub fn shrink(line: &str, expanded: usize) -> usize {
    let mut position = 0;
    let mut characters = line.char_indices();
    let found = characters.find(|(_, character)| {
        let is_past = position >= expanded;
        position += if *character == '\t' {
            TAB.len()
        } else {
            character.len_utf8()
        };
        is_past
    });
    found.map_or(line.len(), |(offset, _)| offset)
}
