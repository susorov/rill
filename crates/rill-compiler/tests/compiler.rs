//! Tests for bytecode generation and compiler diagnostics.

use rill_compiler::{CompileError, compile};
use rill_syntax::parser::parse;
use rill_syntax::span::Span;
use rill_vm::bytecode::Instruction::{
    LoadLocal, PushBoolean, PushFloat, PushInteger, PushString, StoreLocal,
};
use rill_vm::bytecode::{Bytecode, Instruction};

#[test]
fn compiles_or_with_forward_jumps_and_no_extra_locals() {
    let code = compile(&parse("let result = true || false").unwrap()).unwrap();
    assert_eq!(
        code,
        Bytecode {
            instructions: vec![
                PushBoolean(true),
                Instruction::JumpIfFalse(4),
                PushBoolean(true),
                Instruction::Jump(5),
                PushBoolean(false),
                StoreLocal(0),
            ],
            local_count: 1,
        }
    );
}

#[test]
fn or_executes_truth_table_and_short_circuits_nested_expressions() {
    for (expression, expected) in [
        ("false || false", false),
        ("false || true", true),
        ("true || false", true),
        ("true || true", true),
        ("false || false || true", true),
        ("false || (false || true)", true),
        ("true || false && false", true),
        ("false && true || true", true),
        ("!(false || true) || 1 + 2 < 4", true),
        ("true || (1 / 0 == 0)", true),
        ("false || (true || (1 / 0 == 0))", true),
        ("true || false || (1 / 0 == 0)", true),
        ("false && (1 / 0 == 0) || true", true),
        ("true || (false && (1 / 0 == 0))", true),
        ("false == (true || (1 / 0 == 0))", false),
        ("(true || false) == (false || true)", true),
    ] {
        let source =
            format!("let flag = false\nlet result = flag || ({expression})\nlet copy = result");
        let code = compile(&parse(&source).unwrap()).unwrap();
        let mut vm = rill_vm::Vm::new(&code);
        vm.run().unwrap();
        assert!(vm.stack().is_empty(), "{expression}");
        assert_eq!(
            vm.locals(),
            &[
                Some(rill_vm::value::Value::Boolean(false)),
                Some(rill_vm::value::Value::Boolean(expected)),
                Some(rill_vm::value::Value::Boolean(expected)),
            ],
            "{expression}"
        );
    }
    for expression in ["false || (1 / 0 == 0)", "(1 / 0 == 0) || true"] {
        let code = compile(&parse(&format!("print({expression})")).unwrap()).unwrap();
        assert_eq!(
            rill_vm::Vm::new(&code).run(),
            Err(rill_vm::vm::VmError::DivisionByZero)
        );
    }
}

#[test]
fn or_checks_operand_types_even_when_right_is_skipped() {
    for expression in [
        "1 || true",
        "true || 1",
        "false || 1",
        "1 || 2",
        "true || 1.5",
        "\"a\" || false",
        "true || \"b\"",
    ] {
        let source = format!("print({expression})");
        let error = compile(&parse(&source).unwrap()).unwrap_err();
        assert_eq!(
            error.message, "'||' requires boolean operands",
            "{expression}"
        );
        assert_eq!(
            error.span,
            Span::new(6, 6 + expression.len()),
            "{expression}"
        );
    }
    let error = compile(&parse("let value = 1\nprint(true || value)").unwrap()).unwrap_err();
    assert_eq!(error.message, "'||' requires boolean operands");
    assert_eq!(error.span, Span::new(20, 33));
    for expression in ["true || missing", "true || (false || missing)"] {
        let source = format!("print({expression})");
        let error = compile(&parse(&source).unwrap()).unwrap_err();
        assert_eq!(error.message, "undefined variable 'missing'");
        let start = source.find("missing").unwrap();
        assert_eq!(error.span, Span::new(start, start + 7));
    }
}

#[test]
fn compiles_and_with_forward_jumps_and_no_extra_locals() {
    let code = compile(&parse("let result = true && false").unwrap()).unwrap();
    assert_eq!(
        code,
        Bytecode {
            instructions: vec![
                PushBoolean(true),
                Instruction::JumpIfFalse(4),
                PushBoolean(false),
                Instruction::Jump(5),
                PushBoolean(false),
                StoreLocal(0),
            ],
            local_count: 1,
        }
    );
}

