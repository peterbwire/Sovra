//! Recursive-descent parser for the M2 grammar.

use crate::compiler::ast::{Expression, ExpressionKind, Function, Parameter, Program, Statement};
use crate::compiler::diagnostics::{Diagnostic, Diagnostics, Severity, Span};
use crate::compiler::lexer::{Lexer, Token, TokenKind};
use crate::compiler::resources::FrontendLimits;

/// The Sovra parser.
#[derive(Debug, Default)]
pub struct Parser;

pub(crate) type PropagationBlockPrefix = (
    Vec<Statement>,
    usize,
    Vec<(usize, Span)>,
    GenericMatches,
    Vec<super::v2::GenericPropagationSyntaxSite>,
);

pub(crate) type GenericBlockPrefix = (Vec<Statement>, usize, Vec<(usize, Span)>, GenericMatches);

// Flat private overlay: markers never leave the generic checker as value expressions.
#[derive(Debug, Default)]
pub(crate) struct GenericMatches(pub Vec<super::v2::MatchStatementSyntax>);
impl Drop for GenericMatches {
    fn drop(&mut self) {
        for syntax in &mut self.0 {
            for arm in &mut syntax.arms {
                super::v2::generic_copy_bodies::drop_body(std::mem::take(&mut arm.body));
            }
        }
    }
}

impl Parser {
    /// Construct a parser.
    pub const fn new() -> Self {
        Self
    }

    /// Lex and parse a complete source file within approved default budgets.
    pub fn parse_source(&self, source: &str) -> Result<Program, Diagnostics> {
        let tokens = Lexer::new().tokenize(source)?;
        self.parse_tokens(&tokens)
    }

    /// Parse source within caller-selected frontend budgets, rejecting exhausted
    /// inputs instead of returning a partially inspected program. These budgets
    /// do not constrain semantic analysis, package loading or source file reads.
    pub fn parse_source_with_limits(
        &self,
        source: &str,
        limits: FrontendLimits,
    ) -> Result<Program, Diagnostics> {
        let tokens = Lexer::new().tokenize_with_limits(source, limits)?;
        self.parse_tokens_inner(&tokens, limits.max_diagnostics.max(1))
    }

    /// Parse a token stream containing exactly one EOF token, at its end.
    /// Empty streams and misplaced or missing EOF markers produce E2006.
    /// Default token and parser-diagnostic budgets also apply (documented implementation contract).
    pub fn parse_tokens(&self, tokens: &[Token]) -> Result<Program, Diagnostics> {
        if tokens.len().saturating_sub(1) > FrontendLimits::DEFAULT.max_tokens {
            return Err(Diagnostics {
                items: vec![Diagnostic {
                    source_file: None,
                    severity: Severity::Error,
                    code: "E1003",
                    message: format!(
                        "token limit of {} exceeded",
                        FrontendLimits::DEFAULT.max_tokens
                    ),
                    span: tokens[FrontendLimits::DEFAULT.max_tokens].span,
                }],
            });
        }
        self.parse_tokens_inner(tokens, FrontendLimits::DEFAULT.max_diagnostics)
    }

    // Called only with a suffix of an admitted, EOF-terminated lexer stream.
    // Return consumed tokens without manufacturing a legacy Program or rewriting spans.
    pub(crate) fn parse_block_prefix(
        &self,
        tokens: &[Token],
        max_diagnostics: usize,
    ) -> Result<(Vec<Statement>, usize), Diagnostics> {
        self.parse_block_prefix_mode(tokens, max_diagnostics, false, None)
            .map(|(body, used, _, _, _)| (body, used))
    }
    // Versioned generic body adapter: local types and explicit call ranges are extended.
    // Public Program grammar stays strict; consumers must validate every annotation/call.
    pub(crate) fn parse_generic_block_prefix(
        &self,
        tokens: &[Token],
        max_diagnostics: usize,
    ) -> Result<GenericBlockPrefix, Diagnostics> {
        self.parse_block_prefix_mode(tokens, max_diagnostics, true, None)
            .map(|(body, used, calls, matches, _)| (body, used, calls, matches))
    }
    // Never exposed as a public legacy AST: callers must retain every marker.
    pub(crate) fn parse_propagation_block_prefix(
        &self,
        tokens: &[Token],
        max_diagnostics: usize,
        max_sites: usize,
        max_chain: usize,
    ) -> Result<PropagationBlockPrefix, Diagnostics> {
        self.parse_block_prefix_mode(tokens, max_diagnostics, true, Some((max_sites, max_chain)))
    }
    fn parse_block_prefix_mode(
        &self,
        tokens: &[Token],
        max_diagnostics: usize,
        generic_local_types: bool,
        propagation: Option<(usize, usize)>,
    ) -> Result<PropagationBlockPrefix, Diagnostics> {
        let mut parser = TokenParser {
            tokens,
            position: 0,
            diagnostics: Diagnostics::new(),
            depth_exceeded: false,
            statement_depth: 0,
            generic_local_types,
            generic_calls: Vec::new(),
            generic_matches: GenericMatches::default(),
            propagation: propagation.map(|(sites, chain)| PropagationCapture {
                sites: Vec::new(),
                max_sites: sites,
                max_chain: chain,
            }),
            max_diagnostics: max_diagnostics.max(1),
        };
        let body = parser.block();
        if parser.diagnostics.is_empty() {
            if let Some(body) = body {
                return Ok((
                    body,
                    parser.position,
                    parser.generic_calls,
                    parser.generic_matches,
                    parser
                        .propagation
                        .map_or_else(Vec::new, |capture| capture.sites),
                ));
            }
        }
        Err(parser.diagnostics)
    }

    // Private admitted-stream entry points for versioned function syntax.
    pub(crate) fn parse_function_header_prefix(
        &self,
        tokens: &[Token],
        max_diagnostics: usize,
    ) -> Result<(Function, usize), Diagnostics> {
        let mut parser = TokenParser {
            tokens,
            position: 0,
            diagnostics: Diagnostics::new(),
            depth_exceeded: false,
            statement_depth: 0,
            generic_local_types: false,
            generic_calls: Vec::new(),
            generic_matches: GenericMatches::default(),
            propagation: None,
            max_diagnostics: max_diagnostics.max(1),
        };
        let header = parser.function_header();
        if parser.diagnostics.is_empty() {
            if let Some(header) = header {
                return Ok((header, parser.position));
            }
        }
        Err(parser.diagnostics)
    }
    // Original-token control headers for versioned bodies; old statement parsing is unchanged.
    pub(crate) fn parse_control_condition_prefix(
        &self,
        tokens: &[Token],
        max_diagnostics: usize,
    ) -> Result<(Expression, usize), Diagnostics> {
        let mut parser = TokenParser {
            tokens,
            position: 1,
            diagnostics: Diagnostics::new(),
            depth_exceeded: false,
            statement_depth: 0,
            generic_local_types: false,
            generic_calls: Vec::new(),
            generic_matches: GenericMatches::default(),
            propagation: None,
            max_diagnostics: max_diagnostics.max(1),
        };
        let condition = if parser.consume_punctuation('(') {
            let c = parser.expression();
            parser.expect_punctuation(')');
            c
        } else {
            parser.expression()
        };
        if parser.diagnostics.is_empty() {
            if let Some(c) = condition {
                return Ok((c, parser.position));
            }
        }
        Err(parser.diagnostics)
    }
    // Original-token expression suffix for admitted generic call value ranges.
    // Public Program grammar is unchanged; the caller verifies the exact boundary.
    pub(crate) fn parse_expression_prefix(
        &self,
        tokens: &[Token],
        max_diagnostics: usize,
    ) -> Result<(Expression, usize), Diagnostics> {
        let mut parser = TokenParser {
            tokens,
            position: 0,
            diagnostics: Diagnostics::new(),
            depth_exceeded: false,
            statement_depth: 0,
            generic_local_types: false,
            generic_calls: Vec::new(),
            generic_matches: GenericMatches::default(),
            propagation: None,
            max_diagnostics: max_diagnostics.max(1),
        };
        let expression = parser.expression();
        if parser.diagnostics.is_empty() {
            if let Some(expression) = expression {
                return Ok((expression, parser.position));
            }
        } else if let Some(expression) = expression {
            expression.drop_iterative();
        }
        Err(parser.diagnostics)
    }
    pub(crate) fn parse_statement_prefix(
        &self,
        tokens: &[Token],
        max_diagnostics: usize,
    ) -> Result<(Statement, usize), Diagnostics> {
        let mut parser = TokenParser {
            tokens,
            position: 0,
            diagnostics: Diagnostics::new(),
            depth_exceeded: false,
            statement_depth: 0,
            generic_local_types: false,
            generic_calls: Vec::new(),
            generic_matches: GenericMatches::default(),
            propagation: None,
            max_diagnostics: max_diagnostics.max(1),
        };
        let statement = parser.statement();
        if parser.diagnostics.is_empty() {
            if let Some(statement) = statement {
                return Ok((statement, parser.position));
            }
        }
        Err(parser.diagnostics)
    }

