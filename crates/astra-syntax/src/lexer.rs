//! UTF-8 lexer for the Astra language.
//!
//! The lexer deliberately retains whitespace, newlines, and comments as trivia.
//! String tokens preserve their source spelling; interpolation is parsed later by
//! the parser, where embedded expressions can be tokenized in their own context.

use astra_diagnostics::{Diagnostic, Span};

/// Reserved words in Astra 0.1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Keyword {
    Let,
    Var,
    Const,
    Fn,
    Return,
    If,
    Else,
    Match,
    For,
    In,
    While,
    Break,
    Continue,
    Type,
    Enum,
    Trait,
    Impl,
    Use,
    As,
    Pub,
    Inout,
    Parallel,
    Scope,
    Comptime,
    Defer,
    Fail,
    Catch,
    Test,
    Assert,
    Extern,
    Unsafe,
    Uses,
    True,
    False,
    None,
    And,
    Or,
    Not,
    /// Explicit trait-object type syntax approved in the Phase 0 design.
    Dyn,
}

impl Keyword {
    #[must_use]
    pub fn from_identifier(value: &str) -> Option<Self> {
        Some(match value {
            "let" => Self::Let,
            "var" => Self::Var,
            "const" => Self::Const,
            "fn" => Self::Fn,
            "return" => Self::Return,
            "if" => Self::If,
            "else" => Self::Else,
            "match" => Self::Match,
            "for" => Self::For,
            "in" => Self::In,
            "while" => Self::While,
            "break" => Self::Break,
            "continue" => Self::Continue,
            "type" => Self::Type,
            "enum" => Self::Enum,
            "trait" => Self::Trait,
            "impl" => Self::Impl,
            "use" => Self::Use,
            "as" => Self::As,
            "pub" => Self::Pub,
            "inout" => Self::Inout,
            "parallel" => Self::Parallel,
            "scope" => Self::Scope,
            "comptime" => Self::Comptime,
            "defer" => Self::Defer,
            "fail" => Self::Fail,
            "catch" => Self::Catch,
            "test" => Self::Test,
            "assert" => Self::Assert,
            "extern" => Self::Extern,
            "unsafe" => Self::Unsafe,
            "uses" => Self::Uses,
            "true" => Self::True,
            "false" => Self::False,
            "none" => Self::None,
            "and" => Self::And,
            "or" => Self::Or,
            "not" => Self::Not,
            "dyn" => Self::Dyn,
            _ => return None,
        })
    }
}

/// Punctuation and operators. Multi-character variants are lexed longest-first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Punct {
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Comma,
    Colon,
    Dot,
    DotDot,
    DotDotEq,
    Arrow,
    FatArrow,
    Plus,
    PlusEq,
    Minus,
    MinusEq,
    Star,
    StarEq,
    Slash,
    SlashSlash,
    SlashEq,
    SlashSlashEq,
    Percent,
    PercentEq,
    Eq,
    EqEq,
    Bang,
    BangEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    Ampersand,
    Pipe,
    PipeForward,
    Question,
}

/// Non-semantic source material retained for formatting and parser decisions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TriviaKind {
    Whitespace,
    Newline,
    LineComment,
    DocumentationComment,
}

/// The source form of a string literal. The token preserves the raw source text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StringKind {
    Quoted,
    Raw,
    Multiline,
}

/// One lexical token, with a half-open UTF-8 byte span into the source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

impl Token {
    /// Returns the original UTF-8 source spelling for this token.
    #[must_use]
    pub fn text<'a>(&self, source: &'a str) -> &'a str {
        source
            .get(self.span.start..self.span.end)
            .unwrap_or_default()
    }
}

/// Lexical token kinds. Literal payloads retain the original spelling so the
/// parser and later semantic stages can apply type-specific interpretation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TokenKind {
    Identifier(String),
    IntegerLiteral(String),
    FloatLiteral(String),
    StringLiteral {
        kind: StringKind,
        lexeme: String,
    },
    Keyword(Keyword),
    Punct(Punct),
    Trivia(TriviaKind),
    /// An invalid source fragment is retained so parser recovery has a span.
    Invalid(String),
    Eof,
}

/// Output of one complete lexing pass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LexResult {
    pub tokens: Vec<Token>,
    pub diagnostics: Vec<Diagnostic>,
}

