//! Canonical token-aware formatting for Astra source.
use crate::lexer::{Punct, TokenKind, TriviaKind, lex};

/// Formats Astra source using stable indentation and token spacing.
/// Comments and literal spellings are retained exactly.
#[must_use]
pub fn format_source(source: &str) -> String {
    let tokens = lex(source).tokens;
    let mut output = String::new();
    let mut indent = 0usize;
    let mut paren_depth = 0usize;
    let mut bracket_depth = 0usize;
    let mut previous: Option<TokenKind> = None;

    for (index, token) in tokens.iter().enumerate() {
        let text = token.text(source);
        match &token.kind {
            TokenKind::Eof => break,
            TokenKind::Trivia(TriviaKind::Whitespace) => {}
            TokenKind::Trivia(TriviaKind::Newline) => {
                if paren_depth == 0 && bracket_depth == 0 {
                    newline(&mut output);
                }
            }
            TokenKind::Trivia(TriviaKind::LineComment | TriviaKind::DocumentationComment) => {
                if !at_line_start(&output) && !output.ends_with(' ') {
                    output.push(' ');
                }
                output.push_str(text);
                newline(&mut output);
            }
            TokenKind::Punct(Punct::LBrace) => {
                if !at_line_start(&output) && !output.ends_with(' ') {
                    output.push(' ');
                }
                output.push('{');
                indent += 1;
                newline(&mut output);
            }
            TokenKind::Punct(Punct::RBrace) => {
                newline(&mut output);
                indent = indent.saturating_sub(1);
                write_indent(&mut output, indent);
                output.push('}');
                if !next_is_else(&tokens, index) {
                    newline(&mut output);
                }
            }
            TokenKind::Punct(Punct::LParen) => {
                if matches!(
                    previous.as_ref(),
                    Some(TokenKind::Keyword(
                        crate::lexer::Keyword::If
                            | crate::lexer::Keyword::While
                            | crate::lexer::Keyword::Match
                    ))
                ) {
                    space(&mut output);
                }
                output.push('(');
                paren_depth += 1;
            }
            TokenKind::Punct(Punct::RParen) => {
                trim_spaces(&mut output);
                output.push(')');
                paren_depth = paren_depth.saturating_sub(1);
            }
            TokenKind::Punct(Punct::LBracket) => {
                if matches!(
                    previous.as_ref(),
                    Some(TokenKind::Keyword(
                        crate::lexer::Keyword::Return | crate::lexer::Keyword::Fail
                    ))
                ) {
                    space(&mut output);
                }
                output.push('[');
                bracket_depth += 1;
            }
            TokenKind::Punct(Punct::RBracket) => {
                trim_spaces(&mut output);
                output.push(']');
                bracket_depth = bracket_depth.saturating_sub(1);
            }
            TokenKind::Punct(Punct::Comma) => {
                trim_spaces(&mut output);
                output.push(',');
                space(&mut output);
            }
            TokenKind::Punct(Punct::Colon) => {
                trim_spaces(&mut output);
                output.push(':');
                space(&mut output);
            }
            TokenKind::Punct(Punct::Dot) => {
                trim_spaces(&mut output);
                output.push('.');
            }
            TokenKind::Punct(Punct::Question | Punct::Bang) => {
                trim_spaces(&mut output);
                output.push_str(text);
            }
            TokenKind::Punct(punct) if is_operator(*punct) => {
                trim_spaces(&mut output);
                space(&mut output);
                output.push_str(text);
                space(&mut output);
            }
            _ => {
                if needs_word_space(previous.as_ref(), &output) {
                    space(&mut output);
                }
                if at_line_start(&output) {
                    write_indent(&mut output, indent);
                }
                output.push_str(text);
            }
        }
        if !matches!(token.kind, TokenKind::Trivia(_)) {
            previous = Some(token.kind.clone());
        }
    }

    trim_spaces(&mut output);
    while output.ends_with('\n') {
        output.pop();
    }
    if !output.is_empty() {
        output.push('\n');
    }
    output
}

fn is_operator(punct: Punct) -> bool {
    matches!(
        punct,
        Punct::DotDot
            | Punct::DotDotEq
            | Punct::Arrow
            | Punct::FatArrow
            | Punct::Plus
            | Punct::PlusEq
            | Punct::Minus
            | Punct::MinusEq
            | Punct::Star
            | Punct::StarEq
            | Punct::Slash
            | Punct::SlashSlash
            | Punct::SlashEq
            | Punct::SlashSlashEq
            | Punct::Percent
            | Punct::PercentEq
            | Punct::Eq
            | Punct::EqEq
            | Punct::BangEq
            | Punct::Lt
            | Punct::LtEq
            | Punct::Gt
            | Punct::GtEq
            | Punct::Ampersand
            | Punct::Pipe
            | Punct::PipeForward
    )
}

fn needs_word_space(previous: Option<&TokenKind>, output: &str) -> bool {
    if output.is_empty() || (output.ends_with(' ') || output.ends_with('\n')) {
        return false;
    }
    !matches!(
        previous,
        Some(TokenKind::Punct(
            Punct::Dot | Punct::LParen | Punct::LBracket
        ))
    )
}

fn next_is_else(tokens: &[crate::lexer::Token], index: usize) -> bool {
    tokens[index + 1..]
        .iter()
        .find(|token| !matches!(token.kind, TokenKind::Trivia(_)))
        .is_some_and(|token| matches!(token.kind, TokenKind::Keyword(crate::lexer::Keyword::Else)))
}

fn at_line_start(output: &str) -> bool {
    output.is_empty() || output.ends_with('\n')
}

fn write_indent(output: &mut String, indent: usize) {
    if at_line_start(output) {
        output.push_str(&"    ".repeat(indent));
    }
}

fn trim_spaces(output: &mut String) {
    while output.ends_with(' ') {
        output.pop();
    }
}

fn space(output: &mut String) {
    if !output.is_empty() && !(output.ends_with(' ') || output.ends_with('\n')) {
        output.push(' ');
    }
}

fn newline(output: &mut String) {
    trim_spaces(output);
    if !output.is_empty() && !output.ends_with('\n') {
        output.push('\n');
    }
}

#[cfg(test)]
mod tests {
    use super::format_source;

    #[test]
    fn formatter_is_idempotent() {
        let source = "fn add(a:Int,b:Int)->Int{a+b}\nfn main(){let value=add(1,2)\nif value>1{print(value)}else{print(0)}}";
        let once = format_source(source);
        let twice = format_source(&once);
        assert_eq!(once, twice, "formatter output must be idempotent");
        assert!(
            crate::parser::parse(&once).diagnostics.is_empty(),
            "formatted output must remain parseable"
        );
    }

    #[test]
    fn formatter_preserves_literals_and_comments() {
        let source = "fn main(){let text=\"two  spaces\" # keep  comment\nprint(text)}";
        let formatted = format_source(source);
        assert!(formatted.contains("\"two  spaces\""));
        assert!(formatted.contains("# keep  comment"));
    }
}