    pub(crate) fn parse_tokens_inner(
        &self,
        tokens: &[Token],
        max_diagnostics: usize,
    ) -> Result<Program, Diagnostics> {
        let first_eof = tokens.iter().position(|token| token.kind == TokenKind::Eof);
        if tokens.is_empty() || first_eof != tokens.len().checked_sub(1) {
            let span = first_eof
                .and_then(|index| tokens.get(index))
                .or_else(|| tokens.last())
                .map(|token| token.span)
                .unwrap_or(Span {
                    start: 0,
                    end: 0,
                    line: 0,
                    column: 0,
                });
            let mut diagnostics = Diagnostics::new();
            diagnostics.push_bounded(Diagnostic {
                source_file: None,
                severity: Severity::Error,
                code: "E2006",
                message: "token stream must end with exactly one EOF token".to_owned(),
                span,
            });
            return Err(diagnostics);
        }
        let mut parser = TokenParser {
            tokens,
            position: 0,
            diagnostics: Diagnostics::new(),
            depth_exceeded: false,
            statement_depth: 0,
            generic_local_types: false,
            generic_calls: Vec::new(),
            generic_matches: GenericMatches::default(),
            propagation: None,
            max_diagnostics,
        };
        if let Err(span) = super::limits::check_nesting(tokens, true) {
            parser.depth_error(span);
            return Err(parser.diagnostics);
        }
        let program = parser.program();
        if parser.diagnostics.is_empty() {
            Ok(program)
        } else {
            Err(parser.diagnostics)
        }
    }
}

struct PropagationCapture {
    sites: Vec<super::v2::GenericPropagationSyntaxSite>,
    max_sites: usize,
    max_chain: usize,
}

struct TokenParser<'a> {
    tokens: &'a [Token],
    position: usize,
    diagnostics: Diagnostics,
    depth_exceeded: bool,
    statement_depth: usize,
    generic_local_types: bool,
    generic_calls: Vec<(usize, Span)>,
    generic_matches: GenericMatches,
    propagation: Option<PropagationCapture>,
    max_diagnostics: usize,
}

impl<'a> TokenParser<'a> {
    fn program(&mut self) -> Program {
        let mut functions = Vec::new();
        let mut modules = Vec::new();
        let mut type_declarations = Vec::new();
        let mut struct_declarations = Vec::new();
        while !self.at_eof() {
            if self.check_keyword("type") {
                if let Some(ty) = self.type_declaration() {
                    type_declarations.push(ty);
                }
            } else if self.check_keyword("struct")
                || (self.check_keyword("export")
                    && self
                        .tokens
                        .get(self.position + 1)
                        .is_some_and(|token| token.kind == TokenKind::Keyword("struct")))
            {
                if let Some(st) = self.struct_declaration() {
                    struct_declarations.push(st);
                }
            } else if self.check_keyword("mod") {
                if let Some(module) = self.module() {
                    modules.push(module);
                }
            } else if self.check_keyword("fn") || self.check_keyword("export") {
                if let Some(function) = self.function() {
                    functions.push(function);
                }
            } else {
                self.error(
                    "E2000",
                    "expected a type, struct, function or module declaration",
                );
                self.synchronize_declaration(false);
            }
        }
        Program {
            functions,
            modules,
            type_declarations,
            struct_declarations,
        }
    }

    fn type_declaration(&mut self) -> Option<crate::compiler::ast::TypeDeclaration> {
        let start = self.expect_keyword("type")?.span;
        let name = self.expect_identifier("type name")?;
        self.expect_operator("=");
        let target = self.expect_type_name()?;
        self.expect_punctuation(';');
        Some(crate::compiler::ast::TypeDeclaration {
            name,
            target,
            span: Span {
                end: self.previous().span.end,
                ..start
            },
        })
    }

    fn struct_declaration(&mut self) -> Option<crate::compiler::ast::StructDeclaration> {
        let is_exported = self.consume_keyword("export");
        let start = self.expect_keyword("struct")?.span;
        let name = self.expect_identifier("struct name")?;
        self.expect_punctuation('{');
        let mut fields = Vec::new();
        while !self.check_punctuation('}') && !self.at_eof() {
            let field_start = self.peek().span;
            let field_name = self.expect_identifier("field name")?;
            self.expect_punctuation(':');
            let type_start = self.peek().span;
            let type_name = self.expect_type_name()?;
            let type_span = Span {
                end: self.previous().span.end,
                ..type_start
            };
            let field_span = Span {
                end: self.previous().span.end,
                ..field_start
            };
            fields.push(crate::compiler::ast::StructField {
                name: field_name,
                type_name,
                type_span: Some(type_span),
                span: field_span,
            });
            if !self.consume_punctuation(',') {
                break;
            }
        }
        let end = self.expect_punctuation('}').unwrap_or(start);
        Some(crate::compiler::ast::StructDeclaration {
            is_exported,
            name,
            fields,
            span: Span {
                end: end.end,
                ..start
            },
        })
    }

    fn module(&mut self) -> Option<crate::compiler::ast::Module> {
        let start = self.expect_keyword("mod")?.span;
        let name = self.expect_identifier("module name")?;
        self.expect_punctuation('{');
        let mut functions = Vec::new();
        let mut type_declarations = Vec::new();
        let mut struct_declarations = Vec::new();
        while !self.check_punctuation('}') && !self.at_eof() {
            if self.check_keyword("type") {
                if let Some(ty) = self.type_declaration() {
                    type_declarations.push(ty);
                }
            } else if self.check_keyword("struct")
                || (self.check_keyword("export")
                    && self
                        .tokens
                        .get(self.position + 1)
                        .is_some_and(|token| token.kind == TokenKind::Keyword("struct")))
            {
                if let Some(st) = self.struct_declaration() {
                    struct_declarations.push(st);
                }
            } else if self.check_keyword("fn") || self.check_keyword("export") {
                if let Some(function) = self.function() {
                    functions.push(function);
                }
            } else {
                self.error(
                    "E2000",
                    "expected a type, struct or function declaration in module",
                );
                self.synchronize_declaration(true);
            }
        }
        let end = self.expect_punctuation('}').unwrap_or(start);
        Some(crate::compiler::ast::Module {
            name,
            functions,
            type_declarations,
            struct_declarations,
            span: Span {
                end: end.end,
                ..start
            },
        })
    }

