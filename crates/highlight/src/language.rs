use std::sync::OnceLock;

use syntect::parsing::{SyntaxReference, SyntaxSet};

const ALIASES: &[(&str, &[&str])] = &[
    ("bash", &["bats", "ksh"]),
    ("cpp", &["cu", "cuh", "h", "ino", "metal"]),
    ("dockerfile", &["containerfile"]),
    ("F#", &["fs"]),
    (
        "gitignore",
        &[
            "dockerignore",
            "eslintignore",
            "helmignore",
            "ignore",
            "npmignore",
            "prettierignore",
            "vercelignore",
        ],
    ),
    ("glsl", &["hlsl"]),
    (
        "html",
        &["astro", "cshtml", "ejs", "hbs", "mustache", "razor"],
    ),
    (
        "ini",
        &["npmrc", "service", "socket", "timer", "xcconfig", "yarnrc"],
    ),
    (
        "json",
        &[
            "babelrc",
            "code-workspace",
            "eslintrc",
            "flake.lock",
            "geojson",
            "json5",
            "jsonc",
            "jsonl",
            "ndjson",
            "prettierrc",
            "swcrc",
            "webmanifest",
        ],
    ),
    ("makefile", &["justfile"]),
    ("md", &["mdc", "mdx"]),
    (
        "py",
        &["meson.build", "meson_options.txt", "star", "tiltfile"],
    ),
    ("rs", &["gleam", "ron"]),
    (
        "xml",
        &[
            "csproj",
            "entitlements",
            "fsproj",
            "plist",
            "props",
            "resx",
            "storyboard",
            "targets",
            "vbproj",
            "vcxproj",
            "xcscheme",
            "xib",
            "xsl",
        ],
    ),
    ("yaml", &["clang-format", "clang-tidy", "clangd", "cff"]),
];

pub fn all() -> &'static SyntaxSet {
    static LANGUAGES: OnceLock<SyntaxSet> = OnceLock::new();
    LANGUAGES.get_or_init(two_face::syntax::extra_newlines)
}

pub fn find(name: &str, first_line: &str) -> Option<&'static SyntaxReference> {
    let is_script = !name.contains('.') && first_line.starts_with("#!");
    let script = is_script.then(|| from_first_line(first_line)).flatten();
    script
        .or_else(|| from_name(name))
        .or_else(|| from_first_line(first_line))
}

fn from_first_line(line: &str) -> Option<&'static SyntaxReference> {
    all().find_syntax_by_first_line(&format!("{line}\n"))
}

fn from_name(name: &str) -> Option<&'static SyntaxReference> {
    let endings = name.match_indices('.').map(|(dot, _)| &name[dot + 1..]);
    let language = std::iter::once(name).chain(endings).find_map(from_ending);
    language.or_else(|| from_name(name_before_suffix(name)?))
}

fn name_before_suffix(name: &str) -> Option<&str> {
    let (start, _) = name.rsplit_once('.')?;
    let is_file_name = start.contains('.') || start.to_lowercase().ends_with("file");
    is_file_name.then_some(start)
}

fn from_ending(ending: &str) -> Option<&'static SyntaxReference> {
    let lowercase = ending.to_lowercase();
    let alias = ALIASES
        .iter()
        .find(|(_, endings)| endings.contains(&lowercase.as_str()));
    match alias {
        Some((language, _)) => all().find_syntax_by_token(language),
        None => all().find_syntax_by_extension(ending),
    }
}
