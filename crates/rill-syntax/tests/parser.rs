//! Tests for parser behavior, AST construction, and syntax diagnostics.

use rill_syntax::ast::{
    BinaryOperator, Expression, ExpressionKind, Program, Statement, UnaryOperator,
};
use rill_syntax::parser::{ParseError, parse};
use rill_syntax::span::Span;

#[test]
fn parses_less_than_with_operand_spans() {
    let source = "let result = 10<-2";
    let program = parse(source).unwrap();
    let Statement::Let { value, .. } = &program.statements[0] else {
        panic!("expected declaration");
    };
    let ExpressionKind::Binary {
        left,
        operator,
        right,
    } = &value.kind
    else {
        panic!("expected comparison");
    };
    assert_eq!(*operator, BinaryOperator::LessThan);
    assert_eq!(&source[left.span.start..left.span.end], "10");
    assert_eq!(&source[right.span.start..right.span.end], "-2");
    assert_eq!(&source[value.span.start..value.span.end], "10<-2");
    for source in [
        "print(< 1)",
        "print(1 < = 2)",
        "print(1 < 2 <= 3)",
        "print(1 < 2 > 3)",
        "print(1 <)",
        "let b = 1 <",
        "print(1 < 2 < 3)",
        "print(1 < 2 == true)",
        "print(1 == 2 < 3)",
    ] {
        assert!(parse(source).is_err(), "{source}");
    }
}

#[test]
fn parses_greater_than_with_operand_spans() {
    let source = "let result = 10>-2";
    let program = parse(source).unwrap();
    let Statement::Let { value, .. } = &program.statements[0] else {
        panic!("expected declaration");
    };
    let ExpressionKind::Binary {
        left,
        operator,
        right,
    } = &value.kind
    else {
        panic!("expected comparison");
    };
    assert_eq!(*operator, BinaryOperator::GreaterThan);
    assert_eq!(&source[left.span.start..left.span.end], "10");
    assert_eq!(&source[right.span.start..right.span.end], "-2");
    assert_eq!(&source[value.span.start..value.span.end], "10>-2");
    for source in [
        "print(> 1)",
        "print(1 > = 2)",
        "print(1 > 2 >= 3)",
        "print(1 >)",
        "let b = 1 >",
        "print(1 > 2 > 3)",
        "print(1 > 2 == true)",
        "print(1 == 2 > 3)",
    ] {
        assert!(parse(source).is_err(), "{source}");
    }
}

#[test]
fn parses_greater_than_or_equal_with_operand_spans() {
    let source = "let result = 10>=-2";
    let program = parse(source).unwrap();
    let Statement::Let { value, .. } = &program.statements[0] else {
        panic!("expected declaration");
    };
    let ExpressionKind::Binary {
        left,
        operator,
        right,
    } = &value.kind
    else {
        panic!("expected comparison");
    };
    assert_eq!(*operator, BinaryOperator::GreaterThanOrEqual);
    assert_eq!(&source[left.span.start..left.span.end], "10");
    assert_eq!(&source[right.span.start..right.span.end], "-2");
    assert_eq!(&source[value.span.start..value.span.end], "10>=-2");
    for source in [
        "print(>= 1)",
        "print(1 >=)",
        "let b = 1 >=",
        "print(1 >= 2 >= 3)",
        "print(1 >= 2 == true)",
        "print(1 == 2 >= 3)",
    ] {
        assert!(parse(source).is_err(), "{source}");
    }
}

#[test]
fn parses_less_than_or_equal_with_operand_spans() {
    let source = "let result = 10<=-2";
    let program = parse(source).unwrap();
    let Statement::Let { value, .. } = &program.statements[0] else {
        panic!("expected declaration");
    };
    let ExpressionKind::Binary {
        left,
        operator,
        right,
    } = &value.kind
    else {
        panic!("expected comparison");
    };
    assert_eq!(*operator, BinaryOperator::LessThanOrEqual);
    assert_eq!(&source[left.span.start..left.span.end], "10");
    assert_eq!(&source[right.span.start..right.span.end], "-2");
    assert_eq!(&source[value.span.start..value.span.end], "10<=-2");
    for source in [
        "print(<= 1)",
        "print(1 <=)",
        "let b = 1 <=",
        "print(1 <= 2 <= 3)",
        "print(1 <= 2 >= 3)",
        "print(1 >= 2 <= 3)",
        "print(1 <= 2 == true)",
        "print(1 == 2 <= 3)",
    ] {
        assert!(parse(source).is_err(), "{source}");
    }
}

