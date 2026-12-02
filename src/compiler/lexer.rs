//! Lexical analysis for the M1 source foundation.

use crate::compiler::diagnostics::{Diagnostic, Diagnostics, Severity, Span};
use crate::compiler::resources::FrontendLimits;

/// The kinds of lexical tokens recognized by Sovra M1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    /// A reserved language keyword.
    Keyword(&'static str),
    /// A user-defined name.
    Identifier(String),
    /// A base-10 integer literal.
    Integer(String),
    /// A decimal floating-point literal.
    Float(String),
    /// A string literal with escapes decoded.
    String(String),
    /// A single-character punctuation token.
    Punctuation(char),
    /// A supported operator.
    Operator(&'static str),
    /// End of input.
    Eof,
}

/// A token and its source location.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    /// The token's category and value.
    pub kind: TokenKind,
    /// The source span occupied by the token.
    pub span: Span,
}

// Private classification preserves public lexer diagnostics while metadata APIs
// can report resource dimensions without parsing human diagnostic messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LexLimitKind {
    SourceBytes,
    Tokens,
    Diagnostics,
}

/// The Sovra lexer.
#[derive(Debug, Default)]
pub struct Lexer;

impl Lexer {
    /// Construct a lexer.
    pub const fn new() -> Self {
        Self
    }

    /// Tokenize source within approved default budgets (documented implementation contract).
    pub fn tokenize(&self, source: &str) -> Result<Vec<Token>, Diagnostics> {
        self.tokenize_with_limits(source, FrontendLimits::DEFAULT)
    }

    /// Tokenize with caller-selected byte, token and diagnostic budgets.
    /// Resource exhaustion returns E1003 and never a partial successful stream.
    pub fn tokenize_with_limits(
        &self,
        source: &str,
        limits: FrontendLimits,
    ) -> Result<Vec<Token>, Diagnostics> {
        self.tokenize_with_limit_kind(source, limits)
            .map_err(|(diagnostics, _)| diagnostics)
    }

    pub(crate) fn tokenize_with_limit_kind(
        &self,
        source: &str,
        limits: FrontendLimits,
    ) -> Result<Vec<Token>, (Diagnostics, Option<LexLimitKind>)> {
        self.tokenize_mode(source, limits, false)
    }
    // Private syntax-only propagation admission; ordinary lexer diagnostics stay strict.
    pub(crate) fn tokenize_propagation(
        &self,
        source: &str,
        limits: FrontendLimits,
    ) -> Result<Vec<Token>, Diagnostics> {
        self.tokenize_mode(source, limits, true)
            .map_err(|(diagnostics, _)| diagnostics)
    }
    fn tokenize_mode(
        &self,
        source: &str,
        limits: FrontendLimits,
        propagation: bool,
    ) -> Result<Vec<Token>, (Diagnostics, Option<LexLimitKind>)> {
        let mut scanner = Scanner::new(source);
        if source.len() > limits.max_source_bytes {
            scanner.resource_error(format!(
                "source exceeds {} UTF-8 bytes",
                limits.max_source_bytes
            ));
            return Err((scanner.diagnostics, Some(LexLimitKind::SourceBytes)));
        }
        let mut tokens = Vec::new();

        while let Some(character) = scanner.peek() {
            if scanner.diagnostics.items.len() >= limits.max_diagnostics.max(1) {
                scanner.diagnostics.items.pop();
                scanner.resource_error(format!(
                    "lexical diagnostic limit of {} reached",
                    limits.max_diagnostics.max(1)
                ));
                return Err((scanner.diagnostics, Some(LexLimitKind::Diagnostics)));
            }
            if character.is_whitespace() {
                scanner.advance();
                continue;
            }

            if character == '/' && scanner.peek_next() == Some('/') {
                scanner.advance();
                scanner.advance();
                while scanner.peek().is_some_and(|ch| ch != '\n') {
                    scanner.advance();
                }
                continue;
            }

            let span = scanner.current_span();
            if tokens.len() >= limits.max_tokens {
                scanner.resource_error(format!("token limit of {} exceeded", limits.max_tokens));
                return Err((scanner.diagnostics, Some(LexLimitKind::Tokens)));
            }
            let kind = if character.is_ascii_alphabetic() || character == '_' {
                scanner.identifier()
            } else if character.is_ascii_digit() {
                scanner.number()
            } else if character == '"' {
                match scanner.string() {
                    Ok(value) => TokenKind::String(value),
                    Err(diagnostic) => {
                        scanner.diagnostics.push_bounded(diagnostic);
                        continue;
                    }
                }
            } else if let Some(operator) = scanner.operator() {
                TokenKind::Operator(operator)
            } else if "{}()[],:.;".contains(character) || (propagation && character == '?') {
                scanner.advance();
                TokenKind::Punctuation(character)
            } else {
                scanner.advance();
                scanner.diagnostics.push_bounded(Diagnostic {
                    source_file: None,
                    severity: Severity::Error,
                    code: "E1000",
                    message: format!("unexpected character `{character}`"),
                    span: Span {
                        end: scanner.offset,
                        ..span
                    },
                });
                continue;
            };
            tokens.push(Token {
                kind,
                span: Span {
                    end: scanner.offset,
                    ..span
                },
            });
        }

        let eof_span = scanner.current_span();
        tokens.push(Token {
            kind: TokenKind::Eof,
            span: eof_span,
        });
        if scanner.diagnostics.is_empty() {
            Ok(tokens)
        } else {
            Err((scanner.diagnostics, None))
        }
    }
}

