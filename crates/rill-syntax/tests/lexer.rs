//! Tests for lexer behavior, token spans, and lexical diagnostics.

use rill_syntax::lexer::{LexError, LexErrorKind, tokenize};
use rill_syntax::span::Span;
use rill_syntax::token::{Delimiter, Keyword, LiteralKind, Operator, TokenKind};

#[test]
fn tokenizes_if_else_and_nested_braces_with_spans() {
    for newline in ["\n", "\r\n", "\r"] {
        let source = ["if(true){}else", newline, "if false{{}}"].concat();
        let start = 14 + newline.len();
        let tokens = tokenize(&source).unwrap();

        assert_eq!(
            tokens
                .iter()
                .map(|token| (token.kind, token.span))
                .collect::<Vec<_>>(),
            vec![
                (TokenKind::Keyword(Keyword::If), Span::new(0, 2)),
                (
                    TokenKind::Delimiter(Delimiter::LeftParenthesis),
                    Span::new(2, 3),
                ),
                (TokenKind::Literal(LiteralKind::Boolean), Span::new(3, 7)),
                (
                    TokenKind::Delimiter(Delimiter::RightParenthesis),
                    Span::new(7, 8),
                ),
                (TokenKind::Delimiter(Delimiter::LeftBrace), Span::new(8, 9)),
                (
                    TokenKind::Delimiter(Delimiter::RightBrace),
                    Span::new(9, 10)
                ),
                (TokenKind::Keyword(Keyword::Else), Span::new(10, 14)),
                (TokenKind::Newline, Span::new(14, start)),
                (TokenKind::Keyword(Keyword::If), Span::new(start, start + 2)),
                (
                    TokenKind::Literal(LiteralKind::Boolean),
                    Span::new(start + 3, start + 8),
                ),
                (
                    TokenKind::Delimiter(Delimiter::LeftBrace),
                    Span::new(start + 8, start + 9),
                ),
                (
                    TokenKind::Delimiter(Delimiter::LeftBrace),
                    Span::new(start + 9, start + 10),
                ),
                (
                    TokenKind::Delimiter(Delimiter::RightBrace),
                    Span::new(start + 10, start + 11),
                ),
                (
                    TokenKind::Delimiter(Delimiter::RightBrace),
                    Span::new(start + 11, start + 12),
                ),
                (TokenKind::Eof, Span::new(source.len(), source.len())),
            ],
        );
    }
}

#[test]
fn tokenizes_greater_than_and_greater_than_or_equal() {
    for (source, operator, end) in [
        ("1>2", Operator::GreaterThan, 2),
        ("1>=2", Operator::GreaterThanOrEqual, 3),
        ("1> =2", Operator::GreaterThan, 2),
    ] {
        let tokens = tokenize(source).unwrap();
        assert_eq!(tokens[1].kind, TokenKind::Operator(operator));
        assert_eq!(tokens[1].span, Span::new(1, end));
    }
}

#[test]
fn tokenizes_less_than_and_less_than_or_equal() {
    for (source, operator, end) in [
        ("1<2", Operator::LessThan, 2),
        ("1<=2", Operator::LessThanOrEqual, 3),
        ("1< =2", Operator::LessThan, 2),
    ] {
        let tokens = tokenize(source).unwrap();
        assert_eq!(tokens[1].kind, TokenKind::Operator(operator));
        assert_eq!(tokens[1].span, Span::new(1, end));
    }
}

#[test]
fn tokenizes_float_literals_with_spans() {
    for literal in ["0.0", "-0.0", "3.14", "-0.5", "42.0"] {
        for suffix in ["", ")"] {
            let source = format!("{literal}{suffix}");
            let tokens = tokenize(&source).unwrap();

            let sign = usize::from(literal.starts_with('-'));
            if sign == 1 {
                assert_eq!(tokens[0].kind, TokenKind::Operator(Operator::Minus));
                assert_eq!(tokens[0].span, Span::new(0, 1));
            }
            assert_eq!(tokens[sign].kind, TokenKind::Literal(LiteralKind::Float));
            assert_eq!(tokens[sign].span, Span::new(sign, literal.len()));
            if suffix.is_empty() {
                assert_eq!(tokens.len(), 2 + sign);
            } else {
                assert_eq!(tokens.len(), 3 + sign);
                assert_eq!(
                    tokens[sign + 1].kind,
                    TokenKind::Delimiter(Delimiter::RightParenthesis)
                );
                assert_eq!(
                    tokens[sign + 1].span,
                    Span::new(literal.len(), source.len())
                );
            }
            let eof = tokens.last().unwrap();
            assert_eq!(eof.kind, TokenKind::Eof);
            assert_eq!(eof.span, Span::new(source.len(), source.len()));
        }
    }
}