#[test]
fn parses_float_declarations_with_source_spans_and_signs() {
    for (literal, expected) in [
        ("0.0", 0.0_f64),
        ("-0.0", -0.0),
        ("1.25", 1.25),
        ("-42.25", -42.25),
        ("42.0", 42.0),
        ("0.1", 0.1),
    ] {
        let source = format!("let value = {literal}");
        let program = parse(&source).unwrap();
        let Statement::Let { name, value, span } = &program.statements[0] else {
            panic!("expected let statement");
        };
        let ExpressionKind::Float(actual) = &value.kind else {
            panic!("expected float expression");
        };

        assert_eq!(name, "value");
        // Bit comparison also distinguishes negative zero from positive zero.
        assert_eq!(actual.to_bits(), expected.to_bits());
        assert_eq!(value.span, Span::new(12, source.len()));
        assert_eq!(*span, Span::new(0, source.len()));
    }
}

#[test]
fn accepts_finite_float_limits_and_subnormal_values() {
    for expected in [f64::MAX, -f64::MAX, f64::MIN_POSITIVE, f64::from_bits(1)] {
        // Fixed-point notation stays within the supported decimal syntax.
        let source = format!("let value = {expected:.324}");
        let program = parse(&source).unwrap();
        let Statement::Let { value, .. } = &program.statements[0] else {
            panic!("expected let statement");
        };
        let ExpressionKind::Float(actual) = &value.kind else {
            panic!("expected float expression");
        };

        assert_eq!(actual.to_bits(), expected.to_bits());
    }
}

#[test]
fn rejects_float_overflow_with_literal_span() {
    for sign in ["", "-"] {
        let source = format!("let value = {sign}{}.0", "9".repeat(309));

        assert_eq!(
            parse(&source).unwrap_err(),
            ParseError {
                message: "float literal is out of range for f64".to_owned(),
                span: Span::new(12, source.len()),
            }
        );
    }
}

#[test]
fn parses_string_declarations_with_source_spans() {
    for text in ["", "hello world", "// not a comment", "true (42)", "é🙂"] {
        let prefix = "let text = ";
        let source = format!("{prefix}\"{text}\"");

        assert_eq!(
            parse(&source).unwrap(),
            Program {
                statements: vec![Statement::Let {
                    name: "text".to_owned(),
                    value: Expression {
                        kind: ExpressionKind::String(text.to_owned()),
                        span: Span::new(prefix.len(), source.len()),
                    },
                    span: Span::new(0, source.len()),
                }],
            }
        );
    }
}

#[test]
fn preserves_unterminated_string_errors() {
    for suffix in ["", "\n", "\r\n", "\r"] {
        let source = format!("let text = \"hello{suffix}");

        assert_eq!(
            parse(&source).unwrap_err(),
            ParseError {
                message: "unterminated string".to_owned(),
                span: Span::new(11, source.len() - suffix.len()),
            }
        );
    }
}

#[test]
fn parses_boolean_declarations_with_source_spans() {
    for (literal, value) in [("true", true), ("false", false)] {
        let source = format!("let enabled = {literal}");
        let end = 14 + literal.len();

        assert_eq!(
            parse(&source).unwrap(),
            Program {
                statements: vec![Statement::Let {
                    name: "enabled".to_owned(),
                    value: Expression {
                        kind: ExpressionKind::Boolean(value),
                        span: Span::new(14, end),
                    },
                    span: Span::new(0, end),
                }],
            }
        );
    }
}

#[test]
fn rejects_reserved_words_as_variable_names() {
    for keyword in ["let", "if", "else", "true", "false", "int", "bool", "float"] {
        let source = format!("let {keyword} = 42");

        assert_eq!(
            parse(&source).unwrap_err(),
            ParseError {
                message: "expected an identifier".to_owned(),
                span: Span::new(4, 4 + keyword.len()),
            }
        );
    }
}