#[test]
fn and_executes_truth_table_and_nested_expressions() {
    for (expression, expected) in [
        ("false && false", false),
        ("false && true", false),
        ("true && false", false),
        ("true && true", true),
        ("true && true && false", false),
        ("true && (false && true)", false),
        ("!(false && true) && 1 + 2 < 4", true),
        ("false && (1 / 0 == 0)", false),
        ("true && (false && (1 / 0 == 0))", false),
        ("false && true && (1 / 0 == 0)", false),
        ("true == (true && true)", true),
        ("true == (false && (1 / 0 == 0))", false),
        ("(true && false) == (false && true)", true),
    ] {
        let source =
            format!("let flag = true\nlet result = flag && ({expression})\nlet copy = result");
        let code = compile(&parse(&source).unwrap()).unwrap();
        let mut vm = rill_vm::Vm::new(&code);
        vm.run().unwrap();
        assert!(vm.stack().is_empty(), "{expression}");
        assert_eq!(
            vm.locals(),
            &[
                Some(rill_vm::value::Value::Boolean(true)),
                Some(rill_vm::value::Value::Boolean(expected)),
                Some(rill_vm::value::Value::Boolean(expected)),
            ],
            "{expression}"
        );
    }

    let code = compile(&parse("print(true && (1 / 0 == 0))").unwrap()).unwrap();
    assert_eq!(
        rill_vm::Vm::new(&code).run(),
        Err(rill_vm::vm::VmError::DivisionByZero)
    );
}

#[test]
fn and_checks_both_operand_types_even_when_right_is_skipped() {
    for expression in [
        "1 && true",
        "true && 1",
        "false && 1",
        "1 && 2",
        "true && 1.5",
        "\"a\" && false",
        "false && \"b\"",
    ] {
        let source = format!("print({expression})");
        let error = compile(&parse(&source).unwrap()).unwrap_err();
        assert_eq!(
            error.message, "'&&' requires boolean operands",
            "{expression}"
        );
        assert_eq!(
            error.span,
            Span::new(6, 6 + expression.len()),
            "{expression}"
        );
    }
    for expression in ["false && missing", "false && (true && missing)"] {
        let source = format!("print({expression})");
        let error = compile(&parse(&source).unwrap()).unwrap_err();
        assert_eq!(error.message, "undefined variable 'missing'");
        let start = source.find("missing").unwrap();
        assert_eq!(error.span, Span::new(start, start + 7));
    }
}

#[test]
fn compiles_negation_and_infers_boolean_result() {
    let code = compile(&parse("let flag = !true\nprint(!!flag)").unwrap()).unwrap();
    assert_eq!(code.local_count, 1);
    assert_eq!(
        code.instructions,
        vec![
            PushBoolean(true),
            Instruction::Not,
            StoreLocal(0),
            LoadLocal(0),
            Instruction::Not,
            Instruction::Not,
            Instruction::Print,
        ]
    );
    assert!(compile(&parse("if (!(1 < 2)) { print(!false == true) }").unwrap()).is_ok());
}

#[test]
fn rejects_non_boolean_negation_operands_with_expression_spans() {
    for expression in ["!1", "!-1", "!1.5", "!\"text\"", "!(1 + 2)", "!!1"] {
        let source = format!("print({expression})");
        let error = compile(&parse(&source).unwrap()).unwrap_err();
        assert_eq!(error.message, "'!' requires a boolean operand", "{source}");
        let start = if expression == "!!1" { 7 } else { 6 };
        assert_eq!(
            error.span,
            Span::new(start, 6 + expression.len()),
            "{source}"
        );
    }
    let error = compile(&parse("let value = 1\nprint(!value)").unwrap()).unwrap_err();
    assert_eq!(error.message, "'!' requires a boolean operand");
    assert_eq!(error.span, Span::new(20, 26));
    let error = compile(&parse("print(!missing)").unwrap()).unwrap_err();
    assert_eq!(error.message, "undefined variable 'missing'");
    assert_eq!(error.span, Span::new(7, 14));
}

