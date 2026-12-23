use super::*;

fn highlight(name: &str, text: &str) -> Vec<(String, Token)> {
    let first_line = text.lines().next().unwrap_or_default();
    let Some(mut highlighter) = Highlighter::new(Path::new(name), first_line) else {
        return Vec::new();
    };
    text.lines()
        .flat_map(|line| {
            let spans = highlighter.highlight(line).into_iter();
            spans.map(|(range, token)| (line[range].to_owned(), token))
        })
        .collect()
}

#[test]
fn finds_the_language_and_its_tokens() {
    let cases = [
        ("main.rs", "fn", Token::Keyword),
        ("MAIN.RS", "fn", Token::Keyword),
        ("a.py", "def f(): pass", Token::Keyword),
        ("a.ts", "interface A {}", Token::Keyword),
        ("a.h", "class A {};", Token::Keyword),
        ("a.fs", "let x = 1", Token::Keyword),
        ("a.go", "package main", Token::Keyword),
        ("a.sql", "SELECT 1", Token::Keyword),
        ("a.rs.bak", "fn", Token::Keyword),
        ("Dockerfile", "FROM x", Token::Keyword),
        ("Dockerfile.dev", "FROM x", Token::Keyword),
        ("Containerfile", "FROM x", Token::Keyword),
        ("a.json", "{\"k\": 1}", Token::Tag),
        ("tsconfig.jsonc", "{\"k\": 1}", Token::Tag),
        (".prettierrc", "{\"k\": 1}", Token::Tag),
        ("a.toml", "k = 1", Token::Tag),
        ("a.yml", "k: 1", Token::Tag),
        ("a.ini", "k=1", Token::Tag),
        (".env.anything", "K=1", Token::Tag),
        ("a.csproj", "<a/>", Token::Tag),
        ("a.css", "a {}", Token::Tag),
        (".dockerignore", "# c", Token::Comment),
        ("CMakeLists.txt", "# c", Token::Comment),
        ("a.md", "# T", Token::Heading),
        ("a.diff", "+a", Token::Inserted),
        ("build", "#!/bin/sh\nif", Token::Keyword),
        ("a.py", "#!/bin/sh\ndef f(): pass", Token::Keyword),
        ("unknown", "<?xml version=\"1.0\"?>", Token::Tag),
    ];
    for (name, text, expected) in cases {
        let spans = highlight(name, text);
        let has_token = spans.iter().any(|(_, token)| *token == expected);
        assert!(has_token, "{name} gave {spans:?}");
    }
    for name in ["notes.txt", "LICENSE", "c.unknown", ".."] {
        assert_eq!(highlight(name, "if x = 1"), [], "{name}");
    }
}

#[test]
fn follows_code_across_lines() {
    let text = "/* é\nfn */ let a = \"é\\n\";\n// end";
    let span = |text: &str, token| (text.to_owned(), token);
    assert_eq!(
        highlight("a.rs", text),
        [
            span("/* é", Token::Comment),
            span("fn */", Token::Comment),
            span("let", Token::Keyword),
            span("=", Token::Operator),
            span("\"é", Token::String),
            span("\\n", Token::Constant),
            span("\"", Token::String),
            span("// end", Token::Comment),
        ]
    );

    let embedded = highlight("a.md", "```rust\nlet a;\n```");
    assert!(embedded.contains(&span("let", Token::Keyword)));
    assert!(!embedded.iter().any(|(text, _)| text.contains(" a")));

    let comment = |length| format!("//{}", "a".repeat(length - 2));
    assert_eq!(highlight("a.rs", &comment(MAX_LINE_LENGTH)).len(), 1);
    assert_eq!(highlight("a.rs", &comment(MAX_LINE_LENGTH + 1)), []);
}