#[test]
fn rejects_type_keywords_as_expressions() {
    for keyword in ["int", "bool", "float"] {
        let source = format!("let value = {keyword}");

        assert_eq!(
            parse(&source).unwrap_err(),
            ParseError {
                message: "expected an expression".to_owned(),
                span: Span::new(12, 12 + keyword.len()),
            }
        );
    }
}

#[test]
fn parses_declaration_with_source_spans() {
    let program = parse("  let count = 42 \t").unwrap();

    assert_eq!(
        program,
        Program {
            statements: vec![Statement::Let {
                name: "count".to_owned(),
                value: Expression {
                    kind: ExpressionKind::Integer(42),
                    span: Span::new(14, 16),
                },
                span: Span::new(2, 16),
            }],
        }
    );
}

#[test]
fn parses_identifier_expressions_with_source_spans() {
    for name in ["count", "let_count", "_count2"] {
        let source = format!("let limit = {name}");
        let end = 12 + name.len();

        assert_eq!(
            parse(&source).unwrap(),
            Program {
                statements: vec![Statement::Let {
                    name: "limit".to_owned(),
                    value: Expression {
                        kind: ExpressionKind::Identifier(name.to_owned()),
                        span: Span::new(12, end),
                    },
                    span: Span::new(0, end),
                }],
            }
        );
    }
}

#[test]
fn parses_chained_variable_references() {
    for newline in ["\n", "\r\n", "\r"] {
        let source = format!(
            "let count = 42{newline}let limit = count{newline}let maximum = limit{newline}"
        );
        let program = parse(&source).unwrap();

        assert_eq!(program.statements.len(), 3);
        for (statement, expected) in program.statements.iter().zip([
            ExpressionKind::Integer(42),
            ExpressionKind::Identifier("count".to_owned()),
            ExpressionKind::Identifier("limit".to_owned()),
        ]) {
            let Statement::Let { value, .. } = statement else {
                panic!("expected let statement");
            };

            assert_eq!(value.kind, expected);
        }
    }
}

#[test]
fn parses_declarations_separated_by_newlines_and_blank_lines() {
    for newline in ["\n", "\r\n", "\r"] {
        let source = format!("{newline}let x = 0{newline}{newline}let y = 10{newline}");
        let program = parse(&source).unwrap();
        let first_start = newline.len();
        let second_start = first_start + 9 + 2 * newline.len();

        assert_eq!(
            program.statements,
            vec![
                Statement::Let {
                    name: "x".to_owned(),
                    value: Expression {
                        kind: ExpressionKind::Integer(0),
                        span: Span::new(first_start + 8, first_start + 9),
                    },
                    span: Span::new(first_start, first_start + 9),
                },
                Statement::Let {
                    name: "y".to_owned(),
                    value: Expression {
                        kind: ExpressionKind::Integer(10),
                        span: Span::new(second_start + 8, second_start + 10),
                    },
                    span: Span::new(second_start, second_start + 10),
                },
            ]
        );
    }
}

#[test]
fn accepts_empty_programs() {
    for source in ["", " \t ", "\n\r\n\r \t"] {
        assert!(parse(source).unwrap().statements.is_empty());
    }
}

#[test]
fn accepts_else_on_the_same_or_a_later_line() {
    for separator in [" ", "\n", " // comment\r\n\r\n", "\r// comment\r"] {
        let source = format!("if (true)\n{{ print(1) }}{separator}else {{ print(2) }}");
        let program = parse(&source).unwrap();
        let [
            Statement::If {
                then_branch,
                else_branch: Some(else_branch),
                span,
                ..
            },
        ] = program.statements.as_slice()
        else {
            panic!("expected an if with an else branch");
        };
        assert_eq!(then_branch.len(), 1);
        assert_eq!(else_branch.len(), 1);
        assert_eq!(*span, Span::new(0, source.len()));
    }
}

#[test]
fn requires_parentheses_around_if_conditions() {
    for (source, message, span) in [
        ("if true {}", "expected '('", Span::new(3, 7)),
        ("if (true {}", "expected ')'", Span::new(9, 10)),
    ] {
        let error = parse(source).unwrap_err();
        assert_eq!(error.message, message);
        assert_eq!(error.span, span);
    }
    assert!(parse("if(true) {}").is_ok());
}