#[test]
fn rejects_decimal_points_without_a_following_digit() {
    for (literal, end) in [("1.", 2), ("-1.", 3), ("1.a", 2), ("1.\n", 2), ("1..2", 2)] {
        let source = format!("let x = {literal}");

        assert_eq!(
            tokenize(&source).unwrap_err(),
            LexError {
                kind: LexErrorKind::ExpectedDigitAfterDecimalPoint,
                span: Span::new(8 + usize::from(literal.starts_with('-')), 8 + end),
            }
        );
    }
}

#[test]
fn tokenizes_mixed_positive_and_negative_integers_with_spans() {
    let tokens = tokenize("0 -0 7 -7 42 -42").unwrap();

    assert_eq!(
        tokens
            .iter()
            .map(|token| (token.kind, token.span))
            .collect::<Vec<_>>(),
        vec![
            (TokenKind::Literal(LiteralKind::Integer), Span::new(0, 1)),
            (TokenKind::Operator(Operator::Minus), Span::new(2, 3)),
            (TokenKind::Literal(LiteralKind::Integer), Span::new(3, 4)),
            (TokenKind::Literal(LiteralKind::Integer), Span::new(5, 6)),
            (TokenKind::Operator(Operator::Minus), Span::new(7, 8)),
            (TokenKind::Literal(LiteralKind::Integer), Span::new(8, 9)),
            (TokenKind::Literal(LiteralKind::Integer), Span::new(10, 12)),
            (TokenKind::Operator(Operator::Minus), Span::new(13, 14)),
            (TokenKind::Literal(LiteralKind::Integer), Span::new(14, 16)),
            (TokenKind::Eof, Span::new(16, 16)),
        ]
    );
}

#[test]
fn tokenizes_negative_integer_literals() {
    for literal in ["-42", "-0", "-9223372036854775808"] {
        let source = format!("let x = {literal}");
        let tokens = tokenize(&source).unwrap();

        assert_eq!(tokens.len(), 6);
        assert_eq!(tokens[3].kind, TokenKind::Operator(Operator::Minus));
        assert_eq!(tokens[3].span, Span::new(8, 9));
        assert_eq!(tokens[4].kind, TokenKind::Literal(LiteralKind::Integer));
        assert_eq!(tokens[4].span, Span::new(9, source.len()));
        assert_eq!(tokens[5].kind, TokenKind::Eof);
        assert_eq!(tokens[5].span, Span::new(source.len(), source.len()));
    }
}

#[test]
fn tokenizes_minus_independently_of_the_following_token() {
    for source in ["-", "-name", "- 42", "-\n42", "--42"] {
        let tokens = tokenize(source).unwrap();
        assert_eq!(tokens[0].kind, TokenKind::Operator(Operator::Minus));
        assert_eq!(tokens[0].span, Span::new(0, 1));
    }
}

#[test]
fn tokenizes_strings_as_single_tokens_with_quoted_byte_spans() {
    for text in [
        "",
        "hello world",
        "// not a comment",
        "true (42)",
        "if { λ } else",
        "héЩ",
        "\\n",
        "\\",
    ] {
        let source = format!("\"{text}\"");
        let tokens = tokenize(&source).unwrap();

        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].kind, TokenKind::Literal(LiteralKind::String));
        assert_eq!(tokens[0].span, Span::new(0, source.len()));
        assert_eq!(tokens[1].kind, TokenKind::Eof);
        assert_eq!(tokens[1].span, Span::new(source.len(), source.len()));
    }
}