/// Stateful lexer. It never indexes a UTF-8 string at a non-character boundary.
pub struct Lexer<'source> {
    source: &'source str,
    cursor: usize,
    tokens: Vec<Token>,
    diagnostics: Vec<Diagnostic>,
}

impl<'source> Lexer<'source> {
    #[must_use]
    pub fn new(source: &'source str) -> Self {
        Self {
            source,
            cursor: 0,
            tokens: Vec::new(),
            diagnostics: Vec::new(),
        }
    }

    /// Tokenizes the complete source and appends one EOF token.
    #[must_use]
    pub fn tokenize(mut self) -> LexResult {
        while self.cursor < self.source.len() {
            let Some(ch) = self.peek_char() else {
                break;
            };

            if ch == '\n' || ch == '\r' {
                self.scan_newline();
            } else if ch.is_whitespace() {
                self.scan_whitespace();
            } else if ch == '#' {
                self.scan_comment();
            } else if ch == 'r' && self.peek_next_char() == Some('"') {
                self.scan_raw_string();
            } else if ch == '"' {
                self.scan_string();
            } else if ch.is_ascii_digit() {
                self.scan_number();
            } else if is_identifier_start(ch) {
                self.scan_identifier();
            } else if !self.scan_punctuation() {
                self.scan_unexpected_character();
            }
        }

        self.tokens.push(Token {
            kind: TokenKind::Eof,
            span: Span::empty(self.source.len()),
        });

        LexResult {
            tokens: self.tokens,
            diagnostics: self.diagnostics,
        }
    }

    fn scan_identifier(&mut self) {
        let start = self.cursor;
        let _ = self.bump_char();
        while self.peek_char().is_some_and(is_identifier_continue) {
            let _ = self.bump_char();
        }
        let text = &self.source[start..self.cursor];
        let kind = Keyword::from_identifier(text).map_or_else(
            || TokenKind::Identifier(text.to_owned()),
            TokenKind::Keyword,
        );
        self.push(kind, start, self.cursor);
    }

    fn scan_whitespace(&mut self) {
        let start = self.cursor;
        while self
            .peek_char()
            .is_some_and(|ch| ch.is_whitespace() && ch != '\n' && ch != '\r')
        {
            let _ = self.bump_char();
        }
        self.push(
            TokenKind::Trivia(TriviaKind::Whitespace),
            start,
            self.cursor,
        );
    }

    fn scan_newline(&mut self) {
        let start = self.cursor;
        if self.peek_char() == Some('\r') {
            let _ = self.bump_char();
            if self.peek_char() == Some('\n') {
                let _ = self.bump_char();
            }
        } else {
            let _ = self.bump_char();
        }
        self.push(TokenKind::Trivia(TriviaKind::Newline), start, self.cursor);
    }

    fn scan_comment(&mut self) {
        let start = self.cursor;
        let _ = self.bump_char(); // #
        let is_doc = self.peek_char() == Some('#');
        if is_doc {
            let _ = self.bump_char();
        }
        while self.peek_char().is_some_and(|ch| ch != '\n' && ch != '\r') {
            let _ = self.bump_char();
        }
        let kind = if is_doc {
            TriviaKind::DocumentationComment
        } else {
            TriviaKind::LineComment
        };
        self.push(TokenKind::Trivia(kind), start, self.cursor);
    }