#[test]
fn preserves_the_statement_separator_after_an_if_without_else() {
    let source = "if (true) {\n    if (false) {}\n    print(1)\n}\n// next statement\nprint(2)";
    let program = parse(source).unwrap();
    let [
        Statement::If {
            then_branch,
            else_branch: None,
            ..
        },
        Statement::Print { .. },
    ] = program.statements.as_slice()
    else {
        panic!("expected an if followed by a print");
    };
    assert!(matches!(
        then_branch.as_slice(),
        [
            Statement::If {
                else_branch: None,
                ..
            },
            Statement::Print { .. }
        ]
    ));
}

#[test]
fn requires_a_newline_between_statements_in_blocks() {
    for source in [
        "if (true) { print(1) print(2) }",
        "if (true) {} else { if (false) {} print(2) }",
    ] {
        let error = parse(source).unwrap_err();
        let start = source.rfind("print").unwrap();
        assert_eq!(error.message, "expected a newline or '}'");
        assert_eq!(error.span, Span::new(start, start + 5));
    }
}

#[test]
fn reports_missing_or_unexpected_declaration_parts() {
    for (source, message, start, end) in [
        ("x = 1", "expected a statement", 0, 1),
        ("let", "expected an identifier", 3, 3),
        ("let = 1", "expected an identifier", 4, 5),
        ("let let = 1", "expected an identifier", 4, 7),
        ("let x", "expected '='", 5, 5),
        ("let x 1", "expected '='", 6, 7),
        ("let x =", "expected an expression", 7, 7),
        ("let x = let", "expected an expression", 8, 11),
        ("let x = =", "expected an expression", 8, 9),
        ("let x =\n1", "expected an expression", 7, 8),
    ] {
        assert_eq!(
            parse(source).unwrap_err(),
            ParseError {
                message: message.to_owned(),
                span: Span::new(start, end),
            },
            "source: {source:?}"
        );
    }
}

#[test]
fn rejects_unexpected_tokens_after_statements() {
    for (source, start, end) in [
        ("let x = 1 let y = 2", 10, 13),
        ("let x = y let z = 2", 10, 13),
        ("if (true) {} print()", 13, 18),
        ("let x = 1 y", 10, 11),
        ("let x = y z", 10, 11),
        ("let x = y 1", 10, 11),
    ] {
        assert_eq!(
            parse(source).unwrap_err(),
            ParseError {
                message: "expected a newline or end of file".to_owned(),
                span: Span::new(start, end),
            },
            "source: {source:?}"
        );
    }
}

#[test]
fn accepts_largest_i64_literal() {
    let program = parse("let x = 9223372036854775807").unwrap();

    let Statement::Let { value, .. } = &program.statements[0] else {
        panic!("expected let statement");
    };

    assert_eq!(value.kind, ExpressionKind::Integer(i64::MAX));
}

#[test]
fn rejects_integer_overflow() {
    let error = parse("let x = 9223372036854775808").unwrap_err();

    assert_eq!(error.message, "integer literal is out of range for i64");
    assert_eq!(error.span, Span::new(8, 27));
}

#[test]
fn preserves_lexical_errors() {
    let error = parse("let x = @").unwrap_err();

    assert_eq!(error.message, "unexpected character '@'");
    assert_eq!(error.span, Span::new(8, 9));
}

#[test]
fn unterminated_blocks_report_a_standard_error_at_eof() {
    for source in [
        "if (true) {",
        "if (true) {} else {\r\n// missing brace",
        "if (true) { if (false) {}\n",
    ] {
        let error = parse(source).unwrap_err();
        assert_eq!(error.span, Span::new(source.len(), source.len()));
        let diagnostic: &dyn std::error::Error = &error;
        assert_eq!(diagnostic.to_string(), "expected '}'");
    }
}