    fn function_header(&mut self) -> Option<Function> {
        let is_exported = self.consume_keyword("export");
        let start = self.expect_keyword("fn")?.span;
        let name = self.expect_identifier("function name")?;
        self.expect_punctuation('(');
        let mut parameters = Vec::new();
        while !self.check_punctuation(')') && !self.at_eof() {
            let parameter_start = self.peek().span;
            let parameter_name = self.expect_identifier("parameter name")?;
            let mut type_span = None;
            let type_name = if self.consume_punctuation(':') {
                let mut span = self.peek().span;
                let name = self.expect_type_name();
                span.end = self.previous().span.end;
                type_span = Some(span);
                name
            } else {
                // Preserve the missing annotation for a semantic diagnostic
                // at the parameter's name rather than discarding the function.
                None
            };
            parameters.push(Parameter {
                name: parameter_name,
                type_name,
                type_span,
                span: parameter_start,
            });
            if !self.consume_punctuation(',') {
                break;
            }
        }
        self.expect_punctuation(')');
        let mut return_type_span = None;
        let return_type = if self.consume_operator("->") {
            let mut span = self.peek().span;
            let name = self.expect_type_name();
            span.end = self.previous().span.end;
            return_type_span = Some(span);
            name
        } else {
            None
        };
        Some(Function {
            name,
            is_exported,
            parameters,
            return_type,
            return_type_span,
            body: Vec::new(),
            span: Span {
                end: self.previous().span.end,
                ..start
            },
        })
    }

    fn function(&mut self) -> Option<Function> {
        let mut function = self.function_header()?;
        let start = function.span;
        self.expect_punctuation('{');
        let mut body = Vec::new();
        while !self.check_punctuation('}') && !self.at_eof() {
            let start = self.position;
            if let Some(statement) = self.statement() {
                body.push(statement);
            } else {
                self.synchronize_statement(start);
            }
        }
        let end = self.expect_punctuation('}').unwrap_or(start);
        function.body = body;
        function.span.end = end.end;
        Some(function)
    }

    fn statement(&mut self) -> Option<Statement> {
        // Else bodies can recurse without another open brace. Count active
        // statements as well as lexical delimiters before building the AST.
        let depth = self.statement_depth + 1;
        if depth > super::limits::MAX_STRUCTURAL_DEPTH
            || (depth == super::limits::MAX_STRUCTURAL_DEPTH
                && (self.check_keyword("if") || self.check_keyword("while")))
        {
            self.depth_error(self.peek().span);
            return None;
        }
        self.statement_depth = depth;
        let statement = self.statement_inner();
        self.statement_depth -= 1;
        statement
    }

    fn generic_match_statement(&mut self) -> Option<Statement> {
        use super::v2::{MatchArmSyntax, MatchStatementSyntax};
        let start = self.peek().span;
        self.position += 1;
        let scrutinee_span = self.peek().span;
        let scrutinee = self.expect_identifier("match scrutinee")?;
        self.expect_punctuation('{')?;
        // Install the owner before parsing bodies so errors clean all completed arms.
        let index = self.generic_matches.0.len();
        self.generic_matches.0.push(MatchStatementSyntax {
            scrutinee,
            scrutinee_span,
            arms: Vec::new(),
            span: start,
        });
        while !self.check_punctuation('}') && !self.at_eof() {
            let first = self.peek().span;
            let mut enum_name = self.expect_identifier("enum pattern head")?;
            if !self.consume_operator("::") {
                self.expect_operator("::");
                return None;
            }
            let mut variant_name = self.expect_identifier("enum variant")?;
            while self.consume_operator("::") {
                enum_name.push_str("::");
                enum_name.push_str(&variant_name);
                variant_name = self.expect_identifier("enum variant")?;
            }
            self.expect_punctuation('(')?;
            let (binding, binding_span) = if self.check_punctuation(')') {
                (None, None)
            } else {
                let span = self.peek().span;
                let name = self.expect_identifier("payload binding")?;
                if name == "_" {
                    self.error("E2010", "wildcard bindings are unavailable");
                    return None;
                }
                (Some(name), Some(span))
            };
            self.expect_punctuation(')')?;
            if !self.consume_operator("=>") {
                self.expect_operator("=>");
                return None;
            }
            let body = self.block()?;
            let span = Span {
                end: self.previous().span.end,
                ..first
            };
            self.generic_matches.0[index].arms.push(MatchArmSyntax {
                enum_name,
                variant_name,
                binding,
                binding_span,
                body,
                span,
            });
            if self.check_punctuation('}') {
                break;
            }
            self.expect_punctuation(',')?;
        }
        let end = self.expect_punctuation('}')?;
        let span = Span {
            end: end.end,
            ..start
        };
        self.generic_matches.0[index].span = span;
        Some(Statement::Expression(Expression {
            kind: ExpressionKind::Identifier("match".into()),
            span,
        }))
    }

    fn statement_inner(&mut self) -> Option<Statement> {
        if self.generic_local_types
            && matches!(&self.peek().kind, TokenKind::Identifier(name) if name == "match")
            && matches!(
                self.tokens.get(self.position + 1).map(|t| &t.kind),
                Some(TokenKind::Identifier(_))
            )
            && self.tokens.get(self.position + 2).map(|t| &t.kind)
                == Some(&TokenKind::Punctuation('{'))
        {
            return self.generic_match_statement();
        }
        if self.consume_keyword("let") {
            let start = self.previous().span;
            let is_mutable = self.consume_keyword("mut");
            let name = self.expect_identifier("binding name")?;
            let mut type_span = None;
            let mut assignment_consumed = false;
            let type_name = if self.consume_punctuation(':') {
                if self.generic_local_types {
                    let (name, span, consumed) = self.generic_local_annotation()?;
                    type_span = Some(span);
                    assignment_consumed = consumed;
                    Some(name)
                } else {
                    let mut span = self.peek().span;
                    let name = self.expect_type_name()?;
                    span.end = self.previous().span.end;
                    type_span = Some(span);
                    Some(name)
                }
            } else {
                None
            };
            if !assignment_consumed {
                self.expect_operator("=");
            }
            let value = self.expression()?;
            self.consume_punctuation(';');
            return Some(Statement::Let {
                name,
                is_mutable,
                type_name,
                type_span,
                value,
                span: Span {
                    end: self.previous().span.end,
                    ..start
                },
            });
        }
        if self.consume_keyword("return") {
            let start = self.previous().span;
            let value = if self.check_punctuation(';') || self.check_punctuation('}') {
                None
            } else {
                Some(self.expression()?)
            };
            self.consume_punctuation(';');
            return Some(Statement::Return {
                value,
                span: Span {
                    end: self.previous().span.end,
                    ..start
                },
            });
        }
        if self.consume_keyword("if") {
            let start = self.previous().span;
            let condition = if self.consume_punctuation('(') {
                let condition = self.expression()?;
                self.expect_punctuation(')');
                condition
            } else {
                self.expression()?
            };
            let then_block = self.block()?;
            let else_block = if self.consume_keyword("else") {
                if self.check_punctuation('{') {
                    Some(self.block()?)
                } else {
                    let statement = self.statement()?;
                    Some(vec![statement])
                }
            } else {
                None
            };
            return Some(Statement::If {
                condition,
                then_block,
                else_block,
                span: Span {
                    end: self.previous().span.end,
                    ..start
                },
            });
        }
        if self.consume_keyword("while") {
            let start = self.previous().span;
            let condition = if self.consume_punctuation('(') {
                let condition = self.expression()?;
                self.expect_punctuation(')');
                condition
            } else {
                self.expression()?
            };
            let body = self.block()?;
            return Some(Statement::While {
                condition,
                body,
                span: Span {
                    end: self.previous().span.end,
                    ..start
                },
            });
        }
        let diagnostics_before_target = self.diagnostics.items.len();
        if let Some(target) = self.assignment_target() {
            if self.consume_operator("=") {
                let start = target.span;
                let value = self.expression()?;
                self.consume_punctuation(';');
                return Some(Statement::Assign {
                    target,
                    value,
                    span: Span {
                        end: self.previous().span.end,
                        ..start
                    },
                });
            }
        }
        // A malformed indexed target has already diagnosed its expression.
        // Falling through would parse it again (or parse its remaining suffix)
        // and report duplicate/misleading errors. Only a clean non-assignment
        // probe may fall back to ordinary expression parsing.
        if self.depth_exceeded || self.diagnostics.items.len() > diagnostics_before_target {
            return None;
        }
        let expression = self.expression()?;
        self.consume_punctuation(';');
        Some(Statement::Expression(expression))
    }