#[test]
fn compiles_arithmetic_and_infers_numeric_results() {
    let source = "let a = (1 + 2) * 3
let b = a / 2 - 1
let c = b + 0.5
print(c == 3.5)";
    assert_eq!(
        compile(&parse(source).unwrap()).unwrap(),
        Bytecode {
            instructions: vec![
                PushInteger(1),
                PushInteger(2),
                Instruction::Add,
                PushInteger(3),
                Instruction::Multiply,
                StoreLocal(0),
                LoadLocal(0),
                PushInteger(2),
                Instruction::Divide,
                PushInteger(1),
                Instruction::Subtract,
                StoreLocal(1),
                LoadLocal(1),
                PushFloat(0.5),
                Instruction::Add,
                StoreLocal(2),
                LoadLocal(2),
                PushFloat(3.5),
                Instruction::Equal,
                Instruction::Print,
            ],
            local_count: 3,
        }
    );
}

#[test]
fn rejects_non_numeric_arithmetic_operands() {
    for (expression, operator) in [
        ("true + 1", "+"),
        ("1 - false", "-"),
        ("\"a\" * 2", "*"),
        ("2 / \"a\"", "/"),
    ] {
        let source = format!("print({expression})");
        let error = compile(&parse(&source).unwrap()).unwrap_err();
        assert_eq!(
            error.message,
            format!("'{operator}' requires integer or float operands")
        );
        assert_eq!(error.span, Span::new(6, 6 + expression.len()));
    }
}

#[test]
fn rejects_invalid_conditions_and_branch_bindings() {
    for (source, message) in [
        ("if (1) {}", "if condition must be a boolean"),
        (
            "if (false) { print(missing) }",
            "undefined variable 'missing'",
        ),
        (
            "if (true) { let x = 1 }\nprint(x)",
            "undefined variable 'x'",
        ),
        (
            "if (true) { let x = 1 } else { print(x) }",
            "undefined variable 'x'",
        ),
        (
            "let x = 1\nif (true) { let x = 2 }",
            "variable 'x' is already declared",
        ),
    ] {
        assert_eq!(
            compile(&parse(source).unwrap()).unwrap_err().message,
            message,
            "{source}"
        );
    }
}

#[test]
fn compiles_less_than_and_infers_boolean_result() {
    let code = compile(
        &parse("let a = 10\nlet copy = a\nlet result = copy < 5\nprint(result == true)").unwrap(),
    )
    .unwrap();
    assert_eq!(
        code.instructions,
        vec![
            PushInteger(10),
            StoreLocal(0),
            LoadLocal(0),
            StoreLocal(1),
            LoadLocal(1),
            PushInteger(5),
            Instruction::LessThan,
            StoreLocal(2),
            LoadLocal(2),
            PushBoolean(true),
            Instruction::Equal,
            Instruction::Print,
        ]
    );
    assert!(compile(&parse("print(1.5 < 2.5)").unwrap()).is_ok());
}

#[test]
fn compiles_greater_than_and_infers_boolean_result() {
    let code = compile(
        &parse("let a = 10\nlet copy = a\nlet result = copy > 5\nprint(result == true)").unwrap(),
    )
    .unwrap();
    assert_eq!(
        code.instructions,
        vec![
            PushInteger(10),
            StoreLocal(0),
            LoadLocal(0),
            StoreLocal(1),
            LoadLocal(1),
            PushInteger(5),
            Instruction::GreaterThan,
            StoreLocal(2),
            LoadLocal(2),
            PushBoolean(true),
            Instruction::Equal,
            Instruction::Print,
        ]
    );
    assert!(compile(&parse("print(1.5 > 2.5)").unwrap()).is_ok());
}

#[test]
fn compiles_numeric_ordering_and_infers_boolean_result() {
    let code = compile(
        &parse("let a = 10\nlet copy = a\nlet result = copy >= 5\nprint(result == true)").unwrap(),
    )
    .unwrap();
    assert_eq!(
        code.instructions,
        vec![
            PushInteger(10),
            StoreLocal(0),
            LoadLocal(0),
            StoreLocal(1),
            LoadLocal(1),
            PushInteger(5),
            Instruction::GreaterThanOrEqual,
            StoreLocal(2),
            LoadLocal(2),
            PushBoolean(true),
            Instruction::Equal,
            Instruction::Print,
        ]
    );
    assert!(compile(&parse("print(1.5 >= 2.5)").unwrap()).is_ok());
}