    fn scan_number(&mut self) {
        let start = self.cursor;
        if self.starts_with("0x") || self.starts_with("0X") {
            self.cursor += 2;
            self.scan_based_digits(16, start);
            return;
        }
        if self.starts_with("0b") || self.starts_with("0B") {
            self.cursor += 2;
            self.scan_based_digits(2, start);
            return;
        }

        self.scan_decimal_digits();
        let mut is_float = false;
        if self.peek_char() == Some('.')
            && self.peek_next_char().is_some_and(|ch| ch.is_ascii_digit())
        {
            is_float = true;
            let _ = self.bump_char();
            self.scan_decimal_digits();
        }

        // Astra 0.1 has no numeric suffix or exponent syntax. Consume an
        // adjacent identifier-like suffix as one malformed literal.
        if self
            .peek_char()
            .is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '_')
        {
            while self
                .peek_char()
                .is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '_')
            {
                let _ = self.bump_char();
            }
            self.invalid_number(start);
            return;
        }

        let lexeme = self.source[start..self.cursor].to_owned();
        let valid = if is_float {
            let Some((whole, fraction)) = lexeme.split_once('.') else {
                self.invalid_number(start);
                return;
            };
            valid_digit_separators(whole, 10) && valid_digit_separators(fraction, 10)
        } else {
            valid_digit_separators(&lexeme, 10)
        };
        if !valid {
            self.invalid_number(start);
        } else if is_float {
            self.push(TokenKind::FloatLiteral(lexeme), start, self.cursor);
        } else {
            self.push(TokenKind::IntegerLiteral(lexeme), start, self.cursor);
        }
    }

    fn scan_based_digits(&mut self, radix: u32, start: usize) {
        let digits_start = self.cursor;
        while self
            .peek_char()
            .is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '_')
        {
            let _ = self.bump_char();
        }
        let lexeme = self.source[start..self.cursor].to_owned();
        let digits = &self.source[digits_start..self.cursor];
        let has_digit = digits.chars().any(|ch| ch != '_');
        let valid_digits = digits
            .chars()
            .all(|ch| ch == '_' || ch.to_digit(radix).is_some());
        if !has_digit || !valid_digits || !valid_digit_separators(digits, radix) {
            self.invalid_number(start);
        } else {
            self.push(TokenKind::IntegerLiteral(lexeme), start, self.cursor);
        }
    }

    fn scan_decimal_digits(&mut self) {
        while self
            .peek_char()
            .is_some_and(|ch| ch.is_ascii_digit() || ch == '_')
        {
            let _ = self.bump_char();
        }
    }

    fn scan_string(&mut self) {
        let start = self.cursor;
        if self.starts_with("\"\"\"") {
            self.scan_multiline_string(start);
            return;
        }

        let _ = self.bump_char(); // opening quote
        let mut terminated = false;
        while let Some(ch) = self.peek_char() {
            match ch {
                '"' => {
                    let _ = self.bump_char();
                    terminated = true;
                    break;
                }
                '\n' | '\r' => break,
                '\\' => {
                    let _ = self.bump_char();
                    if self
                        .peek_char()
                        .is_some_and(|next| next != '\n' && next != '\r')
                    {
                        let _ = self.bump_char();
                    }
                }
                _ => {
                    let _ = self.bump_char();
                }
            }
        }
        self.finish_string(start, StringKind::Quoted, terminated);
    }

    fn scan_raw_string(&mut self) {
        let start = self.cursor;
        let _ = self.bump_char(); // r
        let _ = self.bump_char(); // opening quote
        let mut terminated = false;
        while let Some(ch) = self.peek_char() {
            match ch {
                '"' => {
                    let _ = self.bump_char();
                    terminated = true;
                    break;
                }
                '\n' | '\r' => break,
                _ => {
                    let _ = self.bump_char();
                }
            }
        }
        self.finish_string(start, StringKind::Raw, terminated);
    }

    fn scan_multiline_string(&mut self, start: usize) {
        self.cursor += 3;
        let mut terminated = false;
        while self.cursor < self.source.len() {
            if self.starts_with("\"\"\"") {
                self.cursor += 3;
                terminated = true;
                break;
            }
            let _ = self.bump_char();
        }
        self.finish_string(start, StringKind::Multiline, terminated);
    }

    fn finish_string(&mut self, start: usize, kind: StringKind, terminated: bool) {
        if !terminated {
            let span = Span::new(start, self.cursor);
            self.diagnostics.push(
                Diagnostic::error("E0002", "unterminated string literal", span)
                    .with_help("close the string with its matching quote delimiter"),
            );
            self.push(
                TokenKind::Invalid(self.source[start..self.cursor].to_owned()),
                start,
                self.cursor,
            );
            return;
        }
        self.push(
            TokenKind::StringLiteral {
                kind,
                lexeme: self.source[start..self.cursor].to_owned(),
            },
            start,
            self.cursor,
        );
    }

    fn scan_punctuation(&mut self) -> bool {
        let start = self.cursor;
        let candidates: &[(&str, Punct)] = &[
            ("//=", Punct::SlashSlashEq),
            ("..=", Punct::DotDotEq),
            ("=>", Punct::FatArrow),
            ("->", Punct::Arrow),
            ("//", Punct::SlashSlash),
            ("..", Punct::DotDot),
            ("+=", Punct::PlusEq),
            ("-=", Punct::MinusEq),
            ("*=", Punct::StarEq),
            ("/=", Punct::SlashEq),
            ("%=", Punct::PercentEq),
            ("==", Punct::EqEq),
            ("!=", Punct::BangEq),
            ("<=", Punct::LtEq),
            (">=", Punct::GtEq),
            ("|>", Punct::PipeForward),
            ("(", Punct::LParen),
            (")", Punct::RParen),
            ("{", Punct::LBrace),
            ("}", Punct::RBrace),
            ("[", Punct::LBracket),
            ("]", Punct::RBracket),
            (",", Punct::Comma),
            (":", Punct::Colon),
            (".", Punct::Dot),
            ("+", Punct::Plus),
            ("-", Punct::Minus),
            ("*", Punct::Star),
            ("/", Punct::Slash),
            ("%", Punct::Percent),
            ("=", Punct::Eq),
            ("!", Punct::Bang),
            ("<", Punct::Lt),
            (">", Punct::Gt),
            ("&", Punct::Ampersand),
            ("|", Punct::Pipe),
            ("?", Punct::Question),
        ];

        for (spelling, punct) in candidates {
            if self.starts_with(spelling) {
                self.cursor += spelling.len();
                self.push(TokenKind::Punct(*punct), start, self.cursor);
                return true;
            }
        }
        false
    }

    fn scan_unexpected_character(&mut self) {
        let start = self.cursor;
        let ch = self.bump_char().unwrap_or('\0');
        let span = Span::new(start, self.cursor);
        self.diagnostics.push(
            Diagnostic::error("E0001", format!("unexpected character `{ch}`"), span)
                .with_help("remove the character or replace it with valid Astra syntax"),
        );
        self.push(TokenKind::Invalid(ch.to_string()), start, self.cursor);
    }

    fn invalid_number(&mut self, start: usize) {
        let span = Span::new(start, self.cursor);
        self.diagnostics.push(
            Diagnostic::error("E0003", "invalid numeric literal", span)
                .with_help("use decimal, 0x hexadecimal, or 0b binary notation; underscores must separate digits"),
        );
        self.push(
            TokenKind::Invalid(self.source[start..self.cursor].to_owned()),
            start,
            self.cursor,
        );
    }

    fn push(&mut self, kind: TokenKind, start: usize, end: usize) {
        self.tokens.push(Token {
            kind,
            span: Span::new(start, end),
        });
    }

    fn starts_with(&self, value: &str) -> bool {
        self.source[self.cursor..].starts_with(value)
    }

    fn peek_char(&self) -> Option<char> {
        self.source.get(self.cursor..)?.chars().next()
    }

    fn peek_next_char(&self) -> Option<char> {
        let mut chars = self.source.get(self.cursor..)?.chars();
        chars.next()?;
        chars.next()
    }

    fn bump_char(&mut self) -> Option<char> {
        let ch = self.peek_char()?;
        self.cursor += ch.len_utf8();
        Some(ch)
    }
}