    fn assignment_target(&mut self) -> Option<Expression> {
        let start = self.position;
        let generic_calls = self.generic_calls.len();
        let propagation_sites = self
            .propagation
            .as_ref()
            .map_or(0, |capture| capture.sites.len());
        let token = self.peek().clone();
        let mut expression = match token.kind {
            TokenKind::Identifier(name) => {
                self.advance();
                Expression {
                    kind: ExpressionKind::Identifier(name),
                    span: token.span,
                }
            }
            _ => return None,
        };
        while self.consume_punctuation('[') {
            let delimiter = self.previous().span;
            let index = self.expression()?;
            if !self.check_depth(
                1 + expression_depth(&expression).max(expression_depth(&index)),
                delimiter,
            ) {
                expression.drop_iterative();
                index.drop_iterative();
                return None;
            }
            self.expect_punctuation(']');
            expression = Expression {
                span: Span {
                    end: self.previous().span.end,
                    ..expression.span
                },
                kind: ExpressionKind::Index {
                    target: Box::new(expression),
                    index: Box::new(index),
                },
            };
        }
        if !matches!(self.peek().kind, TokenKind::Operator("=")) {
            self.position = start;
            self.generic_calls.truncate(generic_calls);
            if let Some(capture) = &mut self.propagation {
                capture.sites.truncate(propagation_sites);
            }
            expression.drop_iterative();
            return None;
        }
        Some(expression)
    }

    fn block(&mut self) -> Option<Vec<Statement>> {
        self.expect_punctuation('{')?;
        let mut statements = Vec::new();
        while !self.check_punctuation('}') && !self.at_eof() {
            let start = self.position;
            if let Some(statement) = self.statement() {
                statements.push(statement);
            } else {
                self.synchronize_statement(start);
            }
        }
        self.expect_punctuation('}')?;
        Some(statements)
    }

    fn expression(&mut self) -> Option<Expression> {
        self.binary_expression(0)
    }

    fn binary_expression(&mut self, minimum_precedence: u8) -> Option<Expression> {
        let mut left = self.primary()?;
        while let TokenKind::Operator(operator) = &self.peek().kind {
            if self.propagation.is_some() && *operator == "=" {
                self.error("E2001", "assignment requires a supported statement target");
                return None;
            }
            let precedence = precedence(operator);
            if precedence < minimum_precedence {
                break;
            }
            let operator = (*operator).to_owned();
            let operator_span = self.peek().span;
            self.advance();
            let right = self.binary_expression(precedence + 1)?;
            if !self.check_depth(
                1 + expression_depth(&left).max(expression_depth(&right)),
                operator_span,
            ) {
                return None;
            }
            left = Expression {
                span: Span {
                    end: right.span.end,
                    ..left.span
                },
                kind: ExpressionKind::Binary {
                    left: Box::new(left),
                    operator,
                    right: Box::new(right),
                },
            };
        }
        Some(left)
    }