#[test]
fn compiles_numeric_ordering_and_infers_boolean_result_less_than_or_equal() {
    let code = compile(
        &parse("let a = 10\nlet copy = a\nlet result = copy <= 5\nprint(result == true)").unwrap(),
    )
    .unwrap();
    assert_eq!(
        code.instructions,
        vec![
            PushInteger(10),
            StoreLocal(0),
            LoadLocal(0),
            StoreLocal(1),
            LoadLocal(1),
            PushInteger(5),
            Instruction::LessThanOrEqual,
            StoreLocal(2),
            LoadLocal(2),
            PushBoolean(true),
            Instruction::Equal,
            Instruction::Print,
        ]
    );
    assert!(compile(&parse("print(1.5 <= 2.5)").unwrap()).is_ok());
}

#[test]
fn compiles_mixed_numeric_comparisons() {
    for (operator, instruction) in [
        ("==", Instruction::Equal),
        ("!=", Instruction::NotEqual),
        ("<", Instruction::LessThan),
        (">", Instruction::GreaterThan),
        ("<=", Instruction::LessThanOrEqual),
        (">=", Instruction::GreaterThanOrEqual),
    ] {
        for (left, right, operands) in [
            ("1", "1.5", vec![PushInteger(1), PushFloat(1.5)]),
            ("1.5", "1", vec![PushFloat(1.5), PushInteger(1)]),
        ] {
            let source = format!("print({left} {operator} {right})");
            let code = compile(&parse(&source).unwrap()).unwrap();
            let mut expected = operands;
            expected.extend([instruction.clone(), Instruction::Print]);
            assert_eq!(code.instructions, expected, "{source}");

            let source = format!(
                "let a = {left}\nlet copy = a\nlet b = {right}\nlet result = copy {operator} b\nprint(result == true)"
            );
            let code = compile(&parse(&source).unwrap()).unwrap();
            assert!(code.instructions.contains(&instruction), "{source}");
        }
    }
}

#[test]
fn rejects_numeric_and_nonnumeric_comparisons_in_both_orders() {
    for operator in ["==", "!=", "<", ">", "<=", ">="] {
        for number in ["1", "1.0"] {
            for other in ["true", "\"1\""] {
                for (left, right) in [(number, other), (other, number)] {
                    let expression = format!("{left} {operator} {right}");
                    let source = format!("print({expression})");
                    let error = compile(&parse(&source).unwrap()).unwrap_err();
                    assert_eq!(error.span, Span::new(6, 6 + expression.len()));
                    assert!(error.message.contains("same type or both be numeric"));
                }
            }
        }
    }
}

#[test]
fn rejects_invalid_less_than_operands_at_compile_time() {
    for expression in ["true < false", "\"a\" < \"b\"", "1 < true"] {
        let source = format!("print({expression})");
        let error = compile(&parse(&source).unwrap()).unwrap_err();
        assert_eq!(error.span, Span::new(6, 6 + expression.len()));
    }
    for source in [
        "let a = true\nlet copy = a\nprint(copy < false)",
        "let a = \"a\"\nprint(a < \"b\")",
        "let a = 1 < 2\nprint(a < false)",
    ] {
        let error = compile(&parse(source).unwrap()).unwrap_err();
        assert_eq!(error.message, "'<' requires integer or float operands");
    }
}

#[test]
fn rejects_invalid_greater_than_operands_at_compile_time() {
    for expression in ["true > false", "\"a\" > \"b\"", "1 > true"] {
        let source = format!("print({expression})");
        let error = compile(&parse(&source).unwrap()).unwrap_err();
        assert_eq!(error.span, Span::new(6, 6 + expression.len()));
    }
    for source in [
        "let a = true\nlet copy = a\nprint(copy > false)",
        "let a = \"a\"\nprint(a > \"b\")",
        "let a = 1 > 2\nprint(a > false)",
    ] {
        let error = compile(&parse(source).unwrap()).unwrap_err();
        assert_eq!(error.message, "'>' requires integer or float operands");
    }
}

