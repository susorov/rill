//! Compiles syntax trees into bytecode.
//!
//! Statements are compiled in source order. Local slots are numbered from
//! zero and each declaration becomes visible after its initializer.
//! Variables are visible until the end of their enclosing block.
//! Arithmetic requires numeric operands and preserves integer results when possible.
//! Equality accepts operands of the same type or two numeric operands.
//! Ordering comparisons require numeric operands.
//! Logical negation requires a boolean operand.
//! Logical conjunction and disjunction require booleans and short-circuit at runtime.
//! Compilation stops at the first error and discards partial bytecode.

use std::collections::HashMap;

use rill_syntax::ast::{
    BinaryOperator, Expression, ExpressionKind, Program, Statement, UnaryOperator,
};
use rill_syntax::span::Span;
use rill_vm::bytecode::{Bytecode, Instruction};

use crate::error::CompileError;

/// Compile a syntax tree into owned bytecode, resolving names and checking types.
///
/// Variables must be declared before use. Redeclaration and shadowing
/// of visible variables are prohibited.
/// Each call starts with empty locals and preserves statement order.
///
/// # Errors
///
/// Returns the first [`CompileError`] for undefined or duplicate variables,
/// invalid comparisons, non-boolean conditions or exhausted local slots.
/// Partial bytecode is discarded.
pub fn compile(program: &Program) -> Result<Bytecode, CompileError> {
    compile_program(program, None)
}

/// Compile with a sparse map from instruction indices to source byte offsets.
/// Only instructions annotated for runtime diagnostics have entries.
///
/// # Errors
///
/// Returns the same errors as [`compile`].
pub fn compile_with_source_map(
    program: &Program,
) -> Result<(Bytecode, HashMap<usize, usize>), CompileError> {
    let mut offsets = HashMap::new();
    let bytecode = compile_program(program, Some(&mut offsets))?;
    Ok((bytecode, offsets))
}

fn compile_program(
    program: &Program,
    source_map: Option<&mut HashMap<usize, usize>>,
) -> Result<Bytecode, CompileError> {
    let mut compiler = Compiler {
        locals: HashMap::new(),
        source_map,
        bytecode: Bytecode {
            instructions: Vec::new(),
            local_count: 0,
        },
    };

    compiler.compile_block(&program.statements)?;

    Ok(compiler.bytecode)
}

/// Types used by the compiler to check expressions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExpressionType {
    Integer,
    Float,
    Boolean,
    String,
}

impl ExpressionType {
    fn is_numeric(self) -> bool {
        matches!(self, Self::Integer | Self::Float)
    }
}

struct Local {
    slot: u32,
    value_type: ExpressionType,
}

struct Compiler<'a> {
    locals: HashMap<String, Local>,
    bytecode: Bytecode,
    source_map: Option<&'a mut HashMap<usize, usize>>,
}

