# 0009: Highlight code with syntect

- Status: Accepted
- Date: 2026-12-22

## Context

Files were shown in a single color. Highlighting should cover as many languages and config files as possible without writing a grammar for each one.

## Decision

Use `syntect` to read code and `two-face` for its grammars. `two-face` packages the grammars of the `bat` command line tool, more than 200 of them, inside the binary.

Tree-sitter is more precise, but each language needs its own dependency and its own color rules. It can be reconsidered when the app edits files.

A new crate, `highlight`, turns a line of text into colored parts. It names what each part is, such as a keyword or a string, and `ui` picks the color in `theme.rs`. It depends on no other crate of ours.

The language is found in this order:

1. The `#!` line, for a file without an extension.
2. The file name or its ending. A list of aliases covers endings that `two-face` does not know.
3. The file name without its last part, so `Dockerfile.dev` and `main.rs.bak` work.
4. The first line.

Highlighting runs in the background, 500 lines at a time. The text is shown first and the colors follow. Opening another file stops the work.

Lines over 10,000 bytes stay in one color, because minified files would take too long.

## Consequences

- A file in an unknown language is shown as plain text.
- Some aliases use the grammar of a similar language, so their colors are approximate.
- `syntect` uses Oniguruma, a regular expression library written in C, so building needs a C compiler.
- Changing a line will require highlighting the lines after it again, once files can be edited.