#[test]
fn rejects_invalid_ordering_operands_at_compile_time() {
    for expression in ["true >= false", "\"a\" >= \"b\"", "1 >= true"] {
        let source = format!("print({expression})");
        let error = compile(&parse(&source).unwrap()).unwrap_err();
        assert_eq!(error.span, Span::new(6, 6 + expression.len()));
    }
    for source in [
        "let a = true\nlet copy = a\nprint(copy >= false)",
        "let a = \"a\"\nprint(a >= \"b\")",
        "let a = 1 >= 2\nprint(a >= false)",
    ] {
        let error = compile(&parse(source).unwrap()).unwrap_err();
        assert_eq!(error.message, "'>=' requires integer or float operands");
    }
}

#[test]
fn rejects_invalid_ordering_operands_at_compile_time_less_than_or_equal() {
    for expression in ["true <= false", "\"a\" <= \"b\"", "1 <= true"] {
        let source = format!("print({expression})");
        let error = compile(&parse(&source).unwrap()).unwrap_err();
        assert_eq!(error.span, Span::new(6, 6 + expression.len()));
    }
    for source in [
        "let a = true\nlet copy = a\nprint(copy <= false)",
        "let a = \"a\"\nprint(a <= \"b\")",
        "let a = 1 <= 2\nprint(a <= false)",
    ] {
        let error = compile(&parse(source).unwrap()).unwrap_err();
        assert_eq!(error.message, "'<=' requires integer or float operands");
    }
}

#[test]
fn infers_equality_types_through_variable_copies() {
    let source = "let a = 10
let copy = a
let b = copy == 10
let c = b
print(c == true)";
    let code = compile(&parse(source).unwrap()).unwrap();
    assert_eq!(
        code.instructions
            .iter()
            .filter(|i| **i == Instruction::Equal)
            .count(),
        2
    );
    assert_eq!(code.local_count, 4);
    for source in [
        "let a = 10
print(a == true)",
        "let b = 1 == 1
print(b == 1)",
    ] {
        let error = compile(&parse(source).unwrap()).unwrap_err();
        assert!(error.message.contains("same type"));
    }
}

#[test]
fn compiles_float_literals_and_references() {
    for (literal, expected) in [
        ("1.25", 1.25_f64),
        ("-1.25", -1.25),
        ("42.0", 42.0),
        ("0.0", 0.0),
        ("-0.0", -0.0),
    ] {
        let source = format!("let value = {literal}\nlet copy = value\nprint(copy)\nprint(value)");
        let bytecode = compile(&parse(&source).unwrap()).unwrap();

        assert_eq!(
            bytecode,
            Bytecode {
                instructions: vec![
                    PushFloat(expected),
                    StoreLocal(0),
                    LoadLocal(0),
                    StoreLocal(1),
                    LoadLocal(1),
                    Instruction::Print,
                    LoadLocal(0),
                    Instruction::Print,
                ],
                local_count: 2,
            }
        );
        let PushFloat(actual) = &bytecode.instructions[0] else {
            panic!("expected float instruction");
        };
        assert_eq!(actual.to_bits(), expected.to_bits());
    }
}

#[test]
fn compiles_string_literals_and_references() {
    for text in ["", "hello world", "// not a comment"] {
        let source = format!("let text = \"{text}\"\nlet copy = text\nprint(copy)\nprint(text)");

        assert_eq!(
            compile(&parse(&source).unwrap()).unwrap(),
            Bytecode {
                instructions: vec![
                    PushString(text.to_owned()),
                    StoreLocal(0),
                    LoadLocal(0),
                    StoreLocal(1),
                    LoadLocal(1),
                    Instruction::Print,
                    LoadLocal(0),
                    Instruction::Print,
                ],
                local_count: 2,
            }
        );
    }
}

#[test]
fn compiles_literal_and_empty_print_statements() {
    let source = "print(42)\nprint(-1.25)\nprint(true)\nprint(false)\nprint(\"hello\")\nprint(\"\")\nprint()";

    assert_eq!(
        compile(&parse(source).unwrap()).unwrap(),
        Bytecode {
            instructions: vec![
                PushInteger(42),
                Instruction::Print,
                PushFloat(-1.25),
                Instruction::Print,
                PushBoolean(true),
                Instruction::Print,
                PushBoolean(false),
                Instruction::Print,
                PushString("hello".to_owned()),
                Instruction::Print,
                PushString(String::new()),
                Instruction::Print,
                Instruction::PrintNewline,
            ],
            local_count: 0,
        }
    );
}