#[test]
fn parses_print_statement() {
    for (argument, kind) in [
        ("count", ExpressionKind::Identifier("count".to_owned())),
        ("42", ExpressionKind::Integer(42)),
        ("1.25", ExpressionKind::Float(1.25)),
        ("-0.5", ExpressionKind::Float(-0.5)),
        ("42.0", ExpressionKind::Float(42.0)),
        ("true", ExpressionKind::Boolean(true)),
        ("false", ExpressionKind::Boolean(false)),
        (
            "\"hello world\"",
            ExpressionKind::String("hello world".to_owned()),
        ),
        ("\"\"", ExpressionKind::String(String::new())),
    ] {
        let source = format!("print({argument})");

        assert_eq!(
            parse(&source).unwrap().statements,
            vec![Statement::Print {
                value: Some(Expression {
                    kind,
                    span: Span::new(6, 6 + argument.len()),
                }),
                span: Span::new(0, source.len()),
            }]
        );
    }
}

#[test]
fn parses_empty_print_statement() {
    let program = parse("print()").unwrap();

    assert_eq!(
        program.statements,
        vec![Statement::Print {
            value: None,
            span: Span::new(0, 7),
        }]
    );
}

#[test]
fn rejects_invalid_print_statements() {
    for (source, message, start, end) in [
        ("print(count", "expected ')'", 11, 11),
        ("print count", "expected '('", 6, 11),
        ("print(", "expected an expression", 6, 6),
        ("print(let)", "expected an expression", 6, 9),
        ("print(\n)", "expected an expression", 6, 7),
        ("print(42 43)", "expected ')'", 9, 11),
        ("print(\"hello\"", "expected ')'", 13, 13),
    ] {
        assert_eq!(
            parse(source).unwrap_err(),
            ParseError {
                message: message.to_owned(),
                span: Span::new(start, end),
            },
            "source: {source:?}"
        );
    }
}

#[test]
fn parses_equality_and_reports_operand_spans() {
    for source in ["let b = 10 == 10", "print (10==10)"] {
        let program = parse(source).unwrap();
        let value = match &program.statements[0] {
            Statement::Let { value, .. } => value,
            Statement::Print {
                value: Some(value), ..
            } => value,
            _ => panic!("expected expression"),
        };
        let ExpressionKind::Binary {
            left,
            operator,
            right,
        } = &value.kind
        else {
            panic!("expected binary expression");
        };
        assert_eq!(*operator, BinaryOperator::Equal);
        assert_eq!(left.kind, ExpressionKind::Integer(10));
        assert_eq!(right.kind, ExpressionKind::Integer(10));
        assert_eq!(&source[left.span.start..left.span.end], "10");
        assert_eq!(&source[right.span.start..right.span.end], "10");
        assert_eq!(value.span, Span::new(left.span.start, right.span.end));
    }
}

#[test]
fn rejects_missing_operands_and_chained_equality() {
    for source in [
        "let b = == 10",
        "let b = 10 ==",
        "print(10 ==)",
        "let b = 1 == 1 == true",
    ] {
        assert!(parse(source).is_err(), "{source}");
    }
}

#[test]
fn parses_not_equal_and_rejects_incomplete_comparisons() {
    for source in ["let b = 10 != 20", "print(10!=20)"] {
        let program = parse(source).unwrap();
        let value = match &program.statements[0] {
            Statement::Let { value, .. } => value,
            Statement::Print {
                value: Some(value), ..
            } => value,
            _ => panic!("expected expression"),
        };
        assert!(matches!(
            value.kind,
            ExpressionKind::Binary {
                operator: BinaryOperator::NotEqual,
                ..
            }
        ));
    }
    for source in [
        "print(10 !=)",
        "let b = != 10",
        "print(1 != 2 == true)",
        "print(1 != 2 != 3)",
    ] {
        assert!(parse(source).is_err(), "{source}");
    }
}