impl Compiler<'_> {
    fn compile_block(&mut self, statements: &[Statement]) -> Result<(), CompileError> {
        for statement in statements {
            self.compile_statement(statement)?;
        }

        // Drop block bindings, but retain their allocated slots in the bytecode.
        for statement in statements {
            if let Statement::Let { name, .. } = statement {
                self.locals.remove(name);
            }
        }

        Ok(())
    }

    fn compile_statement(&mut self, statement: &Statement) -> Result<(), CompileError> {
        match statement {
            Statement::Let { name, value, span } => self.compile_let_statement(name, value, *span),

            Statement::Print { value, .. } => self.compile_print_statement(value.as_ref()),

            Statement::If {
                condition,
                then_branch,
                else_branch,
                ..
            } => self.compile_if_statement(condition, then_branch, else_branch.as_deref()),
        }
    }

    fn compile_let_statement(
        &mut self,
        name: &str,
        value: &Expression,
        span: Span,
    ) -> Result<(), CompileError> {
        if self.locals.contains_key(name) {
            return Err(CompileError {
                message: format!("variable '{name}' is already declared"),
                span,
            });
        }

        let value_type = self.compile_expression(value)?;

        let slot = self.bytecode.local_count;

        self.bytecode.local_count = slot.checked_add(1).ok_or_else(|| CompileError {
            message: "too many local variables".to_owned(),
            span,
        })?;

        self.emit(Instruction::StoreLocal(slot));

        self.locals
            .insert(name.to_owned(), Local { slot, value_type });

        Ok(())
    }

    fn compile_print_statement(&mut self, value: Option<&Expression>) -> Result<(), CompileError> {
        if let Some(value) = value {
            self.compile_expression(value)?;
            self.emit(Instruction::Print);
        } else {
            self.emit(Instruction::PrintNewline);
        }

        Ok(())
    }

    fn compile_if_statement(
        &mut self,
        condition: &Expression,
        then_branch: &[Statement],
        else_branch: Option<&[Statement]>,
    ) -> Result<(), CompileError> {
        if self.compile_expression(condition)? != ExpressionType::Boolean {
            return Err(CompileError {
                message: "if condition must be a boolean".into(),
                span: condition.span,
            });
        }

        // Patch forward jump targets once the branch lengths are known.
        let skip_then = self.emit(Instruction::JumpIfFalse(0));

        self.compile_block(then_branch)?;

        if let Some(else_branch) = else_branch {
            let skip_else = self.emit(Instruction::Jump(0));

            self.bytecode.instructions[skip_then] = Instruction::JumpIfFalse(self.position());

            self.compile_block(else_branch)?;

            self.bytecode.instructions[skip_else] = Instruction::Jump(self.position());
        } else {
            self.bytecode.instructions[skip_then] = Instruction::JumpIfFalse(self.position());
        }

        Ok(())
    }

    fn compile_expression(
        &mut self,
        expression: &Expression,
    ) -> Result<ExpressionType, CompileError> {
        let (instruction, value_type) = match &expression.kind {
            ExpressionKind::Integer(value) => {
                (Instruction::PushInteger(*value), ExpressionType::Integer)
            }

            ExpressionKind::Float(value) => (Instruction::PushFloat(*value), ExpressionType::Float),

            ExpressionKind::Boolean(value) => {
                (Instruction::PushBoolean(*value), ExpressionType::Boolean)
            }

            ExpressionKind::String(value) => (
                Instruction::PushString(value.clone()),
                ExpressionType::String,
            ),

            ExpressionKind::Identifier(name) => {
                let local = self.locals.get(name).ok_or_else(|| CompileError {
                    message: format!("undefined variable '{name}'"),
                    span: expression.span,
                })?;

                (Instruction::LoadLocal(local.slot), local.value_type)
            }

            ExpressionKind::Unary { operator, operand } => {
                return self.compile_unary_expression(*operator, operand, expression.span);
            }

            ExpressionKind::Binary {
                left,
                operator,
                right,
            } => {
                return self.compile_binary_expression(left, *operator, right, expression.span);
            }
        };

        self.emit(instruction);

        Ok(value_type)
    }

    fn compile_unary_expression(
        &mut self,
        operator: UnaryOperator,
        operand: &Expression,
        span: Span,
    ) -> Result<ExpressionType, CompileError> {
        let operand_type = self.compile_expression(operand)?;

        match operator {
            UnaryOperator::Not => {
                if operand_type != ExpressionType::Boolean {
                    return Err(CompileError {
                        message: "'!' requires a boolean operand".to_owned(),
                        span,
                    });
                }

                self.emit(Instruction::Not);
                Ok(ExpressionType::Boolean)
            }
        }
    }

    fn compile_binary_expression(
        &mut self,
        left: &Expression,
        operator: BinaryOperator,
        right: &Expression,
        span: Span,
    ) -> Result<ExpressionType, CompileError> {
        if operator == BinaryOperator::And {
            return self.compile_and_expression(left, right, span);
        }
        if operator == BinaryOperator::Or {
            return self.compile_or_expression(left, right, span);
        }

        let left_type = self.compile_expression(left)?;
        let right_type = self.compile_expression(right)?;

        let both_numeric = left_type.is_numeric() && right_type.is_numeric();
        let is_arithmetic = matches!(
            operator,
            BinaryOperator::Add
                | BinaryOperator::Subtract
                | BinaryOperator::Multiply
                | BinaryOperator::Divide
        );

        if !is_arithmetic && left_type != right_type && !both_numeric {
            return Err(CompileError {
                message: format!(
                    "cannot compare {left_type:?} with {right_type:?}: \
                     operands must have the same type or both be numeric"
                ),
                span,
            });
        }

        let (instruction, result_type, required_numeric) = match operator {
            BinaryOperator::And | BinaryOperator::Or => {
                unreachable!("logical conjunction and disjunction are compiled separately")
            }
            BinaryOperator::Add => (
                Instruction::Add,
                numeric_result(left_type, right_type),
                Some("+"),
            ),
            BinaryOperator::Subtract => (
                Instruction::Subtract,
                numeric_result(left_type, right_type),
                Some("-"),
            ),
            BinaryOperator::Multiply => (
                Instruction::Multiply,
                numeric_result(left_type, right_type),
                Some("*"),
            ),
            BinaryOperator::Divide => (
                Instruction::Divide,
                numeric_result(left_type, right_type),
                Some("/"),
            ),
            BinaryOperator::Equal => (Instruction::Equal, ExpressionType::Boolean, None),
            BinaryOperator::NotEqual => (Instruction::NotEqual, ExpressionType::Boolean, None),
            BinaryOperator::GreaterThan => {
                (Instruction::GreaterThan, ExpressionType::Boolean, Some(">"))
            }
            BinaryOperator::GreaterThanOrEqual => (
                Instruction::GreaterThanOrEqual,
                ExpressionType::Boolean,
                Some(">="),
            ),
            BinaryOperator::LessThan => (Instruction::LessThan, ExpressionType::Boolean, Some("<")),
            BinaryOperator::LessThanOrEqual => (
                Instruction::LessThanOrEqual,
                ExpressionType::Boolean,
                Some("<="),
            ),
        };

        if let Some(symbol) = required_numeric
            && !both_numeric
        {
            return Err(CompileError {
                message: format!("'{symbol}' requires integer or float operands"),
                span,
            });
        }

        if is_arithmetic {
            self.emit_at(instruction, span);
        } else {
            self.emit(instruction);
        }

        Ok(result_type)
    }

    fn compile_and_expression(
        &mut self,
        left: &Expression,
        right: &Expression,
        span: Span,
    ) -> Result<ExpressionType, CompileError> {
        if self.compile_expression(left)? != ExpressionType::Boolean {
            return Err(CompileError {
                message: "'&&' requires boolean operands".to_owned(),
                span,
            });
        }

        // JumpIfFalse consumes the left operand. Restore false on the skipped path.
        let skip_right = self.emit(Instruction::JumpIfFalse(0));
        if self.compile_expression(right)? != ExpressionType::Boolean {
            return Err(CompileError {
                message: "'&&' requires boolean operands".to_owned(),
                span,
            });
        }
        let skip_false = self.emit(Instruction::Jump(0));
        self.bytecode.instructions[skip_right] = Instruction::JumpIfFalse(self.position());
        self.emit(Instruction::PushBoolean(false));
        self.bytecode.instructions[skip_false] = Instruction::Jump(self.position());

        Ok(ExpressionType::Boolean)
    }

    fn compile_or_expression(
        &mut self,
        left: &Expression,
        right: &Expression,
        span: Span,
    ) -> Result<ExpressionType, CompileError> {
        if self.compile_expression(left)? != ExpressionType::Boolean {
            return Err(CompileError {
                message: "'||' requires boolean operands".to_owned(),
                span,
            });
        }

        // JumpIfFalse consumes the left operand. Restore true on the skipped path.
        let evaluate_right = self.emit(Instruction::JumpIfFalse(0));
        self.emit(Instruction::PushBoolean(true));
        let skip_right = self.emit(Instruction::Jump(0));
        self.bytecode.instructions[evaluate_right] = Instruction::JumpIfFalse(self.position());

        if self.compile_expression(right)? != ExpressionType::Boolean {
            return Err(CompileError {
                message: "'||' requires boolean operands".to_owned(),
                span,
            });
        }
        self.bytecode.instructions[skip_right] = Instruction::Jump(self.position());

        Ok(ExpressionType::Boolean)
    }

    /// Returns the index at which the next instruction will be emitted.
    fn position(&self) -> usize {
        self.bytecode.instructions.len()
    }

    fn emit_at(&mut self, instruction: Instruction, span: Span) {
        let index = self.emit(instruction);
        if let Some(map) = &mut self.source_map {
            map.insert(index, span.start);
        }
    }

    fn emit(&mut self, instruction: Instruction) -> usize {
        let index = self.position();
        self.bytecode.instructions.push(instruction);
        index
    }
}

fn numeric_result(left: ExpressionType, right: ExpressionType) -> ExpressionType {
    if left == ExpressionType::Float || right == ExpressionType::Float {
        ExpressionType::Float
    } else {
        ExpressionType::Integer
    }
}