#[test]
fn resumes_tokenizing_after_strings() {
    let source = "print(\"hello!\") // comment\nprint()";
    let tokens = tokenize(source).unwrap();

    assert_eq!(
        tokens.iter().map(|token| token.kind).collect::<Vec<_>>(),
        vec![
            TokenKind::Keyword(Keyword::Print),
            TokenKind::Delimiter(Delimiter::LeftParenthesis),
            TokenKind::Literal(LiteralKind::String),
            TokenKind::Delimiter(Delimiter::RightParenthesis),
            TokenKind::Newline,
            TokenKind::Keyword(Keyword::Print),
            TokenKind::Delimiter(Delimiter::LeftParenthesis),
            TokenKind::Delimiter(Delimiter::RightParenthesis),
            TokenKind::Eof,
        ]
    );
    assert_eq!(tokens[2].span, Span::new(6, 14));
    assert_eq!(tokens[3].span, Span::new(14, 15));
    assert_eq!(tokens[4].span, Span::new(26, 27));
}

#[test]
fn rejects_unterminated_strings_at_eof() {
    for source in ["\"", "\"hello", "\"héᕮ"] {
        assert_eq!(
            tokenize(source).unwrap_err(),
            LexError {
                kind: LexErrorKind::UnterminatedString,
                span: Span::new(0, source.len()),
            }
        );
    }
}

#[test]
fn rejects_raw_newlines_in_strings() {
    for newline in ["\n", "\r\n", "\r"] {
        let source = format!("\"hello{newline}world\"");

        assert_eq!(
            tokenize(&source).unwrap_err(),
            LexError {
                kind: LexErrorKind::UnterminatedString,
                span: Span::new(0, 6),
            }
        );
    }
}

#[test]
fn preserves_newlines_and_byte_offsets_after_comments() {
    let comment = "// if { else }";
    for newline in ["\n", "\r\n", "\r"] {
        let source = format!("{comment}{newline}let x = 42");
        let start = comment.len() + newline.len();
        let tokens = tokenize(&source).unwrap();

        assert_eq!(
            tokens.iter().map(|t| t.kind).collect::<Vec<_>>(),
            vec![
                TokenKind::Newline,
                TokenKind::Keyword(Keyword::Let),
                TokenKind::Identifier,
                TokenKind::Operator(Operator::Assign),
                TokenKind::Literal(LiteralKind::Integer),
                TokenKind::Eof,
            ]
        );
        assert_eq!(tokens[0].span, Span::new(comment.len(), start));
        assert_eq!(tokens[1].span, Span::new(start, start + 3));
        assert_eq!(tokens[4].span, Span::new(start + 8, start + 10));
        assert_eq!(tokens[5].span, Span::new(source.len(), source.len()));
    }
}

#[test]
fn tokenizes_arithmetic_symbols_without_consuming_comments() {
    for (symbol, operator) in [
        ("+", Operator::Plus),
        ("-", Operator::Minus),
        ("*", Operator::Star),
        ("/", Operator::Slash),
    ] {
        let source = format!("1{symbol}2 // ignored + - * /\n");
        let tokens = tokenize(&source).unwrap();
        assert_eq!(
            tokens
                .iter()
                .map(|token| (token.kind, token.span))
                .collect::<Vec<_>>(),
            vec![
                (TokenKind::Literal(LiteralKind::Integer), Span::new(0, 1)),
                (TokenKind::Operator(operator), Span::new(1, 2)),
                (TokenKind::Literal(LiteralKind::Integer), Span::new(2, 3)),
                (
                    TokenKind::Newline,
                    Span::new(source.len() - 1, source.len())
                ),
                (TokenKind::Eof, Span::new(source.len(), source.len())),
            ]
        );
    }
}

#[test]
fn recognizes_boolean_literals_with_source_spans() {
    let tokens = tokenize("true false").unwrap();

    assert_eq!(tokens.len(), 3);
    assert_eq!(tokens[0].kind, TokenKind::Literal(LiteralKind::Boolean));
    assert_eq!(tokens[0].span, Span::new(0, 4));
    assert_eq!(tokens[1].kind, TokenKind::Literal(LiteralKind::Boolean));
    assert_eq!(tokens[1].span, Span::new(5, 10));
    assert_eq!(tokens[2].kind, TokenKind::Eof);
}

#[test]
fn keeps_keyword_like_names_as_identifiers() {
    for source in [
        "true_value",
        "false_count",
        "true1",
        "falsehood",
        "int_value",
        "integer",
        "int2",
        "bool_value",
        "boolean",
        "bool2",
        "float_value",
        "floating",
        "float2",
        "if_else",
        "if1",
        "ifelse",
        "_if",
        "elsewhere",
        "else_if",
        "else2",
        "IF",
        "Else",
    ] {
        let tokens = tokenize(source).unwrap();

        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].kind, TokenKind::Identifier);
        assert_eq!(tokens[0].span, Span::new(0, source.len()));
        assert_eq!(tokens[1].kind, TokenKind::Eof);
    }
}

