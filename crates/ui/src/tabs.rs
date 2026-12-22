use highlight::Span;

const TAB: &str = "    ";

pub fn expand(line: &str) -> String {
    line.replace('\t', TAB)
}

pub fn shift(line: &str, mut spans: Vec<Span>) -> Vec<Span> {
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
