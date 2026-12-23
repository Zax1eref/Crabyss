//! A small, forgiving Rust lexer. It drives the syntax colours in the editor
//! and the "you must use X / do not use Y" rules of a stage.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Space,
    Comment,
    Str,
    Char,
    Lifetime,
    Number,
    Keyword,
    Type,
    Macro,
    Func,
    Ident,
    Punct,
}

#[derive(Clone, Copy, Debug)]
pub struct Token<'a> {
    pub kind: Kind,
    pub text: &'a str,
}

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use",
    "where", "while",
];

const PRIMITIVES: &[&str] = &[
    "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize", "f32",
    "f64", "bool", "char", "str",
];

fn is_ident_start(c: char) -> bool {
    c == '_' || c.is_alphabetic()
}

fn is_ident(c: char) -> bool {
    c == '_' || c.is_alphanumeric()
}

/// Splits source into tokens. Joining every token's text gives the source back.
pub fn lex(src: &str) -> Vec<Token<'_>> {
    let mut out = Vec::new();
    let mut rest = src;
    while let Some(c) = rest.chars().next() {
        let (kind, len) = next_token(rest, c);
        out.push(Token {
            kind,
            text: &rest[..len],
        });
        rest = &rest[len..];
    }
    out
}

fn take_while(s: &str, f: impl Fn(char) -> bool) -> usize {
    s.char_indices()
        .find(|(_, c)| !f(*c))
        .map_or(s.len(), |(i, _)| i)
}

fn next_token(s: &str, c: char) -> (Kind, usize) {
    if c.is_whitespace() {
        return (Kind::Space, take_while(s, char::is_whitespace));
    }
    if s.starts_with("//") {
        return (Kind::Comment, s.find('\n').unwrap_or(s.len()));
    }
    if s.starts_with("/*") {
        return (Kind::Comment, block_comment(s));
    }
    if let Some(len) = raw_string(s) {
        return (Kind::Str, len);
    }
    if c == '"' {
        return (Kind::Str, quoted(s, 0, '"'));
    }
    if s.starts_with("b\"") {
        return (Kind::Str, quoted(s, 1, '"'));
    }
    if c == '\'' {
        return char_or_lifetime(s);
    }
    if c.is_ascii_digit() {
        return (Kind::Number, number(s));
    }
    if is_ident_start(c) {
        let len = take_while(s, is_ident);
        let word = &s[..len];
        let after = &s[len..];
        let kind = if KEYWORDS.contains(&word) {
            Kind::Keyword
        } else if PRIMITIVES.contains(&word) || (c.is_uppercase() && word.chars().any(char::is_lowercase)) || word == "T" {
            Kind::Type
        } else if after.starts_with('!') && !after.starts_with("!=") {
            Kind::Macro
        } else if after.starts_with('(') || after.starts_with("::<") {
            Kind::Func
        } else {
            Kind::Ident
        };
        return (kind, len);
    }
    (Kind::Punct, c.len_utf8())
}

fn block_comment(s: &str) -> usize {
    let mut depth = 0;
    let mut i = 0;
    while i < s.len() {
        if s[i..].starts_with("/*") {
            depth += 1;
            i += 2;
        } else if s[i..].starts_with("*/") {
            depth -= 1;
            i += 2;
            if depth == 0 {
                return i;
            }
        } else {
            i += s[i..].chars().next().map_or(1, char::len_utf8);
        }
    }
    s.len()
}

fn raw_string(s: &str) -> Option<usize> {
    let body = s.strip_prefix('r')?;
    let hashes = take_while(body, |c| c == '#');
    if !body[hashes..].starts_with('"') {
        return None;
    }
    let close = format!("\"{}", "#".repeat(hashes));
    let start = 1 + hashes + 1;
    Some(s[start..].find(&close).map_or(s.len(), |i| start + i + close.len()))
}

