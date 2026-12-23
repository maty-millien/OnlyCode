use std::{ops::Range, time::Instant};

use similar::{Algorithm, DiffTag, capture_diff_slices_deadline};

use super::{ChangeKind, Hunk, HunkSide, Whitespace};

#[derive(PartialEq, Eq)]
enum Class {
    Word,
    Space,
    Symbol,
}

struct Token<'a> {
    line: usize,
    range: Range<usize>,
    text: &'a str,
}

pub fn compare(
    hunk: &mut Hunk,
    (old_lines, new_lines): (&[String], &[String]),
    whitespace: Whitespace,
    deadline: Instant,
) {
    if hunk.kind() != ChangeKind::Modified {
        return;
    }
    let old = tokenize(old_lines, &hunk.old.lines);
    let new = tokenize(new_lines, &hunk.new.lines);
    let operations =
        capture_diff_slices_deadline(Algorithm::Myers, &texts(&old), &texts(&new), Some(deadline));
    for operation in operations {
        if operation.tag() != DiffTag::Equal {
            mark(&mut hunk.old, &old[operation.old_range()]);
            mark(&mut hunk.new, &new[operation.new_range()]);
        }
    }
    if whitespace == Whitespace::Ignored {
        for side in [(&mut hunk.old, old_lines), (&mut hunk.new, new_lines)] {
            forget_spaces(side);
        }
    }
}

fn forget_spaces((side, lines): (&mut HunkSide, &[String])) {
    let is_visible =
        |(line, range): &(usize, Range<usize>)| !lines[*line][range.clone()].trim().is_empty();
    side.words.retain(is_visible);
}

fn texts<'a>(tokens: &[Token<'a>]) -> Vec<&'a str> {
    tokens.iter().map(|token| token.text).collect()
}

fn mark(side: &mut HunkSide, tokens: &[Token]) {
    for token in tokens.iter().filter(|token| !token.range.is_empty()) {
        match side.words.last_mut() {
            Some((line, range)) if *line == token.line && range.end == token.range.start => {
                range.end = token.range.end;
            }
            _ => side.words.push((token.line, token.range.clone())),
        }
    }
}

fn tokenize<'a>(lines: &'a [String], range: &Range<usize>) -> Vec<Token<'a>> {
    let numbered = range.clone().zip(&lines[range.clone()]);
    numbered
        .flat_map(|(index, line)| tokenize_line(index, line))
        .collect()
}

fn tokenize_line(line: usize, text: &str) -> Vec<Token<'_>> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut last_class = Class::Symbol;
    for (start, character) in text.char_indices() {
        let class = classify(character);
        let end = start + character.len_utf8();
        match tokens.last_mut() {
            Some(token) if class == last_class && class != Class::Symbol => {
                token.range.end = end;
                token.text = &text[token.range.clone()];
            }
            _ => tokens.push(Token {
                line,
                range: start..end,
                text: &text[start..end],
            }),
        }
        last_class = class;
    }
    tokens.push(Token {
        line,
        range: text.len()..text.len(),
        text: "\n",
    });
    tokens
}

fn classify(character: char) -> Class {
    if character.is_alphanumeric() || character == '_' {
        Class::Word
    } else if character.is_whitespace() {
        Class::Space
    } else {
        Class::Symbol
    }
}