#[test]
fn parses_arithmetic_with_precedence_and_left_associativity() {
    let source = "print(1 + 2 * 3 - 8 / 4)";
    let program = parse(source).unwrap();
    let Statement::Print {
        value: Some(value), ..
    } = &program.statements[0]
    else {
        panic!("expected print expression");
    };

    let (sum, quotient) = binary_operands(value, BinaryOperator::Subtract);
    let (one, product) = binary_operands(sum, BinaryOperator::Add);
    let (two, three) = binary_operands(product, BinaryOperator::Multiply);
    let (eight, four) = binary_operands(quotient, BinaryOperator::Divide);

    assert_integer(one, 1);
    assert_integer(two, 2);
    assert_integer(three, 3);
    assert_integer(eight, 8);
    assert_integer(four, 4);
    assert_eq!(
        &source[value.span.start..value.span.end],
        "1 + 2 * 3 - 8 / 4"
    );

    let program = parse("print(12 / 3 * 2)").unwrap();
    let Statement::Print {
        value: Some(value), ..
    } = &program.statements[0]
    else {
        panic!("expected print expression");
    };
    let (quotient, two) = binary_operands(value, BinaryOperator::Multiply);
    let (twelve, three) = binary_operands(quotient, BinaryOperator::Divide);
    assert_integer(twelve, 12);
    assert_integer(three, 3);
    assert_integer(two, 2);
}

#[test]
fn parentheses_override_arithmetic_precedence() {
    let source = "print((1 + 2) * 3)";
    let program = parse(source).unwrap();
    let Statement::Print {
        value: Some(value), ..
    } = &program.statements[0]
    else {
        panic!("expected print expression");
    };

    let (sum, three) = binary_operands(value, BinaryOperator::Multiply);
    let (one, two) = binary_operands(sum, BinaryOperator::Add);
    assert_integer(one, 1);
    assert_integer(two, 2);
    assert_integer(three, 3);
    assert_eq!(&source[sum.span.start..sum.span.end], "(1 + 2)");
}

#[test]
fn parses_arithmetic_inside_comparisons_and_preserves_negative_literals() {
    let source = "let result = -1--2 * 3 <= 5+1";
    let program = parse(source).unwrap();
    let Statement::Let { value, .. } = &program.statements[0] else {
        panic!("expected declaration");
    };

    let (difference, sum) = binary_operands(value, BinaryOperator::LessThanOrEqual);
    let (negative_one, product) = binary_operands(difference, BinaryOperator::Subtract);
    let (negative_two, three) = binary_operands(product, BinaryOperator::Multiply);
    let (five, one) = binary_operands(sum, BinaryOperator::Add);

    assert_integer(negative_one, -1);
    assert_integer(negative_two, -2);
    assert_integer(three, 3);
    assert_integer(five, 5);
    assert_integer(one, 1);
    assert_eq!(
        &source[value.span.start..value.span.end],
        "-1--2 * 3 <= 5+1"
    );

    for source in ["print(- 1)", "print(1 < 2 < 3)", "print(1 == 2 == true)"] {
        assert!(parse(source).is_err(), "{source}");
    }
}

#[test]
fn rejects_incomplete_arithmetic_expressions() {
    for source in [
        "print(+1)",
        "print(*1)",
        "print(1+)",
        "print(1/*2)",
        "print((1+2)",
        "let value = 1 /",
    ] {
        assert!(parse(source).is_err(), "{source}");
    }
}

fn binary_operands(
    expression: &Expression,
    expected: BinaryOperator,
) -> (&Expression, &Expression) {
    let ExpressionKind::Binary {
        left,
        operator,
        right,
    } = &expression.kind
    else {
        panic!("expected binary expression, got {expression:?}");
    };
    assert_eq!(*operator, expected);
    (left, right)
}

fn assert_integer(expression: &Expression, expected: i64) {
    assert_eq!(expression.kind, ExpressionKind::Integer(expected));
}

#[test]
fn parses_nested_negation_with_operand_spans() {
    let program = parse("let result = ! ! (true)").unwrap();
    let Statement::Let { value, .. } = &program.statements[0] else {
        panic!("expected declaration");
    };
    assert_eq!(value.span, Span::new(13, 23));
    let inner = not_operand(value);
    assert_eq!(inner.span, Span::new(15, 23));
    let operand = not_operand(inner);
    assert_eq!(operand.kind, ExpressionKind::Boolean(true));
    assert_eq!(operand.span, Span::new(17, 23));
}