    fn primary(&mut self) -> Option<Expression> {
        let token = self.peek().clone();
        let expression = match token.kind {
            TokenKind::String(value) => {
                self.advance();
                ExpressionKind::String(value)
            }
            TokenKind::Integer(value) => {
                self.advance();
                ExpressionKind::Integer(value)
            }
            TokenKind::Float(value) => {
                self.advance();
                ExpressionKind::Float(value)
            }
            TokenKind::Keyword("true") => {
                self.advance();
                ExpressionKind::Boolean(true)
            }
            TokenKind::Keyword("false") => {
                self.advance();
                ExpressionKind::Boolean(false)
            }
            TokenKind::Identifier(name) => {
                self.advance();
                if self.check_punctuation('{') {
                    self.expect_punctuation('{');
                    let mut fields = Vec::new();
                    while !self.check_punctuation('}') && !self.at_eof() {
                        let field_name = self.expect_identifier("field name")?;
                        self.expect_punctuation(':');
                        let value = self.expression()?;
                        fields.push((field_name, value));
                        if !self.consume_punctuation(',') {
                            break;
                        }
                    }
                    self.expect_punctuation('}');
                    if !self.check_depth(
                        1 + fields
                            .iter()
                            .map(|(_, value)| expression_depth(value))
                            .max()
                            .unwrap_or(0),
                        token.span,
                    ) {
                        return None;
                    }
                    ExpressionKind::StructLiteral {
                        type_name: name,
                        fields,
                    }
                } else {
                    ExpressionKind::Identifier(name)
                }
            }
            TokenKind::Punctuation('(') => {
                self.advance();
                let expression = self.expression();
                self.expect_punctuation(')');
                let expression = expression?;
                if self.generic_local_types
                    && matches!(expression.kind, ExpressionKind::StructLiteral { .. })
                {
                    if let Some((start, _)) = self
                        .generic_calls
                        .iter_mut()
                        .rev()
                        .find(|(start, _)| *start == expression.span.start)
                    {
                        *start = token.span.start;
                    }
                }
                expression.kind
            }
            TokenKind::Punctuation('[') => {
                self.advance();
                let mut items = Vec::new();
                while !self.check_punctuation(']') && !self.at_eof() {
                    items.push(self.expression()?);
                    if !self.consume_punctuation(',') {
                        break;
                    }
                }
                self.expect_punctuation(']');
                if !self.check_depth(
                    1 + items.iter().map(expression_depth).max().unwrap_or(0),
                    token.span,
                ) {
                    return None;
                }
                ExpressionKind::ArrayLiteral(items)
            }
            _ => {
                self.error("E2001", "expected an expression");
                return None;
            }
        };
        let mut expression = Expression {
            kind: expression,
            span: Span {
                end: self.previous().span.end,
                ..token.span
            },
        };
        while self.consume_operator("::") {
            if self.generic_local_types && matches!(self.peek().kind, TokenKind::Operator("<")) {
                if !matches!(
                    expression.kind,
                    ExpressionKind::Identifier(_) | ExpressionKind::QualifiedName { .. }
                ) {
                    self.error("E2001", "explicit generic call requires a named callee");
                    return None;
                }
                let mut range = self.previous().span;
                self.advance();
                let mut depth = 1;
                while depth != 0 {
                    match self.peek().kind {
                        TokenKind::Operator("<") => {
                            depth += 1;
                            if depth > super::limits::MAX_STRUCTURAL_DEPTH {
                                self.depth_error(self.peek().span);
                                return None;
                            }
                        }
                        TokenKind::Operator(">") => depth -= 1,
                        TokenKind::Eof => {
                            self.error("E2001", "unterminated explicit generic call arguments");
                            return None;
                        }
                        _ => {}
                    }
                    range.end = self.advance().span.end;
                }
                self.generic_calls.push((expression.span.start, range));
                expression.span.end = range.end;
                if self.consume_operator("::") {
                    let variant = self.expect_identifier("enum variant name")?;
                    expression.kind = ExpressionKind::QualifiedName {
                        path: match expression.kind {
                            ExpressionKind::Identifier(name) => vec![name, variant],
                            ExpressionKind::QualifiedName { mut path } => {
                                path.push(variant);
                                path
                            }
                            _ => unreachable!(),
                        },
                    };
                    expression.span.end = self.previous().span.end;
                    if !self.check_punctuation('(') {
                        self.error("E2001", "enum variant constructors require parentheses");
                        return None;
                    }
                } else if !self.check_punctuation('(') && !self.check_punctuation('{') {
                    self.error(
                        "E2001",
                        "expected call, record or enum values after explicit generic types",
                    );
                    return None;
                }
                break;
            }
            let name = self.expect_identifier("module member name")?;
            expression.kind = ExpressionKind::QualifiedName {
                path: match expression.kind {
                    ExpressionKind::Identifier(module) => vec![module, name],
                    ExpressionKind::QualifiedName { mut path } => {
                        path.push(name);
                        path
                    }
                    _ => {
                        self.error("E2001", "expected a module path before `::`");
                        vec![]
                    }
                },
            };
            expression.span.end = self.previous().span.end;
        }
        if matches!(
            expression.kind,
            ExpressionKind::Identifier(_) | ExpressionKind::QualifiedName { .. }
        ) && self.check_punctuation('{')
        {
            let type_name = match expression.kind {
                ExpressionKind::Identifier(name) => name,
                ExpressionKind::QualifiedName { path } => path.join("::"),
                _ => unreachable!(),
            };
            self.expect_punctuation('{');
            let mut fields = Vec::new();
            while !self.check_punctuation('}') && !self.at_eof() {
                let field_name = self.expect_identifier("field name")?;
                self.expect_punctuation(':');
                let value = self.expression()?;
                fields.push((field_name, value));
                if !self.consume_punctuation(',') {
                    break;
                }
            }
            self.expect_punctuation('}');
            if !self.check_depth(
                1 + fields
                    .iter()
                    .map(|(_, value)| expression_depth(value))
                    .max()
                    .unwrap_or(0),
                token.span,
            ) {
                return None;
            }
            expression.kind = ExpressionKind::StructLiteral { type_name, fields };
            expression.span.end = self.previous().span.end;
        }
        let mut propagation_chain = 0usize;
        loop {
            if self.propagation.is_some() && self.check_punctuation('?') {
                let question = self.peek().span;
                let capture = self
                    .propagation
                    .as_ref()
                    .expect("selected propagation capture");
                if capture.sites.len() >= capture.max_sites
                    || propagation_chain >= capture.max_chain
                {
                    self.error("E1003", "propagation syntax site/chain allowance exceeded");
                    return None;
                }
                self.advance();
                let operand = expression.span;
                expression.span.end = question.end;
                self.propagation
                    .as_mut()
                    .expect("selected propagation capture")
                    .sites
                    .push(super::v2::GenericPropagationSyntaxSite {
                        operand,
                        question,
                        expression: expression.span,
                    });
                propagation_chain += 1;
                continue;
            }
            if self.consume_punctuation('.') {
                if !self.check_depth(1 + expression_depth(&expression), self.previous().span) {
                    return None;
                }
                let field = self.expect_identifier("field name")?;
                expression = Expression {
                    span: Span {
                        end: self.previous().span.end,
                        ..expression.span
                    },
                    kind: ExpressionKind::FieldAccess {
                        receiver: Box::new(expression),
                        field,
                    },
                };
                continue;
            }
            if self.consume_punctuation('[') {
                let delimiter = self.previous().span;
                let index = self.expression()?;
                self.expect_punctuation(']');
                if !self.check_depth(
                    1 + expression_depth(&expression).max(expression_depth(&index)),
                    delimiter,
                ) {
                    return None;
                }
                expression = Expression {
                    span: Span {
                        end: self.previous().span.end,
                        ..expression.span
                    },
                    kind: ExpressionKind::Index {
                        target: Box::new(expression),
                        index: Box::new(index),
                    },
                };
                continue;
            }
            if self.consume_punctuation('(') {
                let mut arguments = Vec::new();
                while !self.check_punctuation(')') && !self.at_eof() {
                    arguments.push(self.expression()?);
                    if !self.consume_punctuation(',') {
                        break;
                    }
                }
                self.expect_punctuation(')');
                let depth = 1 + arguments
                    .iter()
                    .map(expression_depth)
                    .chain(std::iter::once(expression_depth(&expression)))
                    .max()
                    .unwrap_or(0);
                if !self.check_depth(depth, token.span) {
                    return None;
                }
                expression = Expression {
                    span: Span {
                        end: self.previous().span.end,
                        ..expression.span
                    },
                    kind: ExpressionKind::Call {
                        callee: Box::new(expression),
                        arguments,
                    },
                };
                continue;
            }
            break;
        }
        Some(expression)
    }

    fn synchronize_declaration(&mut self, in_module: bool) {
        // The caller has already diagnosed this token. Always consume it so
        // recovery makes progress, then preserve the next declaration boundary.
        self.advance();
        while !self.at_eof() {
            if self.check_keyword("fn")
                || self.check_keyword("export")
                || self.check_keyword("struct")
                || self.check_keyword("type")
                || (!in_module && self.check_keyword("mod"))
                || (in_module && self.check_punctuation('}'))
            {
                return;
            }
            self.advance();
        }
    }

    fn synchronize_statement(&mut self, statement_start: usize) {
        // A failed statement may already have consumed its prefix. Keep the
        // next unambiguous statement keyword, but never retry the same token.
        if self.position == statement_start && !self.check_punctuation('}') {
            self.advance();
        }
        while !self.at_eof() && !self.check_punctuation('}') {
            if self.consume_punctuation(';') {
                break;
            }
            if self.check_keyword("let")
                || self.check_keyword("return")
                || self.check_keyword("if")
                || self.check_keyword("while")
            {
                break;
            }
            self.advance();
        }
    }

    fn expect_identifier(&mut self, description: &str) -> Option<String> {
        match self.peek().kind.clone() {
            TokenKind::Identifier(name) => {
                self.advance();
                Some(name)
            }
            _ => {
                self.error("E2002", format!("expected {description}"));
                None
            }
        }
    }

    fn generic_local_annotation(&mut self) -> Option<(String, Span, bool)> {
        let mut name = String::new();
        let mut assigned = false;
        let span = self.generic_local_type(1, &mut name, &mut assigned)?;
        Some((name, span, assigned))
    }
    fn generic_local_type(
        &mut self,
        depth: usize,
        out: &mut String,
        assigned: &mut bool,
    ) -> Option<Span> {
        if depth > super::limits::MAX_STRUCTURAL_DEPTH {
            self.depth_error(self.peek().span);
            return None;
        }
        let mut span = self.peek().span;
        if self.consume_punctuation('[') {
            out.push('[');
            self.generic_local_type(depth + 1, out, assigned)?;
            span.end = self.expect_punctuation(']')?.end;
            out.push(']');
            return Some(span);
        }
        out.push_str(&self.expect_identifier("type name")?);
        while self.consume_operator("::") {
            out.push_str("::");
            out.push_str(&self.expect_identifier("type member name")?);
        }
        span.end = self.previous().span.end;
        if self.consume_operator("<") {
            out.push('<');
            loop {
                self.generic_local_type(depth + 1, out, assigned)?;
                if self.consume_operator(">") {
                    span.end = self.previous().span.end;
                    out.push('>');
                    break;
                }
                if matches!(self.peek().kind, TokenKind::Operator(">=")) && depth == 1 {
                    let token = self.advance();
                    span.end = token.span.start + 1;
                    out.push('>');
                    *assigned = true;
                    break;
                }
                self.expect_punctuation(',')?;
                out.push(',');
            }
        }
        Some(span)
    }
    fn expect_type_name(&mut self) -> Option<String> {
        let mut arrays = 0;
        while self.consume_punctuation('[') {
            arrays += 1;
            if arrays >= super::limits::MAX_STRUCTURAL_DEPTH {
                self.depth_error(self.previous().span);
                return None;
            }
        }
        let mut parts = vec![self.expect_identifier("type name")?];
        while self.consume_operator("::") {
            parts.push(self.expect_identifier("type member name")?);
        }
        for _ in 0..arrays {
            self.expect_punctuation(']')?;
        }
        Some(format!(
            "{}{}{}",
            "[".repeat(arrays),
            parts.join("::"),
            "]".repeat(arrays)
        ))
    }

