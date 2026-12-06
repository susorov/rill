//! Source parsing and syntax diagnostics.
//!
//! Builds owned syntax trees for declarations, print calls, and conditionals.
//! Name resolution and type checking are left to the compiler.

use std::fmt;

use crate::ast::{BinaryOperator, Expression, ExpressionKind, Program, Statement, UnaryOperator};
use crate::lexer::{LexError, tokenize};
use crate::span::Span;
use crate::token::{Delimiter, Keyword, LiteralKind, Operator, Token, TokenKind};

/// A lexical or parsing failure and its source location.
#[derive(Debug, PartialEq, Eq)]
pub struct ParseError {
    /// Human-readable description of the failure.
    pub message: String,
    /// Offending token or literal's byte range; empty at unexpected EOF.
    /// Lexical errors retain the lexer's span.
    pub span: Span,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ParseError {}

impl From<LexError> for ParseError {
    fn from(error: LexError) -> Self {
        Self {
            message: error.to_string(),
            span: error.span,
        }
    }
}

/// Parse source text into an owned syntax tree with byte spans.
/// Empty input and blank lines are allowed; the final newline is optional.
///
/// # Errors
///
/// Tokenization runs first and preserves lexical error messages and spans.
/// Parsing then stops at the first syntax or numeric-range error, returning no partial tree.
pub fn parse(source: &str) -> Result<Program, ParseError> {
    let tokens = tokenize(source)?;

    Parser {
        source,
        tokens: &tokens,
        pos: 0,
    }
    .parse_program()
}

struct Parser<'a> {
    source: &'a str,
    tokens: &'a [Token],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn parse_program(&mut self) -> Result<Program, ParseError> {
        let statements =
            self.parse_statements(TokenKind::Eof, "expected a newline or end of file")?;
        Ok(Program { statements })
    }

    fn parse_statements(
        &mut self,
        end: TokenKind,
        separator_error: &str,
    ) -> Result<Vec<Statement>, ParseError> {
        let mut statements = Vec::new();

        loop {
            let has_separator = self.at(TokenKind::Newline);
            self.pos = self.next_non_newline_pos();

            if self.at(end) || self.at(TokenKind::Eof) {
                return Ok(statements);
            }
            if !statements.is_empty() && !has_separator {
                return Err(self.error(separator_error));
            }
            statements.push(self.parse_statement()?);
        }
    }

    fn parse_statement(&mut self) -> Result<Statement, ParseError> {
        match self.current().kind {
            TokenKind::Keyword(Keyword::Let) => self.parse_let_statement(),
            TokenKind::Keyword(Keyword::Print) => self.parse_print_statement(),
            TokenKind::Keyword(Keyword::If) => self.parse_if_statement(),
            TokenKind::Keyword(Keyword::Else) => {
                Err(self.error("unexpected 'else' without a matching 'if'"))
            }
            _ => Err(self.error("expected a statement")),
        }
    }

    fn parse_let_statement(&mut self) -> Result<Statement, ParseError> {
        let start = self.bump().span.start;
        let name = self.expect(TokenKind::Identifier, "expected an identifier")?;
        let name = self.lexeme(name).to_owned();

        self.expect(TokenKind::Operator(Operator::Assign), "expected '='")?;

        let value = self.parse_expression()?;
        let span = Span::new(start, value.span.end);

        Ok(Statement::Let { name, value, span })
    }

    fn parse_print_statement(&mut self) -> Result<Statement, ParseError> {
        let start = self.bump().span.start;

        self.expect(
            TokenKind::Delimiter(Delimiter::LeftParenthesis),
            "expected '('",
        )?;

        let right_paren = TokenKind::Delimiter(Delimiter::RightParenthesis);
        let value = if self.at(right_paren) {
            None
        } else {
            Some(self.parse_expression()?)
        };

        let end = self.expect(right_paren, "expected ')'")?.span.end;

        Ok(Statement::Print {
            value,
            span: Span::new(start, end),
        })
    }

    fn parse_if_statement(&mut self) -> Result<Statement, ParseError> {
        let start = self.bump().span.start;

        self.expect(
            TokenKind::Delimiter(Delimiter::LeftParenthesis),
            "expected '('",
        )?;
        let condition = self.parse_expression()?;
        self.expect(
            TokenKind::Delimiter(Delimiter::RightParenthesis),
            "expected ')'",
        )?;
        let (then_branch, then_end) = self.parse_block()?;

        // A newline after the block separates statements unless an `else` follows.
        let next = self.next_non_newline_pos();
        let (else_branch, end) = if self.tokens[next].kind == TokenKind::Keyword(Keyword::Else) {
            self.pos = next;
            self.bump();

            let (statements, end) = self.parse_block()?;
            (Some(statements), end)
        } else {
            (None, then_end)
        };

        Ok(Statement::If {
            condition,
            then_branch,
            else_branch,
            span: Span::new(start, end),
        })
    }

    fn parse_block(&mut self) -> Result<(Vec<Statement>, usize), ParseError> {
        self.pos = self.next_non_newline_pos();
        self.expect(TokenKind::Delimiter(Delimiter::LeftBrace), "expected '{'")?;

        let statements = self.parse_statements(
            TokenKind::Delimiter(Delimiter::RightBrace),
            "expected a newline or '}'",
        )?;
        let end = self
            .expect(TokenKind::Delimiter(Delimiter::RightBrace), "expected '}'")?
            .span
            .end;

        Ok((statements, end))
    }

    fn parse_expression(&mut self) -> Result<Expression, ParseError> {
        let mut left = self.parse_and_expression()?;

        while self.at(TokenKind::Operator(Operator::Or)) {
            self.bump();
            let right = self.parse_and_expression()?;
            left = binary_expression(left, BinaryOperator::Or, right);
        }

        Ok(left)
    }

    fn parse_and_expression(&mut self) -> Result<Expression, ParseError> {
        let mut left = self.parse_comparison_expression()?;

        while self.at(TokenKind::Operator(Operator::And)) {
            self.bump();
            let right = self.parse_comparison_expression()?;
            left = binary_expression(left, BinaryOperator::And, right);
        }

        Ok(left)
    }

    fn parse_comparison_expression(&mut self) -> Result<Expression, ParseError> {
        let left = self.parse_arithmetic_expression(0)?;

        let operator = match self.current().kind {
            TokenKind::Operator(operator) => comparison_operator(operator),
            _ => None,
        };
        let Some(operator) = operator else {
            return Ok(left);
        };

        self.bump();
        let right = self.parse_arithmetic_expression(0)?;
        Ok(binary_expression(left, operator, right))
    }

    fn parse_arithmetic_expression(
        &mut self,
        minimum_precedence: u8,
    ) -> Result<Expression, ParseError> {
        let mut left = self.parse_unary_expression()?;

        while let Some((operator, precedence)) = arithmetic_operator(self.current().kind) {
            if precedence < minimum_precedence {
                break;
            }

            self.bump();
            let right = self.parse_arithmetic_expression(precedence + 1)?;
            left = binary_expression(left, operator, right);
        }

        Ok(left)
    }

    fn parse_unary_expression(&mut self) -> Result<Expression, ParseError> {
        if self.at(TokenKind::Operator(Operator::Not)) {
            let start = self.bump().span.start;
            let operand = self.parse_unary_expression()?;
            let span = Span::new(start, operand.span.end);
            return Ok(Expression {
                kind: ExpressionKind::Unary {
                    operator: UnaryOperator::Not,
                    operand: Box::new(operand),
                },
                span,
            });
        }

        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Expression, ParseError> {
        if self.at(TokenKind::Delimiter(Delimiter::LeftParenthesis)) {
            let start = self.bump().span.start;
            let mut expression = self.parse_expression()?;
            let end = self
                .expect(
                    TokenKind::Delimiter(Delimiter::RightParenthesis),
                    "expected ')'",
                )?
                .span
                .end;
            expression.span = Span::new(start, end);
            return Ok(expression);
        }

        let start = self.current().span.start;
        if self.at(TokenKind::Operator(Operator::Minus)) {
            let minus = self.bump();
            if self.current().span.start != minus.span.end
                || !matches!(
                    self.current().kind,
                    TokenKind::Literal(LiteralKind::Integer | LiteralKind::Float)
                )
            {
                return Err(ParseError {
                    message: "expected a numeric literal immediately after '-'".into(),
                    span: minus.span,
                });
            }
        }
        let token = self.current();
        let span = Span::new(start, token.span.end);
        let text = &self.source[span.start..span.end];

        let kind = match token.kind {
            TokenKind::Literal(LiteralKind::Integer) => {
                let value = text.parse::<i64>().map_err(|_| ParseError {
                    message: "integer literal is out of range for i64".into(),
                    span,
                })?;
                ExpressionKind::Integer(value)
            }
            TokenKind::Literal(LiteralKind::Float) => match text.parse::<f64>() {
                Ok(value) if value.is_finite() => ExpressionKind::Float(value),
                _ => {
                    return Err(ParseError {
                        message: "float literal is out of range for f64".into(),
                        span,
                    });
                }
            },
            TokenKind::Literal(LiteralKind::Boolean) => {
                let value = text
                    .parse::<bool>()
                    .map_err(|_| self.error("bool literal should be true or false"))?;
                ExpressionKind::Boolean(value)
            }
            TokenKind::Literal(LiteralKind::String) => {
                ExpressionKind::String(text[1..text.len() - 1].to_owned())
            }
            TokenKind::Identifier => ExpressionKind::Identifier(text.to_owned()),
            _ => return Err(self.error("expected an expression")),
        };

        self.bump();
        Ok(Expression { kind, span })
    }

    fn current(&self) -> &'a Token {
        self.tokens.get(self.pos).expect("lexer always appends EOF")
    }

    fn at(&self, kind: TokenKind) -> bool {
        self.current().kind == kind
    }

    /// EOF stays current so repeated reads can report its zero-width span.
    fn bump(&mut self) -> &'a Token {
        let token = self.current();
        if token.kind != TokenKind::Eof {
            self.pos += 1;
        }
        token
    }

    fn next_non_newline_pos(&self) -> usize {
        let mut pos = self.pos;
        while self.tokens[pos].kind == TokenKind::Newline {
            pos += 1;
        }
        pos
    }

    fn expect(&mut self, kind: TokenKind, message: &str) -> Result<&'a Token, ParseError> {
        if !self.at(kind) {
            return Err(self.error(message));
        }
        Ok(self.bump())
    }

    fn lexeme(&self, token: &Token) -> &'a str {
        &self.source[token.span.start..token.span.end]
    }

    fn error(&self, message: &str) -> ParseError {
        ParseError {
            message: message.to_owned(),
            span: self.current().span,
        }
    }
}

