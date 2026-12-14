//! Structured diagnostics shared by all Astra compiler stages.

use std::fmt::Write as _;

/// A half-open byte range in a source file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    #[must_use]
    pub const fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }

    #[must_use]
    pub const fn empty(at: usize) -> Self {
        Self { start: at, end: at }
    }

    #[must_use]
    pub const fn len(self) -> usize {
        self.end.saturating_sub(self.start)
    }

    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.start >= self.end
    }
}

/// Source text and its precomputed line-start offsets.
#[derive(Clone, Debug)]
pub struct SourceFile {
    name: String,
    text: String,
    line_starts: Vec<usize>,
}

impl SourceFile {
    #[must_use]
    pub fn new(name: impl Into<String>, text: impl Into<String>) -> Self {
        let text = text.into();
        let mut line_starts = vec![0];
        for (index, byte) in text.bytes().enumerate() {
            if byte == b'\n' {
                line_starts.push(index + 1);
            }
        }
        Self {
            name: name.into(),
            text,
            line_starts,
        }
    }

    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Returns one-based (line, Unicode-scalar column) for a valid byte offset.
    #[must_use]
    pub fn line_column(&self, byte_offset: usize) -> (usize, usize) {
        let offset = byte_offset.min(self.text.len());
        let line_index = self
            .line_starts
            .partition_point(|start| *start <= offset)
            .saturating_sub(1);
        let line_start = self.line_starts[line_index];
        let safe_offset = floor_char_boundary(&self.text, offset);
        let safe_line_start = floor_char_boundary(&self.text, line_start);
        let column = self.text[safe_line_start..safe_offset].chars().count() + 1;
        (line_index + 1, column)
    }

    #[must_use]
    pub fn line_text(&self, one_based_line: usize) -> &str {
        let Some(&start) = one_based_line
            .checked_sub(1)
            .and_then(|index| self.line_starts.get(index))
        else {
            return "";
        };
        let end = self.text[start..]
            .find('\n')
            .map_or(self.text.len(), |relative| start + relative);
        self.text[start..end]
            .strip_suffix('\r')
            .unwrap_or(&self.text[start..end])
    }
}

fn floor_char_boundary(text: &str, mut offset: usize) -> usize {
    offset = offset.min(text.len());
    while !text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Note,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Label {
    pub span: Span,
    pub message: Option<String>,
    pub primary: bool,
}

impl Label {
    #[must_use]
    pub fn primary(span: Span, message: impl Into<String>) -> Self {
        Self {
            span,
            message: Some(message.into()),
            primary: true,
        }
    }

    #[must_use]
    pub const fn span(span: Span) -> Self {
        Self {
            span,
            message: None,
            primary: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: String,
    pub severity: Severity,
    pub message: String,
    pub labels: Vec<Label>,
    pub help: Option<String>,
}

impl Diagnostic {
    #[must_use]
    pub fn error(code: impl Into<String>, message: impl Into<String>, span: Span) -> Self {
        Self {
            code: code.into(),
            severity: Severity::Error,
            message: message.into(),
            labels: vec![Label::span(span)],
            help: None,
        }
    }

    #[must_use]
    pub fn with_label(mut self, label: Label) -> Self {
        self.labels.push(label);
        self
    }

    #[must_use]
    pub fn with_help(mut self, help: impl Into<String>) -> Self {
        self.help = Some(help.into());
        self
    }

    #[must_use]
    pub fn render(&self, source: &SourceFile) -> String {
        let mut output = String::new();
        let severity = match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Note => "note",
        };
        let _ = writeln!(output, "{severity}[{}]: {}", self.code, self.message);

        if let Some(label) = self.labels.iter().find(|label| label.primary) {
            let (line, column) = source.line_column(label.span.start);
            let line_text = source.line_text(line);
            let _ = writeln!(output, "  --> {}:{line}:{column}", source.name());
            let _ = writeln!(output, "   |");
            let _ = writeln!(output, "{line:>3} | {line_text}");
            let prefix_width = line_text.chars().take(column.saturating_sub(1)).count();
            let (end_line, end_column) = source.line_column(label.span.end);
            let mark_width = if end_line == line {
                end_column.saturating_sub(column).max(1)
            } else {
                line_text.chars().count().saturating_sub(column - 1).max(1)
            };
            let _ = write!(output, "    | {}", " ".repeat(prefix_width));
            let _ = write!(output, "{}", "^".repeat(mark_width.min(80)));
            let annotation = label.message.as_deref().unwrap_or(&self.message);
            let _ = write!(output, " {annotation}");
            let _ = writeln!(output);
        }

        if let Some(help) = &self.help {
            let _ = writeln!(output, "help: {help}");
        }
        output
    }
}

#[derive(Clone, Debug, Default)]
pub struct DiagnosticBag {
    diagnostics: Vec<Diagnostic>,
}

impl DiagnosticBag {
    pub fn push(&mut self, diagnostic: Diagnostic) {
        self.diagnostics.push(diagnostic);
    }

    #[must_use]
    pub fn as_slice(&self) -> &[Diagnostic] {
        &self.diagnostics
    }

    #[must_use]
    pub fn into_vec(self) -> Vec<Diagnostic> {
        self.diagnostics
    }

    #[must_use]
    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity == Severity::Error)
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.diagnostics.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_file_tracks_lines_and_unicode_columns() {
        let source = SourceFile::new("test.astra", "a\nλx\nlast");
        assert_eq!(source.line_column(2), (2, 1));
        assert_eq!(source.line_column("a\nλ".len()), (2, 2));
        assert_eq!(source.line_text(3), "last");
    }

    #[test]
    fn diagnostics_render_source_excerpt_and_help() {
        let source = SourceFile::new("main.astra", "let x = @\n");
        let diagnostic = Diagnostic::error("E0001", "unexpected character", Span::new(8, 9))
            .with_help("remove the character");
        let rendered = diagnostic.render(&source);
        assert!(rendered.contains("error[E0001]: unexpected character"));
        assert!(rendered.contains("main.astra:1:9"));
        assert!(rendered.contains("help: remove the character"));
    }

    #[test]
    fn diagnostic_caret_width_uses_unicode_columns_not_utf8_bytes() {
        let source = SourceFile::new("unicode.astra", "let name = λ");
        let start = "let name = ".len();
        let diagnostic = Diagnostic::error(
            "E0001",
            "unexpected character",
            Span::new(start, start + "λ".len()),
        );
        let rendered = diagnostic.render(&source);
        assert!(rendered.contains("unicode.astra:1:12"));
        assert!(rendered.contains("^ unexpected character"));
        assert!(!rendered.contains("^^ unexpected character"));
    }

    #[test]
    fn empty_spans_are_supported() {
        assert!(Span::empty(3).is_empty());
        assert_eq!(Span::new(2, 5).len(), 3);
    }
}