#[test]
fn recognizes_reserved_type_names() {
    let tokens = tokenize("int bool float").unwrap();

    assert_eq!(tokens.len(), 4);
    assert_eq!(tokens[0].kind, TokenKind::Keyword(Keyword::Int));
    assert_eq!(tokens[0].span, Span::new(0, 3));
    assert_eq!(tokens[1].kind, TokenKind::Keyword(Keyword::Bool));
    assert_eq!(tokens[1].span, Span::new(4, 8));
    assert_eq!(tokens[2].kind, TokenKind::Keyword(Keyword::Float));
    assert_eq!(tokens[2].span, Span::new(9, 14));
    assert_eq!(tokens[3].kind, TokenKind::Eof);
}

#[test]
fn tokenizes_declaration() {
    let tokens = tokenize("let x = 42\n").unwrap();

    let kinds: Vec<_> = tokens.iter().map(|t| t.kind).collect();

    assert_eq!(
        kinds,
        vec![
            TokenKind::Keyword(Keyword::Let),
            TokenKind::Identifier,
            TokenKind::Operator(Operator::Assign),
            TokenKind::Literal(LiteralKind::Integer),
            TokenKind::Newline,
            TokenKind::Eof,
        ]
    );

    assert_eq!(tokens[0].span, Span::new(0, 3));
    assert_eq!(tokens[1].span, Span::new(4, 5));
    assert_eq!(tokens[3].span, Span::new(8, 10));
    assert_eq!(tokens[4].span, Span::new(10, 11));
}

#[test]
fn tokenizes_multiple_lines() {
    let source = "let x = 42\nlet y = 10";
    let tokens = tokenize(source).unwrap();

    assert_eq!(tokens[4].kind, TokenKind::Newline);
    assert_eq!(tokens[5].kind, TokenKind::Keyword(Keyword::Let));
    assert_eq!(tokens.last().unwrap().kind, TokenKind::Eof);
}

#[test]
fn handles_empty_input() {
    let tokens = tokenize("").unwrap();

    assert_eq!(tokens.len(), 1);
    assert_eq!(tokens[0].kind, TokenKind::Eof);
    assert_eq!(tokens[0].span, Span::new(0, 0));
}

#[test]
fn supports_windows_newlines() {
    let tokens = tokenize("let x = 42\r\n").unwrap();

    assert_eq!(tokens[4].kind, TokenKind::Newline);
    assert_eq!(tokens[4].span, Span::new(10, 12));
}

#[test]
fn rejects_semicolons() {
    let error = tokenize("let x = 42;").unwrap_err();

    assert_eq!(error.span, Span::new(10, 11));
}

#[test]
fn skips_trailing_spaces_and_tabs() {
    let tokens = tokenize("let x = 42 \t ").unwrap();

    assert_eq!(tokens.len(), 5);
    assert_eq!(tokens[3].kind, TokenKind::Literal(LiteralKind::Integer));
    assert_eq!(tokens[3].span, Span::new(8, 10));
    assert_eq!(tokens[4].kind, TokenKind::Eof);
    assert_eq!(tokens[4].span, Span::new(13, 13));
}

#[test]
fn supports_standalone_carriage_returns() {
    let tokens = tokenize("let x = 42\rlet y = 10\r").unwrap();

    assert_eq!(tokens.len(), 11);
    assert_eq!(tokens[4].kind, TokenKind::Newline);
    assert_eq!(tokens[4].span, Span::new(10, 11));
    assert_eq!(tokens[5].kind, TokenKind::Keyword(Keyword::Let));
    assert_eq!(tokens[5].span, Span::new(11, 14));
    assert_eq!(tokens[9].kind, TokenKind::Newline);
    assert_eq!(tokens[9].span, Span::new(21, 22));
    assert_eq!(tokens[10].kind, TokenKind::Eof);
    assert_eq!(tokens[10].span, Span::new(22, 22));
}

#[test]
fn recognizes_full_identifiers() {
    let tokens = tokenize("let_count = 42").unwrap();

    assert_eq!(tokens[0].kind, TokenKind::Identifier);
}