#[test]
fn compiles_boolean_literals_and_references() {
    for (literal, value) in [("true", true), ("false", false)] {
        let source = format!("let enabled = {literal}\nlet copy = enabled\nlet count = 42");

        assert_eq!(
            compile(&parse(&source).unwrap()).unwrap(),
            Bytecode {
                instructions: vec![
                    PushBoolean(value),
                    StoreLocal(0),
                    LoadLocal(0),
                    StoreLocal(1),
                    PushInteger(42),
                    StoreLocal(2),
                ],
                local_count: 3,
            }
        );
    }
}

#[test]
fn compiles_empty_program() {
    assert_eq!(
        compile(&parse("").unwrap()).unwrap(),
        Bytecode {
            instructions: vec![],
            local_count: 0,
        }
    );
}

#[test]
fn compiles_integers_and_chained_references() {
    let program = parse("let count = 42\nlet limit = count\nlet maximum = limit").unwrap();

    assert_eq!(
        compile(&program).unwrap(),
        Bytecode {
            instructions: vec![
                PushInteger(42),
                StoreLocal(0),
                LoadLocal(0),
                StoreLocal(1),
                LoadLocal(1),
                StoreLocal(2),
            ],
            local_count: 3,
        }
    );
}

#[test]
fn rejects_unknown_self_and_forward_references() {
    for (source, name, end) in [
        ("let x = missing", "missing", 15),
        ("let x = x", "x", 9),
        ("let x = y\nlet y = 42", "y", 9),
    ] {
        assert_eq!(
            compile(&parse(source).unwrap()).unwrap_err(),
            CompileError {
                message: format!("undefined variable '{name}'"),
                span: Span::new(8, end),
            }
        );
    }
}

#[test]
fn reports_reference_span_in_later_statement() {
    let error = compile(&parse("let x = 42\nlet y = missing").unwrap()).unwrap_err();

    assert_eq!(error.message, "undefined variable 'missing'");
    assert_eq!(error.span, Span::new(19, 26));
}

#[test]
fn rejects_duplicate_declarations() {
    for (source, start, end) in [
        ("let x = 42\nlet x = 10", 11, 21),
        ("let x = 42\nlet x = x", 11, 20),
        ("let x = 42\nlet y = x\nlet x = 10", 21, 31),
    ] {
        assert_eq!(
            compile(&parse(source).unwrap()).unwrap_err(),
            CompileError {
                message: "variable 'x' is already declared".to_owned(),
                span: Span::new(start, end),
            },
            "source: {source:?}"
        );
    }
}

#[test]
fn rejects_duplicate_before_resolving_initializer() {
    let program = parse("let x = 42\nlet x = missing").unwrap();

    assert_eq!(
        compile(&program).unwrap_err(),
        CompileError {
            message: "variable 'x' is already declared".to_owned(),
            span: Span::new(11, 26),
        }
    );
}

#[test]
fn compilation_does_not_share_bindings_between_programs() {
    compile(&parse("let x = 42").unwrap()).unwrap();
    assert!(compile(&parse("let y = x").unwrap()).is_err());
}

#[test]
fn compiles_print_statement() {
    let program = parse("let count = 42\nprint(count)").unwrap();

    assert_eq!(
        compile(&program).unwrap(),
        Bytecode {
            instructions: vec![
                PushInteger(42),
                StoreLocal(0),
                LoadLocal(0),
                Instruction::Print,
            ],
            local_count: 1,
        }
    );
}

#[test]
fn rejects_printing_undefined_variable() {
    let program = parse("print(missing)").unwrap();

    assert_eq!(
        compile(&program).unwrap_err(),
        CompileError {
            message: "undefined variable 'missing'".to_owned(),
            span: Span::new(6, 13),
        }
    );
}

#[test]
fn compiles_not_equal_and_checks_types() {
    let code = compile(
        &parse(
            "let a = 10
let b = a != 20
print(b != false)",
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        code.instructions
            .iter()
            .filter(|i| **i == Instruction::NotEqual)
            .count(),
        2
    );
    for source in [
        "print(10 != true)",
        "let b = 1 != 2
print(b != 1)",
    ] {
        assert!(
            compile(&parse(source).unwrap())
                .unwrap_err()
                .message
                .contains("same type")
        );
    }
}