struct Scanner<'a> {
    source: &'a str,
    offset: usize,
    line: usize,
    column: usize,
    token_start: usize,
    token_line: usize,
    token_column: usize,
    diagnostics: Diagnostics,
}

impl<'a> Scanner<'a> {
    fn resource_error(&mut self, message: String) {
        self.diagnostics.push_bounded(Diagnostic {
            source_file: None,
            severity: Severity::Error,
            code: "E1003",
            message,
            span: self.current_span(),
        });
    }

    fn new(source: &'a str) -> Self {
        Self {
            source,
            offset: 0,
            line: 0,
            column: 0,
            token_start: 0,
            token_line: 0,
            token_column: 0,
            diagnostics: Diagnostics::new(),
        }
    }

    fn peek(&self) -> Option<char> {
        self.source[self.offset..].chars().next()
    }

    fn peek_next(&self) -> Option<char> {
        self.source[self.offset..].chars().nth(1)
    }

    fn advance(&mut self) -> Option<char> {
        let character = self.peek()?;
        self.offset += character.len_utf8();
        if character == '\n' {
            self.line += 1;
            self.column = 0;
        } else {
            self.column += 1;
        }
        Some(character)
    }

    fn current_span(&self) -> Span {
        Span {
            start: self.offset,
            end: self.offset,
            line: self.line,
            column: self.column,
        }
    }

    fn span(&self) -> Span {
        Span {
            start: self.token_start,
            end: self.offset,
            line: self.token_line,
            column: self.token_column,
        }
    }

    fn begin_token(&mut self) {
        self.token_start = self.offset;
        self.token_line = self.line;
        self.token_column = self.column;
    }

    fn identifier(&mut self) -> TokenKind {
        self.begin_token();
        while self
            .peek()
            .is_some_and(|ch| ch.is_ascii_alphanumeric() || ch == '_')
        {
            self.advance();
        }
        let text = &self.source[self.token_start..self.offset];
        match text {
            "fn" => TokenKind::Keyword("fn"),
            "let" => TokenKind::Keyword("let"),
            "return" => TokenKind::Keyword("return"),
            "if" => TokenKind::Keyword("if"),
            "else" => TokenKind::Keyword("else"),
            "while" => TokenKind::Keyword("while"),
            "true" => TokenKind::Keyword("true"),
            "false" => TokenKind::Keyword("false"),
            "mut" => TokenKind::Keyword("mut"),
            "mod" => TokenKind::Keyword("mod"),
            "export" => TokenKind::Keyword("export"),
            "use" => TokenKind::Keyword("use"),
            "import" => TokenKind::Keyword("import"),
            "struct" => TokenKind::Keyword("struct"),
            "type" => TokenKind::Keyword("type"),
            _ => TokenKind::Identifier(text.to_owned()),
        }
    }