fn arithmetic_operator(kind: TokenKind) -> Option<(BinaryOperator, u8)> {
    match kind {
        TokenKind::Operator(Operator::Plus) => Some((BinaryOperator::Add, 1)),
        TokenKind::Operator(Operator::Minus) => Some((BinaryOperator::Subtract, 1)),
        TokenKind::Operator(Operator::Star) => Some((BinaryOperator::Multiply, 2)),
        TokenKind::Operator(Operator::Slash) => Some((BinaryOperator::Divide, 2)),
        _ => None,
    }
}

fn comparison_operator(operator: Operator) -> Option<BinaryOperator> {
    match operator {
        Operator::Equal => Some(BinaryOperator::Equal),
        Operator::NotEqual => Some(BinaryOperator::NotEqual),
        Operator::GreaterThan => Some(BinaryOperator::GreaterThan),
        Operator::GreaterThanOrEqual => Some(BinaryOperator::GreaterThanOrEqual),
        Operator::LessThan => Some(BinaryOperator::LessThan),
        Operator::LessThanOrEqual => Some(BinaryOperator::LessThanOrEqual),
        _ => None,
    }
}

fn binary_expression(left: Expression, operator: BinaryOperator, right: Expression) -> Expression {
    let span = Span::new(left.span.start, right.span.end);
    Expression {
        kind: ExpressionKind::Binary {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        },
        span,
    }
}