/// Lexes one UTF-8 source string.
#[must_use]
pub fn lex(source: &str) -> LexResult {
    Lexer::new(source).tokenize()
}

fn is_identifier_start(ch: char) -> bool {
    ch == '_' || ch.is_ascii_alphabetic()
}

fn is_identifier_continue(ch: char) -> bool {
    ch == '_' || ch.is_ascii_alphanumeric()
}

fn valid_digit_separators(value: &str, radix: u32) -> bool {
    let chars: Vec<char> = value.chars().collect();
    if chars.is_empty() || chars.first() == Some(&'_') || chars.last() == Some(&'_') {
        return false;
    }
    let mut previous_was_separator = false;
    for ch in chars {
        if ch == '_' {
            if previous_was_separator {
                return false;
            }
            previous_was_separator = true;
        } else if ch.to_digit(radix).is_some() {
            previous_was_separator = false;
        } else {
            return false;
        }
    }
    !previous_was_separator
}

#[cfg(test)]
mod tests {
    use super::*;

    fn significant(source: &str) -> Vec<TokenKind> {
        lex(source)
            .tokens
            .into_iter()
            .filter(|token| !matches!(&token.kind, TokenKind::Trivia(_)))
            .map(|token| token.kind)
            .collect()
    }

    #[test]
    fn recognizes_all_reserved_words() {
        let words = "let var const fn return if else match for in while break continue type enum trait impl use as pub inout parallel scope comptime defer fail catch test assert extern unsafe uses true false none and or not dyn";
        let result = significant(words);
        assert_eq!(result.len(), 40);
        assert!(
            result[..result.len() - 1]
                .iter()
                .all(|kind| matches!(kind, TokenKind::Keyword(_)))
        );
        assert!(matches!(result.last(), Some(TokenKind::Eof)));
    }