fn quoted(s: &str, skip: usize, quote: char) -> usize {
    let mut escaped = false;
    for (i, c) in s.char_indices().skip(skip + 1) {
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == quote {
            return i + 1;
        }
    }
    s.len()
}

fn char_or_lifetime(s: &str) -> (Kind, usize) {
    let mut chars = s.char_indices().skip(1);
    match chars.next() {
        Some((_, '\\')) => {
            let line = &s[..s.find('\n').unwrap_or(s.len())];
            (Kind::Char, quoted(line, 0, '\''))
        }
        Some((_, c)) => {
            if let Some((i, '\'')) = chars.next() {
                return (Kind::Char, i + 1);
            }
            if is_ident_start(c) {
                (Kind::Lifetime, 1 + take_while(&s[1..], is_ident))
            } else {
                (Kind::Punct, 1)
            }
        }
        None => (Kind::Punct, 1),
    }
}

fn number(s: &str) -> usize {
    let mut len = take_while(s, |c| c.is_ascii_alphanumeric() || c == '_');
    // "1.5" is one number, but "1..5" and "1.max(2)" are not.
    let after = &s[len..];
    if after.starts_with('.') && after[1..].starts_with(|c: char| c.is_ascii_digit()) {
        len += 1 + take_while(&after[1..], |c| c.is_ascii_alphanumeric() || c == '_');
    }
    len
}

/// The tokens that matter to the compiler: no spaces, no comments.
pub fn significant(src: &str) -> Vec<&str> {
    lex(src)
        .into_iter()
        .filter(|t| !matches!(t.kind, Kind::Space | Kind::Comment))
        .map(|t| t.text)
        .collect()
}

/// Does `src` contain the code `pattern`, whatever the spacing?
/// A pattern that starts with `~` is plain text, for looking inside strings.
pub fn contains_code(src: &str, pattern: &str) -> bool {
    if let Some(text) = pattern.strip_prefix('~') {
        return lex(src).iter().any(|t| t.kind == Kind::Str && t.text.contains(text));
    }
    let hay = significant(src);
    let needle = significant(pattern);
    !needle.is_empty() && hay.windows(needle.len()).any(|w| w == needle)
}

pub fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Source as HTML with one `<i class="t-…">` per coloured token.
pub fn highlight(src: &str) -> String {
    let mut html = String::with_capacity(src.len() * 2);
    for t in lex(src) {
        let class = match t.kind {
            Kind::Comment => "t-com",
            Kind::Str | Kind::Char => "t-str",
            Kind::Lifetime => "t-life",
            Kind::Number => "t-num",
            Kind::Keyword => "t-key",
            Kind::Type => "t-type",
            Kind::Macro => "t-mac",
            Kind::Func => "t-fn",
            Kind::Space | Kind::Ident | Kind::Punct => "",
        };
        if class.is_empty() {
            html.push_str(&escape_html(t.text));
        } else {
            html.push_str(&format!("<i class=\"{class}\">{}</i>", escape_html(t.text)));
        }
    }
    html
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        let src = "fn f<'a>(x: &'a str) -> char { /* ก /* b */ */ let r = r#\"a\"b\"#; '\\'' } // จบ\n1..5 2.5f64 'ก' b\"x\"";
        let joined: String = lex(src).iter().map(|t| t.text).collect();
        assert_eq!(joined, src);
        assert!(lex(src).iter().any(|t| t.kind == Kind::Lifetime && t.text == "'a"));
        assert!(lex(src).iter().any(|t| t.kind == Kind::Char && t.text == "'ก'"));
    }

    #[test]
    fn matches_code_not_comments() {
        assert!(contains_code("let   mut x = 1;", "let mut"));
        assert!(contains_code("v.iter().map(f)", ".map("));
        assert!(!contains_code("// let mut x\nlet x = \"let mut\";", "let mut"));
        assert!(!contains_code("format(1)", "for"));
    }
}
