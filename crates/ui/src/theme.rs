use gpui::{Rgba, rgb};
use highlight::Token;
use project::Status;

pub fn background() -> Rgba {
    rgb(0x181c26)
}

pub fn sidebar() -> Rgba {
    rgb(0x1f2430)
}

pub fn border() -> Rgba {
    rgb(0x363c4a)
}

pub fn hover() -> Rgba {
    rgb(0x2b3142)
}

pub fn text() -> Rgba {
    rgb(0xd4d4d4)
}

pub fn error() -> Rgba {
    rgb(0xf48771)
}

pub fn status(status: Status) -> Rgba {
    match status {
        Status::Added => rgb(0x8cc98f),
        Status::Modified => rgb(0xe2c08d),
        Status::Conflicted => rgb(0xf07178),
    }
}

pub fn token(token: Token) -> Rgba {
    match token {
        Token::Attribute => rgb(0xffd173),
        Token::Comment => rgb(0x7a8599),
        Token::Constant => rgb(0xdfbfff),
        Token::Deleted => rgb(0xf28779),
        Token::Emphasis => rgb(0xffad66),
        Token::Function => rgb(0xffd173),
        Token::Heading => rgb(0xffd173),
        Token::Inserted => rgb(0x8cc98f),
        Token::Keyword => rgb(0xffad66),
        Token::Link => rgb(0x5ccfe6),
        Token::Operator => rgb(0xf29e74),
        Token::String => rgb(0xd5ff80),
        Token::Tag => rgb(0x5ccfe6),
        Token::Type => rgb(0x73d0ff),
        Token::Variable => rgb(0xcccac2),
    }
}

pub fn line_number() -> Rgba {
    rgb(0x5c6475)
}

pub fn icon() -> Rgba {
    rgb(0x9d9d9d)
}

#[cfg(target_os = "macos")]
pub const CODE_FONT: &str = "Menlo";
#[cfg(target_os = "windows")]
pub const CODE_FONT: &str = "Consolas";
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub const CODE_FONT: &str = "DejaVu Sans Mono";