#[test]
fn negation_binds_more_tightly_than_binary_operators() {
    let program = parse("let result = !left + !right * !other != !last").unwrap();
    let Statement::Let { value, .. } = &program.statements[0] else {
        panic!("expected declaration");
    };
    let (sum, last) = binary_operands(value, BinaryOperator::NotEqual);
    let (left, product) = binary_operands(sum, BinaryOperator::Add);
    let (right, other) = binary_operands(product, BinaryOperator::Multiply);
    for (expression, name) in [
        (left, "left"),
        (right, "right"),
        (other, "other"),
        (last, "last"),
    ] {
        assert_eq!(
            not_operand(expression).kind,
            ExpressionKind::Identifier(name.into())
        );
    }
}

#[test]
fn negation_accepts_parenthesized_comparisons_and_leaves_types_to_compiler() {
    let program = parse("print(!(1 != 2))").unwrap();
    let Statement::Print {
        value: Some(value), ..
    } = &program.statements[0]
    else {
        panic!("expected print value");
    };
    let (left, right) = binary_operands(not_operand(value), BinaryOperator::NotEqual);
    assert_integer(left, 1);
    assert_integer(right, 2);
    for source in [
        "print(!1)",
        "print(!-1)",
        "print(!\"text\")",
        "if (!flag) {}",
    ] {
        assert!(parse(source).is_ok(), "{source}");
    }
}

#[test]
fn rejects_negation_without_an_operand() {
    for (source, span) in [
        ("let result = !", Span::new(14, 14)),
        ("print(!)", Span::new(7, 8)),
        ("print(!!)", Span::new(8, 9)),
        ("print(!*true)", Span::new(7, 8)),
        ("print(true!)", Span::new(10, 11)),
    ] {
        assert_eq!(parse(source).unwrap_err().span, span, "{source}");
    }
}

fn not_operand(expression: &Expression) -> &Expression {
    let ExpressionKind::Unary { operator, operand } = &expression.kind else {
        panic!("expected unary expression, got {expression:?}");
    };
    assert_eq!(*operator, UnaryOperator::Not);
    operand
}

#[test]
fn parses_and_chains_left_associatively_with_spans() {
    let source = "let result = true&&false && flag";
    let program = parse(source).unwrap();
    let Statement::Let { value, .. } = &program.statements[0] else {
        panic!("expected declaration");
    };
    let (chain, flag) = binary_operands(value, BinaryOperator::And);
    let (left, right) = binary_operands(chain, BinaryOperator::And);
    assert_eq!(value.span, Span::new(13, source.len()));
    assert_eq!(chain.span, Span::new(13, 24));
    assert_eq!(left.kind, ExpressionKind::Boolean(true));
    assert_eq!(left.span, Span::new(13, 17));
    assert_eq!(right.kind, ExpressionKind::Boolean(false));
    assert_eq!(right.span, Span::new(19, 24));
    assert_eq!(flag.kind, ExpressionKind::Identifier("flag".into()));
    assert_eq!(flag.span, Span::new(28, 32));
}

#[test]
fn and_binds_less_tightly_than_comparisons_arithmetic_and_not() {
    for (symbol, comparison) in [
        ("==", BinaryOperator::Equal),
        ("!=", BinaryOperator::NotEqual),
        ("<", BinaryOperator::LessThan),
        ("<=", BinaryOperator::LessThanOrEqual),
        (">", BinaryOperator::GreaterThan),
        (">=", BinaryOperator::GreaterThanOrEqual),
    ] {
        let source = format!("let result = !a + 1 {symbol} b && c {symbol} d * 2");
        let program = parse(&source).unwrap();
        let Statement::Let { value, .. } = &program.statements[0] else {
            panic!("expected declaration");
        };
        let (left, right) = binary_operands(value, BinaryOperator::And);
        let (sum, _) = binary_operands(left, comparison);
        let (_, product) = binary_operands(right, comparison);
        let (negation, one) = binary_operands(sum, BinaryOperator::Add);
        assert_eq!(
            not_operand(negation).kind,
            ExpressionKind::Identifier("a".into())
        );
        assert_integer(one, 1);
        let (_, two) = binary_operands(product, BinaryOperator::Multiply);
        assert_integer(two, 2);
    }
}

