use std::sync::OnceLock;

use syntect::parsing::{Scope, ScopeStack};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token {
    Attribute,
    Comment,
    Constant,
    Deleted,
    Emphasis,
    Function,
    Heading,
    Inserted,
    Keyword,
    Link,
    Operator,
    String,
    Tag,
    Type,
    Variable,
}

const KEY: &str = "meta.mapping.key";

const RULES: &[(&str, Option<Token>)] = &[
    ("source", None),
    ("meta.embedded", None),
    ("meta.interpolation", None),
    ("meta.template.expression", None),
    ("comment", Some(Token::Comment)),
    ("markup.quote", Some(Token::Comment)),
    ("string", Some(Token::String)),
    ("markup.raw", Some(Token::String)),
    ("constant", Some(Token::Constant)),
    ("support.constant", Some(Token::Constant)),
    ("variable.other.constant", Some(Token::Constant)),
    ("keyword.other.unit", Some(Token::Constant)),
    ("keyword.name", Some(Token::Tag)),
    ("keyword.operator.word", Some(Token::Keyword)),
    ("keyword.operator.logical.python", Some(Token::Keyword)),
    ("keyword.operator", Some(Token::Operator)),
    ("keyword", Some(Token::Keyword)),
    ("storage", Some(Token::Keyword)),
    ("entity.name.function", Some(Token::Function)),
    ("support.function", Some(Token::Function)),
    ("support.macro", Some(Token::Function)),
    ("variable.function", Some(Token::Function)),
    ("entity.name.section", Some(Token::Heading)),
    ("entity.name.table", Some(Token::Heading)),
    ("entity.section", Some(Token::Heading)),
    ("markup.heading", Some(Token::Heading)),
    ("entity.name.key", Some(Token::Tag)),
    ("entity.name.tag", Some(Token::Tag)),
    ("support.type.property-name", Some(Token::Tag)),
    ("variable.other.env", Some(Token::Tag)),
    ("entity.other.attribute-name", Some(Token::Attribute)),
    ("entity.other.inherited-class", Some(Token::Type)),
    ("entity.name", Some(Token::Type)),
    ("support.class", Some(Token::Type)),
    ("support.type", Some(Token::Type)),
    ("variable", Some(Token::Variable)),
    ("markup.underline.link", Some(Token::Link)),
    ("markup.bold", Some(Token::Emphasis)),
    ("markup.italic", Some(Token::Emphasis)),
    ("markup.inserted", Some(Token::Inserted)),
    ("markup.deleted", Some(Token::Deleted)),
];

struct Rules {
    key: Scope,
    tokens: Vec<(Scope, Option<Token>)>,
}

fn rules() -> &'static Rules {
    static PARSED: OnceLock<Rules> = OnceLock::new();
    PARSED.get_or_init(|| Rules {
        key: parse(KEY),
        tokens: RULES
            .iter()
            .map(|(scope, token)| (parse(scope), *token))
            .collect(),
    })
}

fn parse(scope: &str) -> Scope {
    Scope::new(scope).expect("a scope in the rules is not valid")
}

pub fn find(scopes: &ScopeStack) -> Option<Token> {
    let rules = rules();
    let scopes = scopes.as_slice();
    let token = scopes.iter().rev().find_map(|scope| {
        let mut tokens = rules.tokens.iter();
        tokens.find(|(prefix, _)| prefix.is_prefix_of(*scope))
    });
    let token = token.and_then(|(_, token)| *token);
    let is_key = || scopes.iter().any(|scope| rules.key.is_prefix_of(*scope));
    match token {
        Some(Token::String) if is_key() => Some(Token::Tag),
        token => token,
    }
}