    fn expect_keyword(&mut self, keyword: &'static str) -> Option<Token> {
        if self.check_keyword(keyword) {
            Some(self.advance())
        } else {
            self.error("E2003", format!("expected keyword `{keyword}`"));
            None
        }
    }

    fn expect_operator(&mut self, operator: &'static str) {
        if !self.consume_operator(operator) {
            self.error("E2004", format!("expected operator `{operator}`"));
        }
    }

    fn expect_punctuation(&mut self, punctuation: char) -> Option<Span> {
        if self.check_punctuation(punctuation) {
            return Some(self.advance().span);
        }
        self.error("E2005", format!("expected `{punctuation}`"));
        None
    }

    fn consume_keyword(&mut self, keyword: &'static str) -> bool {
        if self.check_keyword(keyword) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn consume_operator(&mut self, operator: &'static str) -> bool {
        if matches!(self.peek().kind, TokenKind::Operator(value) if value == operator) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn consume_punctuation(&mut self, punctuation: char) -> bool {
        if self.check_punctuation(punctuation) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn check_keyword(&self, keyword: &str) -> bool {
        matches!(self.peek().kind, TokenKind::Keyword(value) if value == keyword)
    }

    fn check_punctuation(&self, punctuation: char) -> bool {
        self.peek().kind == TokenKind::Punctuation(punctuation)
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.position.min(self.tokens.len().saturating_sub(1))]
    }

    fn previous(&self) -> &Token {
        &self.tokens[self.position.saturating_sub(1)]
    }

    fn advance(&mut self) -> Token {
        let token = self.peek().clone();
        if !self.at_eof() {
            self.position += 1;
        }
        token
    }

    fn at_eof(&self) -> bool {
        self.peek().kind == TokenKind::Eof
    }

    fn error(&mut self, code: &'static str, message: impl Into<String>) {
        if self.depth_exceeded {
            return;
        }
        if self.diagnostics.items.len() >= self.max_diagnostics {
            return;
        }
        if self.diagnostics.items.len() == self.max_diagnostics - 1 {
            self.diagnostics.push_bounded(Diagnostic {
                source_file: None,
                severity: Severity::Error,
                code: "E2008",
                message: format!(
                    "parser diagnostic limit of {} reached",
                    self.max_diagnostics
                ),
                span: self.peek().span,
            });
            self.position = self.tokens.len() - 1;
            return;
        }
        self.diagnostics.push_bounded(Diagnostic {
            source_file: None,
            severity: Severity::Error,
            code,
            message: message.into(),
            span: self.peek().span,
        });
    }

    fn check_depth(&mut self, depth: usize, span: Span) -> bool {
        if depth <= super::limits::MAX_STRUCTURAL_DEPTH {
            return true;
        }
        self.depth_error(span);
        false
    }

    fn depth_error(&mut self, span: Span) {
        self.diagnostics.items.clear();
        self.diagnostics.push_bounded(Diagnostic {
            source_file: None,
            severity: Severity::Error,
            code: "E2007",
            message: super::limits::depth_message(),
            span,
        });
        self.depth_exceeded = true;
        self.position = self.tokens.len() - 1;
    }
}

fn expression_depth(expression: &Expression) -> usize {
    let mut pending = vec![(expression, 1)];
    let mut maximum = 0;
    while let Some((expression, depth)) = pending.pop() {
        maximum = maximum.max(depth);
        match &expression.kind {
            ExpressionKind::Binary { left, right, .. } => {
                pending.push((left, depth + 1));
                pending.push((right, depth + 1));
            }
            ExpressionKind::Call { callee, arguments } => {
                pending.push((callee, depth + 1));
                pending.extend(arguments.iter().map(|argument| (argument, depth + 1)));
            }
            ExpressionKind::FieldAccess { receiver, .. } => {
                pending.push((receiver, depth + 1));
            }
            ExpressionKind::StructLiteral { fields, .. } => {
                pending.extend(fields.iter().map(|(_, value)| (value, depth + 1)));
            }
            ExpressionKind::ArrayLiteral(items) => {
                pending.extend(items.iter().map(|value| (value, depth + 1)));
            }
            ExpressionKind::Index { target, index } => {
                pending.push((target, depth + 1));
                pending.push((index, depth + 1));
            }
            _ => {}
        }
    }
    maximum
}

fn precedence(operator: &str) -> u8 {
    match operator {
        "||" => 1,
        "&&" => 2,
        "==" | "!=" | "<" | "<=" | ">" | ">=" => 3,
        "+" | "-" => 4,
        "*" | "/" => 5,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_index_statement_is_not_reparsed_as_a_second_expression() {
        for (statement, code) in [("items[;", "E2001"), ("items[0;", "E2005")] {
            let source = format!("fn main() {{ {statement} let later = ; }}");
            let errors = Parser::new().parse_source(&source).unwrap_err();
            assert_eq!(errors.items.len(), 2, "{source}: {:?}", errors.items);
            assert_eq!(errors.items[0].code, code);
            assert_eq!(errors.items[1].code, "E2001");
            assert!(errors.items[1].span.start > source.find("let later").unwrap());
        }
    }

    #[test]
    fn clean_index_probes_preserve_reads_and_assignments() {
        let program = Parser::new()
            .parse_source(
                "fn main() { let mut items = [1]; items[0]; items[0] + 2; items[0] = 3; }",
            )
            .expect("valid indexed expressions and assignment");
        assert_eq!(program.functions[0].body.len(), 4);
        assert!(matches!(
            program.functions[0].body[1],
            Statement::Expression(_)
        ));
        assert!(matches!(
            program.functions[0].body[2],
            Statement::Expression(_)
        ));
        assert!(matches!(
            program.functions[0].body[3],
            Statement::Assign { .. }
        ));
    }

    #[test]
    fn nested_statement_recovery_preserves_else_and_following_statements() {
        let source = "fn main() { if true { let first = ; let second = ; } else { let third = ; } let fourth = ; } fn later() {}";
        let errors = Parser::new().parse_source(source).unwrap_err();
        assert_eq!(errors.items.len(), 4, "{:?}", errors.items);
        assert!(errors.items.iter().all(|error| error.code == "E2001"));
        for (error, name) in errors
            .items
            .iter()
            .zip(["first", "second", "third", "fourth"])
        {
            let start = source.find(name).unwrap();
            assert_eq!(error.span.start, start + source[start..].find(';').unwrap());
        }
    }

    #[test]
    fn statement_recovery_preserves_next_keyword_without_a_semicolon() {
        let source = "fn main() { let first = let second = ; while true { let third = return; } }";
        let errors = Parser::new().parse_source(source).unwrap_err();
        assert_eq!(errors.items.len(), 3, "{:?}", errors.items);
        assert!(errors.items.iter().all(|error| error.code == "E2001"));
        assert_eq!(
            errors.items[0].span.start,
            source.find("let second").unwrap()
        );
        assert_eq!(errors.items[2].span.start, source.find("return").unwrap());
    }

    #[test]
    fn declaration_recovery_skips_noise_but_checks_later_functions() {
        let source = "stray tokens + 1; fn broken() { let x = ; } fn valid() {}";
        let errors = Parser::new().parse_source(source).unwrap_err();
        assert_eq!(
            errors
                .items
                .iter()
                .filter(|error| error.code == "E2000")
                .count(),
            1
        );
        assert!(errors
            .items
            .iter()
            .any(|error| error.span.start > source.find("fn broken").unwrap()));
        assert!(errors.items.len() <= 3, "{:?}", errors.items);
    }

    #[test]
    fn module_declaration_recovery_preserves_closing_brace_and_following_module() {
        let source =
            "mod first { stray tokens + 1; } mod second { more invalid tokens; } fn main() {}";
        let errors = Parser::new().parse_source(source).unwrap_err();
        assert_eq!(errors.items.len(), 2, "{:?}", errors.items);
        assert!(errors.items.iter().all(|error| error.code == "E2000"));
        assert_eq!(errors.items[0].span.start, source.find("stray").unwrap());
        assert_eq!(errors.items[1].span.start, source.find("more").unwrap());
    }

    #[test]
    fn mixed_blocks_and_else_chains_share_one_statement_depth_budget() {
        for (blocks, accepted) in [(63, true), (64, false)] {
            let source = format!(
                "fn main() {{ {}{}print(1); {} }}",
                "while (false) {".repeat(blocks),
                "if (false) {} else ".repeat(64),
                "}".repeat(blocks)
            );
            let result = Parser::new().parse_source(&source);
            if accepted {
                assert!(result.is_ok());
            } else {
                let errors = result.unwrap_err();
                assert_eq!(errors.items.len(), 1);
                assert_eq!(errors.items[0].code, "E2007");
            }
        }
    }

    #[test]
    fn else_chains_cannot_bypass_structural_depth() {
        for count in [127, 128, 129] {
            let source = format!(
                "fn main() {{ {}print(1); }}",
                "if (false) {} else ".repeat(count)
            );
            let result = Parser::new().parse_source(&source);
            if count == 127 {
                let program = result.expect("boundary chain must parse");
                assert!(crate::compiler::semantic::SemanticAnalyzer::new()
                    .analyze(&program)
                    .is_ok());
            } else {
                let errors = result.expect_err("else chains must respect the existing depth limit");
                assert_eq!(errors.items.len(), 1);
                assert_eq!(errors.items[0].code, "E2007");
            }
        }
    }

    #[test]
    fn compound_expression_and_block_depth_cannot_bypass_limits() {
        for (source, accepted) in [
            (
                format!("fn main() {{ {}1{} }}", "[".repeat(127), "]".repeat(127)),
                true,
            ),
            (
                format!("fn main() {{ {}1{} }}", "[".repeat(128), "]".repeat(128)),
                false,
            ),
            (
                format!("fn main() {{ root{} }}", ".field".repeat(127)),
                true,
            ),
            (
                format!("fn main() {{ root{} }}", ".field".repeat(128)),
                false,
            ),
            (format!("fn main() {{ root{} }}", "[0]".repeat(127)), true),
            (format!("fn main() {{ root{} }}", "[0]".repeat(128)), false),
            (
                format!(
                    "fn main() {{ {}print(1) {} }}",
                    "if (true) {".repeat(127),
                    "}".repeat(127)
                ),
                true,
            ),
            (
                format!(
                    "fn main() {{ {}print(1) {} }}",
                    "if (true) {".repeat(128),
                    "}".repeat(128)
                ),
                false,
            ),
        ] {
            let result = Parser::new().parse_source(&source);
            if accepted {
                assert!(result.is_ok(), "{result:?}");
            } else {
                let errors = result.expect_err("over-depth source must be rejected by parser");
                assert_eq!(errors.items.len(), 1);
                assert_eq!(errors.items[0].code, "E2007");
            }
        }
    }

    #[test]
    fn parses_explicit_record_exports_and_rejects_malformed_fields() {
        let program = Parser::new()
            .parse_source(
                "mod geometry { export struct Point { x: Float } struct Hidden { x: Int } }",
            )
            .unwrap();
        assert!(program.modules[0].struct_declarations[0].is_exported);
        assert!(!program.modules[0].struct_declarations[1].is_exported);
        for source in [
            "mod geometry { export struct { x: Float } }",
            "mod geometry { export struct Point { x Float } }",
            "mod geometry { export struct Point { x: } }",
        ] {
            assert!(Parser::new().parse_source(source).is_err(), "{source}");
        }
    }

    #[test]
    fn structural_depth_boundaries_are_enforced() {
        for (expression, accepted) in [
            (format!("{}1{}", "(".repeat(128), ")".repeat(128)), true),
            (format!("{}1{}", "(".repeat(129), ")".repeat(129)), false),
            (vec!["1"; 128].join(" + "), true),
            (vec!["1"; 129].join(" + "), false),
            (format!("{}1{}", "f(".repeat(127), ")".repeat(127)), true),
            (format!("{}1{}", "f(".repeat(128), ")".repeat(128)), false),
            (format!("f({})", vec!["1"; 1024].join(",")), true),
        ] {
            let source = format!("fn main() {{ {expression}; }}");
            let result = Parser::new().parse_source(&source);
            if accepted {
                assert!(result.is_ok(), "{result:?}");
            } else {
                let diagnostics = result.unwrap_err();
                assert_eq!(diagnostics.items.len(), 1);
                assert_eq!(diagnostics.items[0].code, "E2007");
                assert!(diagnostics.items[0].span.end <= source.len());
            }
        }
    }

    #[test]
    fn boundary_depths_survive_analysis_lowering_and_execution() {
        for expression in [
            format!("{}1{}", "(".repeat(128), ")".repeat(128)),
            vec!["1"; 128].join("+"),
            format!("{}1{}", "f(".repeat(127), ")".repeat(127)),
        ] {
            let source =
                format!("fn f(x: Int) -> Int {{ return x }} fn main() {{ let x = {expression}; }}");
            let program = Parser::new().parse_source(&source).unwrap();
            let ir = crate::compiler::ir::lower_program(&program).unwrap();
            assert!(crate::compiler::interpreter::run(&ir).unwrap().is_empty());
        }
    }

    #[test]
    fn retains_nested_expression_ranges() {
        fn collect<'a>(expression: &Expression, source: &'a str, spans: &mut Vec<&'a str>) {
            let span = expression.span;
            spans.push(&source[span.start..span.end]);
            let prefix = &source[..span.start];
            assert_eq!(span.line, prefix.chars().filter(|ch| *ch == '\n').count());
            assert_eq!(
                span.column,
                prefix.rsplit('\n').next().unwrap().chars().count()
            );
            match &expression.kind {
                ExpressionKind::Call { callee, arguments } => {
                    collect(callee, source, spans);
                    for argument in arguments {
                        collect(argument, source, spans);
                    }
                }
                ExpressionKind::Binary { left, right, .. } => {
                    collect(left, source, spans);
                    collect(right, source, spans);
                }
                _ => {}
            }
        }
        let source =
            "fn main() {\r\n  std::print(\"é\\n\", ((1 +\n 2 * 3)), true, false, 4.5, value);\n}";
        let program = Parser::new().parse_source(source).unwrap();
        let Statement::Expression(expression) = &program.functions[0].body[0] else {
            panic!("expected expression statement");
        };
        let mut spans = Vec::new();
        collect(expression, source, &mut spans);
        assert_eq!(
            spans,
            vec![
                "std::print(\"é\\n\", ((1 +\n 2 * 3)), true, false, 4.5, value)",
                "std::print",
                "\"é\\n\"",
                "((1 +\n 2 * 3))",
                "1",
                "2 * 3",
                "2",
                "3",
                "true",
                "false",
                "4.5",
                "value",
            ]
        );
    }

    #[test]
    fn rejects_empty_token_stream() {
        let errors = Parser::new().parse_tokens(&[]).expect_err("missing EOF");
        assert_eq!(errors.items[0].code, "E2006");
    }

    #[test]
    fn rejects_missing_or_embedded_eof() {
        let tokens = Lexer::new().tokenize("fn main() {}").unwrap();
        let errors = Parser::new()
            .parse_tokens(&tokens[..tokens.len() - 1])
            .expect_err("missing EOF");
        assert_eq!(errors.items[0].code, "E2006");
        assert_eq!(errors.items[0].span, tokens[tokens.len() - 2].span);
        let mut embedded = tokens.clone();
        embedded.insert(0, tokens.last().unwrap().clone());
        let errors = Parser::new()
            .parse_tokens(&embedded)
            .expect_err("early EOF must not hide trailing tokens");
        assert_eq!(errors.items[0].code, "E2006");
        assert_eq!(errors.items[0].span, embedded[0].span);
    }

    #[test]
    fn accepts_eof_only_token_stream() {
        let tokens = Lexer::new().tokenize("").unwrap();
        let program = Parser::new().parse_tokens(&tokens).unwrap();
        assert!(program.functions.is_empty());
        assert!(program.modules.is_empty());
    }

    #[test]
    fn parses_function_and_call() {
        let program = Parser::new()
            .parse_source("fn main() { let message = \"hi\"; print(message) }")
            .expect("source should parse");
        assert_eq!(program.functions.len(), 1);
        assert_eq!(program.functions[0].name, "main");
        assert_eq!(program.functions[0].body.len(), 2);
    }

    #[test]
    fn parses_mutable_bindings_and_assignments() {
        let program = Parser::new()
            .parse_source("fn main() { let mut items = [1, 2]; items[0] = 3; items = [4]; }")
            .expect("source should parse");
        assert!(matches!(
            &program.functions[0].body[0],
            Statement::Let {
                name,
                is_mutable: true,
                ..
            } if name == "items"
        ));
        assert!(matches!(
            &program.functions[0].body[1],
            Statement::Assign { target, .. }
                if matches!(&target.kind, ExpressionKind::Index { .. })
        ));
        assert!(matches!(
            &program.functions[0].body[2],
            Statement::Assign { target, .. }
                if matches!(&target.kind, ExpressionKind::Identifier(name) if name == "items")
        ));
    }

    #[test]
    fn record_annotation_spans_exclude_field_names_and_include_qualified_types() {
        let source = "// λ\r\nstruct Record { first: Int, second: lib::module::Record }";
        let program = Parser::new().parse_source(source).unwrap();
        let fields = &program.struct_declarations[0].fields;
        for (field, annotation) in fields.iter().zip(["Int", "lib::module::Record"]) {
            let span = field.type_span.unwrap();
            assert_eq!(&source[span.start..span.end], annotation);
            assert!(source[field.span.start..field.span.end].starts_with(&field.name));
            assert_eq!(span.line, 1);
        }
    }

    #[test]
    fn preserves_missing_parameter_annotation_for_diagnostics() {
        let source = "fn helper(value, typed: Int) {}";
        let program = Parser::new()
            .parse_source(source)
            .expect("recoverable declaration");
        let parameters = &program.functions[0].parameters;
        assert_eq!(parameters[0].type_name, None);
        assert_eq!(parameters[0].type_span, None);
        assert_eq!(program.functions[0].return_type_span, None);
        assert_eq!(parameters[1].type_name.as_deref(), Some("Int"));
        let type_span = parameters[1].type_span.unwrap();
        assert_eq!(&source[type_span.start..type_span.end], "Int");
        let span = parameters[0].span;
        assert_eq!(&source[span.start..span.end], "value");
    }

    #[test]
    fn parses_parameters_and_precedence() {
        let program = Parser::new()
            .parse_source("fn add(a: Int, b: Int) -> Int { return a + b * 2 }")
            .expect("source should parse");
        assert_eq!(program.functions[0].parameters.len(), 2);
        assert_eq!(program.functions[0].return_type.as_deref(), Some("Int"));
        assert!(matches!(
            program.functions[0].body[0],
            Statement::Return { .. }
        ));
    }

    #[test]
    fn parses_logical_operators_with_boolean_precedence() {
        let program = Parser::new()
            .parse_source("fn main() { true || false && true == false }")
            .expect("logical expression should parse");
        let Statement::Expression(expression) = &program.functions[0].body[0] else {
            panic!("expected expression statement");
        };
        let ExpressionKind::Binary {
            operator, right, ..
        } = &expression.kind
        else {
            panic!("expected logical-or expression");
        };
        assert_eq!(operator, "||");
        let ExpressionKind::Binary {
            operator, right, ..
        } = &right.kind
        else {
            panic!("expected logical-and expression");
        };
        assert_eq!(operator, "&&");
        assert!(matches!(
            right.kind,
            ExpressionKind::Binary { ref operator, .. } if operator == "=="
        ));
    }

    #[test]
    fn parses_package_qualified_calls_and_rejects_incomplete_paths() {
        let source = "// λ\r\nfn main() { utilities::arithmetic::square(7); }";
        let program = Parser::new().parse_source(source).unwrap();
        let Statement::Expression(expression) = &program.functions[0].body[0] else {
            panic!("expected call")
        };
        let ExpressionKind::Call { callee, .. } = &expression.kind else {
            panic!("expected call")
        };
        assert_eq!(
            &source[callee.span.start..callee.span.end],
            "utilities::arithmetic::square"
        );
        assert!(
            matches!(&callee.kind, ExpressionKind::QualifiedName { path } if path == &["utilities", "arithmetic", "square"])
        );
        for path in [
            "utilities::",
            "utilities::::square",
            "utilities::arithmetic::",
            "utilities::7",
        ] {
            assert!(
                Parser::new()
                    .parse_source(&format!("fn main() {{ {path}(); }}"))
                    .is_err(),
                "{path}"
            );
        }
    }

    #[test]
    fn parses_module_functions_and_qualified_calls() {
        let program = Parser::new()
            .parse_source(
                "mod math { export fn add(a: Int, b: Int) -> Int { return a + b } } fn main() { print(math::add(2, 3)) }",
            )
            .expect("source should parse");
        assert_eq!(program.modules.len(), 1);
        assert_eq!(program.modules[0].name, "math");
        assert_eq!(program.modules[0].functions[0].name, "add");
        assert_eq!(program.functions[0].name, "main");
    }

    #[test]
    fn parses_std_namespace_calls() {
        let program = Parser::new()
            .parse_source("fn main() { std::println(42) }")
            .expect("source should parse");
        assert!(matches!(
            &program.functions[0].body[0],
            Statement::Expression(Expression { kind: ExpressionKind::Call { callee, .. }, .. })
                if matches!(&callee.kind, ExpressionKind::QualifiedName { path } if path == &["std".to_owned(), "println".to_owned()])
        ));
    }

    #[test]
    fn reports_invalid_top_level_syntax() {
        let diagnostics = Parser::new()
            .parse_source("let value = 1")
            .expect_err("source should fail");
        assert_eq!(diagnostics.items[0].code, "E2000");
    }
}

#[cfg(test)]
mod generic_call_adapter_tests {
    use super::*;
    #[test]
    fn speculative_index_fallback_keeps_one_original_call_range_and_legacy_stays_strict() {
        let source = "{xs[index::<T>()];}";
        let tokens = Lexer::new().tokenize(source).unwrap();
        let (body, used, calls, _matches) = Parser::new()
            .parse_generic_block_prefix(&tokens, 8)
            .unwrap();
        assert_eq!(body.len(), 1);
        assert_eq!(used, tokens.len() - 1);
        assert_eq!(calls.len(), 1);
        assert_eq!(&source[calls[0].1.start..calls[0].1.end], "::<T>");
        for statement in body {
            if let Statement::Expression(expression) = statement {
                expression.drop_iterative();
            }
        }
        assert!(Parser::new().parse_block_prefix(&tokens, 8).is_err());
        assert!(Parser::new()
            .parse_source("fn main(){identity::<Int>(1);}")
            .is_err());
    }
}