    fn number(&mut self) -> TokenKind {
        self.begin_token();
        while self.peek().is_some_and(|ch| ch.is_ascii_digit()) {
            self.advance();
        }
        let mut is_float = false;
        if self.peek() == Some('.')
            && self
                .peek_next()
                .is_some_and(|character| character.is_ascii_digit())
        {
            is_float = true;
            self.advance();
            while self.peek().is_some_and(|ch| ch.is_ascii_digit()) {
                self.advance();
            }
        }
        let text = self.source[self.token_start..self.offset].to_owned();
        if is_float {
            TokenKind::Float(text)
        } else {
            TokenKind::Integer(text)
        }
    }

    fn string(&mut self) -> Result<String, Diagnostic> {
        self.begin_token();
        self.advance();
        let mut value = String::new();
        loop {
            match self.peek() {
                Some('"') => {
                    self.advance();
                    return Ok(value);
                }
                Some('\\') => {
                    self.advance();
                    match self.advance() {
                        Some('n') => value.push('\n'),
                        Some('r') => value.push('\r'),
                        Some('t') => value.push('\t'),
                        Some('"') => value.push('"'),
                        Some('\\') => value.push('\\'),
                        Some(character) => {
                            return Err(
                                self.error("E1002", format!("unsupported escape `\\{character}`"))
                            );
                        }
                        None => return Err(self.error("E1001", "unterminated string literal")),
                    }
                }
                Some('\n') | None => return Err(self.error("E1001", "unterminated string literal")),
                Some(character) => {
                    value.push(character);
                    self.advance();
                }
            }
        }
    }