#[test]
fn parses_parenthesized_and_and_leaves_operand_types_to_compiler() {
    let program = parse("print(!(a && (b && c)))").unwrap();
    let Statement::Print {
        value: Some(value), ..
    } = &program.statements[0]
    else {
        panic!("expected print value");
    };
    let (_, right) = binary_operands(not_operand(value), BinaryOperator::And);
    binary_operands(right, BinaryOperator::And);
    for source in ["print(1 && 2)", "print(true && false)", "if (a && b) {}"] {
        assert!(parse(source).is_ok(), "{source}");
    }
}

#[test]
fn rejects_incomplete_and_and_chained_comparisons() {
    for source in [
        "print(&&true)",
        "print(true&&)",
        "let result = true &&",
        "print(true && && false)",
        "print(1 < 2 < 3 && true)",
        "print(true && 1 == 2 == false)",
    ] {
        assert!(parse(source).is_err(), "{source}");
    }
}

#[test]
fn parses_or_chains_left_associatively_with_spans() {
    let source = "let result = true||false || flag";
    let program = parse(source).unwrap();
    let Statement::Let { value, .. } = &program.statements[0] else {
        panic!("expected declaration");
    };
    let (chain, flag) = binary_operands(value, BinaryOperator::Or);
    let (left, right) = binary_operands(chain, BinaryOperator::Or);
    assert_eq!(value.span, Span::new(13, source.len()));
    assert_eq!(chain.span, Span::new(13, 24));
    assert_eq!(left.kind, ExpressionKind::Boolean(true));
    assert_eq!(left.span, Span::new(13, 17));
    assert_eq!(right.kind, ExpressionKind::Boolean(false));
    assert_eq!(right.span, Span::new(19, 24));
    assert_eq!(flag.kind, ExpressionKind::Identifier("flag".into()));
    assert_eq!(flag.span, Span::new(28, 32));
}

#[test]
fn or_binds_less_tightly_than_and_and_other_operators() {
    for (symbol, comparison) in [
        ("==", BinaryOperator::Equal),
        ("!=", BinaryOperator::NotEqual),
        ("<", BinaryOperator::LessThan),
        ("<=", BinaryOperator::LessThanOrEqual),
        (">", BinaryOperator::GreaterThan),
        (">=", BinaryOperator::GreaterThanOrEqual),
    ] {
        let source = format!("let result = a && b || !c + 1 {symbol} d * 2 && e || f");
        let program = parse(&source).unwrap();
        let Statement::Let { value, .. } = &program.statements[0] else {
            panic!("expected declaration");
        };
        let (chain, _) = binary_operands(value, BinaryOperator::Or);
        let (left, right) = binary_operands(chain, BinaryOperator::Or);
        binary_operands(left, BinaryOperator::And);
        let (comparison_expression, _) = binary_operands(right, BinaryOperator::And);
        let (sum, product) = binary_operands(comparison_expression, comparison);
        let (negation, one) = binary_operands(sum, BinaryOperator::Add);
        assert_eq!(
            not_operand(negation).kind,
            ExpressionKind::Identifier("c".into())
        );
        assert_integer(one, 1);
        let (_, two) = binary_operands(product, BinaryOperator::Multiply);
        assert_integer(two, 2);
    }
}

#[test]
fn parses_parenthesized_or_and_leaves_operand_types_to_compiler() {
    let program = parse("print(!(a || (b || c)) && d)").unwrap();
    let Statement::Print {
        value: Some(value), ..
    } = &program.statements[0]
    else {
        panic!("expected print value");
    };
    let (negation, _) = binary_operands(value, BinaryOperator::And);
    let (_, right) = binary_operands(not_operand(negation), BinaryOperator::Or);
    binary_operands(right, BinaryOperator::Or);
    for source in ["print(1 || 2)", "print(true || false)", "if (a || b) {}"] {
        assert!(parse(source).is_ok(), "{source}");
    }
}

#[test]
fn rejects_incomplete_or_and_chained_comparisons() {
    for source in [
        "print(||true)",
        "print(true||)",
        "let result = true ||",
        "print(true || || false)",
        "print(true || && false)",
        "print(true && || false)",
        "print(1 < 2 < 3 || true)",
        "print(true || 1 == 2 == false)",
    ] {
        assert!(parse(source).is_err(), "{source}");
    }
}