#[test]
fn appends_eof_after_ignored_input() {
    for source in [" \t", "//", " \t// héᮯ", "// first\r\n \t// last"] {
        let tokens = tokenize(source).unwrap();
        let expected_len = if source.contains('\r') { 2 } else { 1 };

        assert_eq!(tokens.len(), expected_len);
        let eof = tokens.last().unwrap();
        assert_eq!(eof.kind, TokenKind::Eof);
        assert_eq!(eof.span, Span::new(source.len(), source.len()));
    }
}

#[test]
fn reports_full_unexpected_unicode_character_span() {
    for prefix in ["", "\"héᮯ\" ", "// héᮯ\r\n \t"] {
        let source = format!("{prefix}λ");

        assert_eq!(
            tokenize(&source).unwrap_err(),
            LexError {
                kind: LexErrorKind::UnexpectedCharacter('λ'),
                span: Span::new(prefix.len(), source.len()),
            }
        );
    }
}

#[test]
fn tokenizes_print_statement() {
    let tokens = tokenize("print(count)").unwrap();

    let kinds: Vec<_> = tokens.iter().map(|t| t.kind).collect();

    assert_eq!(
        kinds,
        vec![
            TokenKind::Keyword(Keyword::Print),
            TokenKind::Delimiter(Delimiter::LeftParenthesis),
            TokenKind::Identifier,
            TokenKind::Delimiter(Delimiter::RightParenthesis),
            TokenKind::Eof,
        ]
    );

    assert_eq!(tokens[0].span, Span::new(0, 5));
    assert_eq!(tokens[1].span, Span::new(5, 6));
    assert_eq!(tokens[2].span, Span::new(6, 11));
    assert_eq!(tokens[3].span, Span::new(11, 12));
}

#[test]
fn tokenizes_not_equal_with_span() {
    let tokens = tokenize("1!=2").unwrap();
    assert_eq!(tokens[1].kind, TokenKind::Operator(Operator::NotEqual));
    assert_eq!(tokens[1].span, Span::new(1, 3));
}

#[test]
fn tokenizes_not_before_boolean_with_span() {
    let tokens = tokenize("!true").unwrap();
    assert_eq!(tokens[0].kind, TokenKind::Operator(Operator::Not));
    assert_eq!(tokens[0].span, Span::new(0, 1));
    assert_eq!(tokens[1].kind, TokenKind::Literal(LiteralKind::Boolean));
    assert_eq!(tokens[1].span, Span::new(1, 5));
    assert_eq!(tokens[2].kind, TokenKind::Eof);
}

#[test]
fn recognizes_all_supported_operators() {
    for (source, operator) in [
        ("=", Operator::Assign),
        ("==", Operator::Equal),
        ("!=", Operator::NotEqual),
        ("!", Operator::Not),
        ("&&", Operator::And),
        ("||", Operator::Or),
        (">", Operator::GreaterThan),
        (">=", Operator::GreaterThanOrEqual),
        ("<", Operator::LessThan),
        ("<=", Operator::LessThanOrEqual),
    ] {
        let tokens = tokenize(source).unwrap();
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].kind, TokenKind::Operator(operator));
        assert_eq!(tokens[0].span, Span::new(0, source.len()));
        assert_eq!(tokens[1].kind, TokenKind::Eof);
        assert_eq!(tokens[1].span, Span::new(source.len(), source.len()));
    }
}

#[test]
fn tokenizes_and_between_booleans_with_spans() {
    let tokens = tokenize("true&&false").unwrap();
    assert_eq!(tokens.len(), 4);
    assert_eq!(tokens[0].kind, TokenKind::Literal(LiteralKind::Boolean));
    assert_eq!(tokens[0].span, Span::new(0, 4));
    assert_eq!(tokens[1].kind, TokenKind::Operator(Operator::And));
    assert_eq!(tokens[1].span, Span::new(4, 6));
    assert_eq!(tokens[2].kind, TokenKind::Literal(LiteralKind::Boolean));
    assert_eq!(tokens[2].span, Span::new(6, 11));
    assert_eq!(tokens[3].kind, TokenKind::Eof);
    assert_eq!(tokens[3].span, Span::new(11, 11));
}

