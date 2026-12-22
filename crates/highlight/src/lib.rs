mod language;
mod token;

use std::{ops::Range, path::Path};

use syntect::parsing::{ParseState, ScopeStack};

pub use token::Token;

pub type Span = (Range<usize>, Token);

pub const MAX_LINE_LENGTH: usize = 10_000;

pub struct Highlighter {
    state: ParseState,
    scopes: ScopeStack,
}

impl Highlighter {
    pub fn new(path: &Path, first_line: &str) -> Option<Self> {
        let name = path.file_name()?.to_string_lossy();
        let language = language::find(&name, first_line)?;
        Some(Self {
            state: ParseState::new(language),
            scopes: ScopeStack::new(),
        })
    }

    pub fn highlight(&mut self, line: &str) -> Vec<Span> {
        let mut spans = Vec::new();
        if line.len() > MAX_LINE_LENGTH {
            return spans;
        }
        let text = format!("{line}\n");
        let changes = self.state.parse_line(&text, language::all());
        let mut start = 0;
        for (end, change) in changes.unwrap_or_default() {
            push(
                &mut spans,
                start..end.min(line.len()),
                token::find(&self.scopes),
            );
            start = end;
            self.scopes.apply(&change).ok();
        }
        push(&mut spans, start..line.len(), token::find(&self.scopes));
        spans
    }
}

fn push(spans: &mut Vec<Span>, range: Range<usize>, token: Option<Token>) {
    let Some(token) = token.filter(|_| !range.is_empty()) else {
        return;
    };
    match spans.last_mut() {
        Some((last, last_token)) if last.end == range.start && *last_token == token => {
            last.end = range.end;
        }
        _ => spans.push((range, token)),
    }
}

#[cfg(test)]
mod tests;