    #[test]
    fn keeps_non_keywords_as_identifiers() {
        let result = significant("hello_world Point MAX_VALUE _private value2");
        assert_eq!(
            result,
            vec![
                TokenKind::Identifier("hello_world".into()),
                TokenKind::Identifier("Point".into()),
                TokenKind::Identifier("MAX_VALUE".into()),
                TokenKind::Identifier("_private".into()),
                TokenKind::Identifier("value2".into()),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn recognizes_integer_bases_and_floats() {
        let result = significant("42 1_000_000 0xff 0b1010 3.14 12_345.67");
        assert_eq!(
            result,
            vec![
                TokenKind::IntegerLiteral("42".into()),
                TokenKind::IntegerLiteral("1_000_000".into()),
                TokenKind::IntegerLiteral("0xff".into()),
                TokenKind::IntegerLiteral("0b1010".into()),
                TokenKind::FloatLiteral("3.14".into()),
                TokenKind::FloatLiteral("12_345.67".into()),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn range_dots_are_not_consumed_as_float_decimal_points() {
        assert_eq!(
            significant("0..10 0..=10"),
            vec![
                TokenKind::IntegerLiteral("0".into()),
                TokenKind::Punct(Punct::DotDot),
                TokenKind::IntegerLiteral("10".into()),
                TokenKind::IntegerLiteral("0".into()),
                TokenKind::Punct(Punct::DotDotEq),
                TokenKind::IntegerLiteral("10".into()),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn rejects_malformed_numeric_literals() {
        for malformed in [
            "_1", // identifier by design, not a malformed number
            "1_", "1__2", "1_.2", "1.2_", "1__2.0", "0x", "0x_G", "0xFG", "0b", "0b_1", "0b102",
            "123abc", "1e3",
        ]
        .into_iter()
        .filter(|value| *value != "_1")
        {
            let result = lex(malformed);
            assert_eq!(result.diagnostics.len(), 1, "{malformed}");
            assert_eq!(result.diagnostics[0].code, "E0003", "{malformed}");
            assert!(matches!(&result.tokens[0].kind, TokenKind::Invalid(_)));
        }
    }

    #[test]
    fn distinguishes_string_forms_and_preserves_spelling() {
        let result = significant("\"Hi {name}\" r\"raw\\text\" \"\"\"multi\nline\"\"\"");
        assert_eq!(
            result,
            vec![
                TokenKind::StringLiteral {
                    kind: StringKind::Quoted,
                    lexeme: "\"Hi {name}\"".into(),
                },
                TokenKind::StringLiteral {
                    kind: StringKind::Raw,
                    lexeme: "r\"raw\\text\"".into(),
                },
                TokenKind::StringLiteral {
                    kind: StringKind::Multiline,
                    lexeme: "\"\"\"multi\nline\"\"\"".into(),
                },
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn reports_unterminated_regular_raw_and_multiline_strings() {
        for source in ["\"open", "r\"open", "\"line\nnext", "\"\"\"open"] {
            let result = lex(source);
            assert_eq!(result.diagnostics.len(), 1, "{source:?}");
            assert_eq!(result.diagnostics[0].code, "E0002");
            assert!(matches!(&result.tokens[0].kind, TokenKind::Invalid(_)));
        }
    }

    #[test]
    fn retains_whitespace_newlines_and_both_comment_kinds() {
        let result = lex("  # comment\n## docs\r\nlet x = 1");
        let trivia: Vec<TriviaKind> = result
            .tokens
            .iter()
            .filter_map(|token| match &token.kind {
                TokenKind::Trivia(kind) => Some(*kind),
                _ => None,
            })
            .collect();
        assert_eq!(
            trivia,
            vec![
                TriviaKind::Whitespace,
                TriviaKind::LineComment,
                TriviaKind::Newline,
                TriviaKind::DocumentationComment,
                TriviaKind::Newline,
                TriviaKind::Whitespace,
                TriviaKind::Whitespace,
                TriviaKind::Whitespace,
            ]
        );
    }

    #[test]
    fn uses_longest_match_for_operators() {
        let result = significant(
            "//= ..= => -> // .. += -= *= /= %= == != <= >= |> + - * / % = ! < > & | ?",
        );
        assert_eq!(
            result,
            vec![
                TokenKind::Punct(Punct::SlashSlashEq),
                TokenKind::Punct(Punct::DotDotEq),
                TokenKind::Punct(Punct::FatArrow),
                TokenKind::Punct(Punct::Arrow),
                TokenKind::Punct(Punct::SlashSlash),
                TokenKind::Punct(Punct::DotDot),
                TokenKind::Punct(Punct::PlusEq),
                TokenKind::Punct(Punct::MinusEq),
                TokenKind::Punct(Punct::StarEq),
                TokenKind::Punct(Punct::SlashEq),
                TokenKind::Punct(Punct::PercentEq),
                TokenKind::Punct(Punct::EqEq),
                TokenKind::Punct(Punct::BangEq),
                TokenKind::Punct(Punct::LtEq),
                TokenKind::Punct(Punct::GtEq),
                TokenKind::Punct(Punct::PipeForward),
                TokenKind::Punct(Punct::Plus),
                TokenKind::Punct(Punct::Minus),
                TokenKind::Punct(Punct::Star),
                TokenKind::Punct(Punct::Slash),
                TokenKind::Punct(Punct::Percent),
                TokenKind::Punct(Punct::Eq),
                TokenKind::Punct(Punct::Bang),
                TokenKind::Punct(Punct::Lt),
                TokenKind::Punct(Punct::Gt),
                TokenKind::Punct(Punct::Ampersand),
                TokenKind::Punct(Punct::Pipe),
                TokenKind::Punct(Punct::Question),
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn reports_unexpected_unicode_character_with_valid_byte_span() {
        let result = lex("let λ = 2");
        assert_eq!(result.diagnostics.len(), 1);
        assert_eq!(result.diagnostics[0].code, "E0001");
        let invalid = result
            .tokens
            .iter()
            .find(|token| matches!(&token.kind, TokenKind::Invalid(_)))
            .expect("invalid token should be retained");
        assert_eq!(invalid.text("let λ = 2"), "λ");
        assert_eq!(invalid.span.len(), "λ".len());
    }

    #[test]
    fn every_token_span_is_a_valid_utf8_boundary() {
        let source = "let café = \"λ\" # note\n0xFF |> f";
        let result = lex(source);
        for token in result.tokens {
            assert!(source.is_char_boundary(token.span.start));
            assert!(source.is_char_boundary(token.span.end));
            assert!(token.span.start <= token.span.end);
            assert!(token.span.end <= source.len());
        }
    }

    #[test]
    fn handles_fifty_invalid_characters_without_panicking() {
        let source = "@".repeat(50);
        let result = lex(&source);
        assert_eq!(result.diagnostics.len(), 50);
        assert!(
            result
                .diagnostics
                .iter()
                .all(|diagnostic| diagnostic.code == "E0001")
        );
        assert_eq!(result.tokens.len(), 51); // invalid tokens plus EOF
    }

    #[test]
    fn empty_input_has_only_eof() {
        let result = lex("");
        assert!(result.diagnostics.is_empty());
        assert_eq!(result.tokens.len(), 1);
        assert_eq!(result.tokens[0].kind, TokenKind::Eof);
    }

    #[test]
    fn repeated_lexing_is_deterministic() {
        let source = "fn greet(name: Str) -> Str { \"Hi {name}\" }";
        assert_eq!(lex(source), lex(source));
    }
}