#[test]
fn rejects_unpaired_ampersands() {
    for (source, span) in [
        ("&", Span::new(0, 1)),
        ("& &", Span::new(0, 1)),
        ("&&&", Span::new(2, 3)),
        ("true&false", Span::new(4, 5)),
    ] {
        let error = tokenize(source).unwrap_err();
        assert_eq!(error.to_string(), "unexpected character '&'", "{source}");
        assert_eq!(error.span, span, "{source}");
    }
}

#[test]
fn tokenizes_or_between_booleans_with_spans() {
    let tokens = tokenize("true||false").unwrap();
    assert_eq!(tokens.len(), 4);
    assert_eq!(tokens[0].kind, TokenKind::Literal(LiteralKind::Boolean));
    assert_eq!(tokens[0].span, Span::new(0, 4));
    assert_eq!(tokens[1].kind, TokenKind::Operator(Operator::Or));
    assert_eq!(tokens[1].span, Span::new(4, 6));
    assert_eq!(tokens[2].kind, TokenKind::Literal(LiteralKind::Boolean));
    assert_eq!(tokens[2].span, Span::new(6, 11));
    assert_eq!(tokens[3].kind, TokenKind::Eof);
    assert_eq!(tokens[3].span, Span::new(11, 11));
}

#[test]
fn rejects_unpaired_pipes() {
    for (source, span) in [
        ("|", Span::new(0, 1)),
        ("| |", Span::new(0, 1)),
        ("|||", Span::new(2, 3)),
        ("true|false", Span::new(4, 5)),
    ] {
        let error = tokenize(source).unwrap_err();
        assert_eq!(error.to_string(), "unexpected character '|'", "{source}");
        assert_eq!(error.span, span, "{source}");
    }
}

#[test]
fn preserves_diagnostic_wording() {
    for (source, expected) in [
        ("@", "unexpected character '@'"),
        ("λ", "unexpected character 'λ'"),
        ("\"hello", "unterminated string"),
        ("1.", "expected a digit after '.'"),
    ] {
        assert_eq!(tokenize(source).unwrap_err().to_string(), expected);
    }
}

// Check invariants without assuming public field names on Span or
// introducing a property-testing dependency into the parent crate.
fn assert_lexer_invariants(source: &str) {
    let boundaries: Vec<_> = source
        .char_indices()
        .map(|(offset, _)| offset)
        .chain(std::iter::once(source.len()))
        .collect();

    match tokenize(source) {
        Ok(tokens) => {
            let (eof, body) = tokens.split_last().expect("missing EOF");
            assert_eq!(eof.kind, TokenKind::Eof, "{source:?}");
            assert_eq!(
                eof.span,
                Span::new(source.len(), source.len()),
                "{source:?}"
            );
            let mut previous_end = 0;
            for token in body {
                assert_ne!(token.kind, TokenKind::Eof, "{source:?}");
                let mut found = None;
                'ranges: for &start in &boundaries {
                    if start < previous_end {
                        continue;
                    }
                    for &end in &boundaries {
                        if end > start && token.span == Span::new(start, end) {
                            found = Some(end);
                            break 'ranges;
                        }
                    }
                }
                previous_end = found
                    .unwrap_or_else(|| panic!("invalid or overlapping token span for {source:?}"));
            }
        }
        Err(error) => {
            assert!(
                boundaries.iter().any(|&start| {
                    boundaries
                        .iter()
                        .any(|&end| start < end && error.span == Span::new(start, end))
                }),
                "invalid error span for {source:?}"
            );
        }
    }
}

#[test]
fn checks_invariants_for_generated_utf8_inputs() {
    const ALPHABET: &[char] = &[
        'a', '_', '0', '9', '-', '.', '"', '/', '=', '!', '>', '<', '(', ')', '{', '}', ' ', '\t',
        '\n', '\r', 'é', 'λ', 'ᮯ', '\\',
    ];

    fn visit(source: &mut String, remaining: usize) {
        assert_lexer_invariants(source);
        if remaining == 0 {
            return;
        }
        for &ch in ALPHABET {
            source.push(ch);
            visit(source, remaining - 1);
            source.pop();
        }
    }

    visit(&mut String::new(), 4);
    for source in ["let x = -42.5", "print(\"héᮯ\")", "// λ\r\nlet x = 0"] {
        assert_lexer_invariants(source);
    }
}