    fn operator(&mut self) -> Option<&'static str> {
        self.begin_token();
        let operator = match (self.peek(), self.peek_next()) {
            (Some('='), Some('>')) => ("=>", 2),
            (Some('-'), Some('>')) => ("->", 2),
            (Some(':'), Some(':')) => ("::", 2),
            (Some('='), Some('=')) => ("==", 2),
            (Some('!'), Some('=')) => ("!=", 2),
            (Some('<'), Some('=')) => ("<=", 2),
            (Some('>'), Some('=')) => (">=", 2),
            (Some('&'), Some('&')) => ("&&", 2),
            (Some('|'), Some('|')) => ("||", 2),
            (Some('+'), _) => ("+", 1),
            (Some('-'), _) => ("-", 1),
            (Some('*'), _) => ("*", 1),
            (Some('/'), _) => ("/", 1),
            (Some('='), _) => ("=", 1),
            (Some('!'), _) => ("!", 1),
            (Some('<'), _) => ("<", 1),
            (Some('>'), _) => (">", 1),
            _ => return None,
        };
        for _ in 0..operator.1 {
            self.advance();
        }
        Some(operator.0)
    }

    fn error(&self, code: &'static str, message: impl Into<String>) -> Diagnostic {
        Diagnostic {
            source_file: None,
            severity: Severity::Error,
            code,
            message: message.into(),
            span: self.span(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_spans_cover_source_bytes() {
        let source = "// heading\nlet text = \"é\";\nprint(text)";
        let tokens = Lexer::new().tokenize(source).expect("valid source");
        let spellings = [
            "let", "text", "=", "\"é\"", ";", "print", "(", "text", ")", "",
        ];
        assert_eq!(tokens.len(), spellings.len());
        for (token, spelling) in tokens.iter().zip(spellings) {
            assert_eq!(&source[token.span.start..token.span.end], spelling);
        }
        assert_eq!((tokens[0].span.line, tokens[0].span.column), (1, 0));
        assert_eq!((tokens[4].span.line, tokens[4].span.column), (1, 14));
        assert_eq!((tokens[5].span.line, tokens[5].span.column), (2, 0));
        assert_eq!(tokens.last().expect("EOF").span.start, source.len());
    }

    #[test]
    fn tokenizes_program_foundation() {
        let tokens = Lexer::new()
            .tokenize("fn main() { let answer = 42; }")
            .expect("source should tokenize");
        assert_eq!(tokens[0].kind, TokenKind::Keyword("fn"));
        assert_eq!(tokens[1].kind, TokenKind::Identifier("main".into()));
        assert_eq!(tokens[8].kind, TokenKind::Integer("42".into()));
        assert_eq!(
            tokens.last().map(|token| &token.kind),
            Some(&TokenKind::Eof)
        );
    }

    #[test]
    fn skips_comments_and_decodes_strings() {
        let tokens = Lexer::new()
            .tokenize("// ignored\nprint(\"hello\\n\")")
            .expect("source should tokenize");
        assert_eq!(tokens[0].kind, TokenKind::Identifier("print".into()));
        assert_eq!(tokens[2].kind, TokenKind::String("hello\n".into()));
    }

    #[test]
    fn reports_invalid_character() {
        let diagnostics = Lexer::new().tokenize("@").expect_err("source should fail");
        assert_eq!(diagnostics.items[0].code, "E1000");
    }

    #[test]
    fn invalid_character_spans_cover_full_utf8_characters() {
        for (source, expected_span) in [
            (
                "@",
                Span {
                    start: 0,
                    end: 1,
                    line: 0,
                    column: 0,
                },
            ),
            (
                "😀",
                Span {
                    start: 0,
                    end: 4,
                    line: 0,
                    column: 0,
                },
            ),
            (
                "\"é\"\n \"é\" 😀",
                Span {
                    start: 11,
                    end: 15,
                    line: 1,
                    column: 5,
                },
            ),
        ] {
            let diagnostics = Lexer::new()
                .tokenize(source)
                .expect_err("invalid character should be diagnosed");
            assert_eq!(diagnostics.items.len(), 1, "{source:?}");
            assert_eq!(diagnostics.items[0].code, "E1000", "{source:?}");
            assert_eq!(diagnostics.items[0].span, expected_span, "{source:?}");
        }
    }

    #[test]
    fn reports_unterminated_string() {
        let diagnostics = Lexer::new()
            .tokenize("\"missing")
            .expect_err("source should fail");
        assert_eq!(diagnostics.items[0].code, "E1001");
    }
}

#[cfg(test)]
mod limit_classification_tests {
    use super::*;
    #[test]
    fn private_resource_reasons_preserve_public_diagnostics() {
        for (source, limits, expected) in [
            (
                "enum E{}",
                FrontendLimits {
                    max_source_bytes: 0,
                    ..FrontendLimits::DEFAULT
                },
                Some(LexLimitKind::SourceBytes),
            ),
            (
                "enum E{}",
                FrontendLimits {
                    max_tokens: 1,
                    ..FrontendLimits::DEFAULT
                },
                Some(LexLimitKind::Tokens),
            ),
            (
                "@@",
                FrontendLimits {
                    max_diagnostics: 1,
                    ..FrontendLimits::DEFAULT
                },
                Some(LexLimitKind::Diagnostics),
            ),
            ("@", FrontendLimits::DEFAULT, None),
        ] {
            let (diagnostics, reason) = Lexer::new()
                .tokenize_with_limit_kind(source, limits)
                .unwrap_err();
            assert_eq!(reason, expected);
            assert_eq!(
                Lexer::new()
                    .tokenize_with_limits(source, limits)
                    .unwrap_err(),
                diagnostics
            );
        }
    }
}
