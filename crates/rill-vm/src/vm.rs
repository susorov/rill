//! Bytecode execution and runtime errors.

use std::fmt;

use crate::bytecode::{Bytecode, Instruction};
use crate::value::Value;

/// An invalid runtime state encountered by an instruction.
#[derive(Debug, PartialEq, Eq)]
pub enum VmError {
    /// A local-slot index is outside the allocated range.
    InvalidLocal(u32),
    /// A local slot was read before a value was stored.
    UninitializedLocal(u32),
    /// The stack contains fewer operands than the instruction requires.
    StackUnderflow,
    /// Comparison operands have unsupported types.
    TypeMismatch,
    /// Arithmetic operands are not integers or floats.
    InvalidArithmeticOperands,
    /// Logical negation's operand is not a boolean.
    InvalidNotOperand,
    /// An integer arithmetic result is outside the `i64` range.
    ArithmeticOverflow,
    /// The right operand of division is zero.
    DivisionByZero,
    /// A conditional jump's operand is not a boolean.
    InvalidCondition,
    /// A jump target is not forward or exceeds the instruction count.
    InvalidJumpTarget(usize),
}

impl fmt::Display for VmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLocal(slot) => write!(f, "invalid local slot {slot}"),
            Self::UninitializedLocal(slot) => {
                write!(f, "uninitialized local slot {slot}")
            }
            Self::TypeMismatch => write!(f, "invalid operand types for comparison"),
            Self::InvalidArithmeticOperands => write!(f, "arithmetic requires numeric operands"),
            Self::InvalidNotOperand => write!(f, "logical negation requires a boolean operand"),
            Self::ArithmeticOverflow => write!(f, "integer arithmetic overflow"),
            Self::DivisionByZero => write!(f, "division by zero"),
            Self::InvalidCondition => write!(f, "conditional jump requires a boolean"),
            Self::InvalidJumpTarget(target) => write!(f, "invalid jump target {target}"),
            Self::StackUnderflow => write!(f, "operand stack underflow"),
        }
    }
}

impl std::error::Error for VmError {}

/// Execution state for borrowed bytecode.
#[derive(Debug)]
pub struct Vm<'a> {
    bytecode: &'a Bytecode,
    instruction_pointer: usize,
    stack: Vec<Value>,
    locals: Vec<Option<Value>>,
}

impl<'a> Vm<'a> {
    /// Start at instruction zero with an empty stack and uninitialized locals.
    /// The VM borrows the bytecode without validating its instructions.
    pub fn new(bytecode: &'a Bytecode) -> Self {
        Self {
            bytecode,
            instruction_pointer: 0,
            stack: Vec::new(),
            locals: vec![None; bytecode.local_count as usize],
        }
    }

    /// Return the current operand stack, from bottom to top.
    pub fn stack(&self) -> &[Value] {
        &self.stack
    }

    /// Return local slots in index order; `None` marks an uninitialized slot.
    pub fn locals(&self) -> &[Option<Value>] {
        &self.locals
    }

    /// Return the next instruction's index, or the instruction count after completion.
    pub fn instruction_pointer(&self) -> usize {
        self.instruction_pointer
    }

    /// Execute from the current instruction to the end, printing to stdout.
    /// Calling this again after completion does nothing.
    ///
    /// # Errors
    ///
    /// Returns [`VmError`] on an invalid runtime state. The failing instruction
    /// leaves the stack, locals, and instruction pointer unchanged.
    ///
    /// # Panics
    ///
    /// Panics if writing to stdout fails.
    pub fn run(&mut self) -> Result<(), VmError> {
        while let Some(instruction) = self.bytecode.instructions.get(self.instruction_pointer) {
            let mut next = self.instruction_pointer + 1;
            match instruction {
                Instruction::PushInteger(value) => {
                    self.stack.push(Value::Integer(*value));
                }
                Instruction::PushFloat(value) => {
                    self.stack.push(Value::Float(*value));
                }
                Instruction::PushBoolean(value) => {
                    self.stack.push(Value::Boolean(*value));
                }
                Instruction::PushString(value) => {
                    self.stack.push(Value::String(value.clone()));
                }
                Instruction::StoreLocal(slot) => {
                    let index = self.local_index(*slot)?;
                    let value = self.stack.pop().ok_or(VmError::StackUnderflow)?;
                    self.locals[index] = Some(value);
                }
                Instruction::LoadLocal(slot) => {
                    let index = self.local_index(*slot)?;
                    let value = self.locals[index]
                        .clone()
                        .ok_or(VmError::UninitializedLocal(*slot))?;
                    self.stack.push(value);
                }
                Instruction::JumpIfFalse(target) => {
                    let target = self.jump_target(*target)?;
                    let Value::Boolean(condition) =
                        self.stack.last().ok_or(VmError::StackUnderflow)?
                    else {
                        return Err(VmError::InvalidCondition);
                    };
                    if !condition {
                        next = target;
                    }
                    self.stack.pop();
                }
                Instruction::Jump(target) => next = self.jump_target(*target)?,
                Instruction::Add => {
                    self.binary(|left, right| arithmetic(left, right, Arithmetic::Add))?;
                }
                Instruction::Subtract => {
                    self.binary(|left, right| arithmetic(left, right, Arithmetic::Subtract))?;
                }
                Instruction::Multiply => {
                    self.binary(|left, right| arithmetic(left, right, Arithmetic::Multiply))?;
                }
                Instruction::Divide => {
                    self.binary(|left, right| arithmetic(left, right, Arithmetic::Divide))?;
                }
                Instruction::Not => {
                    let Value::Boolean(value) =
                        self.stack.last_mut().ok_or(VmError::StackUnderflow)?
                    else {
                        return Err(VmError::InvalidNotOperand);
                    };
                    *value = !*value;
                }
                Instruction::Equal => {
                    self.binary(|left, right| Ok(Value::Boolean(equal(left, right)?)))?;
                }
                Instruction::NotEqual => {
                    self.binary(|left, right| Ok(Value::Boolean(!equal(left, right)?)))?;
                }
                Instruction::LessThan => {
                    self.binary(|left, right| Ok(Value::Boolean(less_than(left, right)?)))?;
                }
                Instruction::GreaterThan => {
                    self.binary(|left, right| Ok(Value::Boolean(greater_than(left, right)?)))?;
                }
                Instruction::GreaterThanOrEqual => {
                    self.binary(|left, right| {
                        Ok(Value::Boolean(greater_than_or_equal(left, right)?))
                    })?;
                }
                Instruction::LessThanOrEqual => {
                    self.binary(|left, right| {
                        Ok(Value::Boolean(less_than_or_equal(left, right)?))
                    })?;
                }
                Instruction::Print => {
                    let value = self.stack.pop().ok_or(VmError::StackUnderflow)?;

                    match value {
                        Value::Integer(value) => println!("{value}"),
                        Value::Float(value) => println!("{value}"),
                        Value::Boolean(value) => println!("{value}"),
                        Value::String(value) => println!("{value}"),
                    }
                }
                Instruction::PrintNewline => {
                    println!();
                }
            }

            self.instruction_pointer = next;
        }

        Ok(())
    }

    fn jump_target(&self, target: usize) -> Result<usize, VmError> {
        if target <= self.instruction_pointer || target > self.bytecode.instructions.len() {
            return Err(VmError::InvalidJumpTarget(target));
        }
        Ok(target)
    }

    fn binary(
        &mut self,
        operation: impl FnOnce(&Value, &Value) -> Result<Value, VmError>,
    ) -> Result<(), VmError> {
        let len = self.stack.len();
        if len < 2 {
            return Err(VmError::StackUnderflow);
        }

        let result = operation(&self.stack[len - 2], &self.stack[len - 1])?;

        self.stack.truncate(len - 2);
        self.stack.push(result);
        Ok(())
    }

    fn local_index(&self, slot: u32) -> Result<usize, VmError> {
        let index = slot as usize;

        if index >= self.locals.len() {
            return Err(VmError::InvalidLocal(slot));
        }

        Ok(index)
    }
}

#[derive(Debug, Clone, Copy)]
enum Arithmetic {
    Add,
    Subtract,
    Multiply,
    Divide,
}

fn arithmetic(left: &Value, right: &Value, operation: Arithmetic) -> Result<Value, VmError> {
    match (left, right) {
        (Value::Integer(left), Value::Integer(right)) => {
            let result = match operation {
                Arithmetic::Add => left.checked_add(*right),
                Arithmetic::Subtract => left.checked_sub(*right),
                Arithmetic::Multiply => left.checked_mul(*right),
                Arithmetic::Divide if *right == 0 => return Err(VmError::DivisionByZero),
                Arithmetic::Divide => left.checked_div(*right),
            };
            result
                .map(Value::Integer)
                .ok_or(VmError::ArithmeticOverflow)
        }
        (Value::Float(left), Value::Float(right)) => float_arithmetic(*left, *right, operation),
        (Value::Float(left), Value::Integer(right)) => {
            float_arithmetic(*left, *right as f64, operation)
        }
        (Value::Integer(left), Value::Float(right)) => {
            float_arithmetic(*left as f64, *right, operation)
        }
        _ => Err(VmError::InvalidArithmeticOperands),
    }
}

fn float_arithmetic(left: f64, right: f64, operation: Arithmetic) -> Result<Value, VmError> {
    if matches!(operation, Arithmetic::Divide) && right == 0.0 {
        return Err(VmError::DivisionByZero);
    }

    let result = match operation {
        Arithmetic::Add => left + right,
        Arithmetic::Subtract => left - right,
        Arithmetic::Multiply => left * right,
        Arithmetic::Divide => left / right,
    };
    Ok(Value::Float(result))
}

fn equal(left: &Value, right: &Value) -> Result<bool, VmError> {
    match (left, right) {
        (Value::Integer(a), Value::Integer(b)) => Ok(a == b),
        (Value::Float(a), Value::Float(b)) => Ok(a == b),
        (Value::Float(a), Value::Integer(b)) => Ok(*a == *b as f64),
        (Value::Integer(a), Value::Float(b)) => Ok((*a as f64) == *b),
        (Value::Boolean(a), Value::Boolean(b)) => Ok(a == b),
        (Value::String(a), Value::String(b)) => Ok(a == b),
        _ => Err(VmError::TypeMismatch),
    }
}

fn less_than(left: &Value, right: &Value) -> Result<bool, VmError> {
    match (left, right) {
        (Value::Integer(a), Value::Integer(b)) => Ok(a < b),
        (Value::Float(a), Value::Float(b)) => Ok(a < b),
        (Value::Float(a), Value::Integer(b)) => Ok(*a < *b as f64),
        (Value::Integer(a), Value::Float(b)) => Ok((*a as f64) < *b),
        _ => Err(VmError::TypeMismatch),
    }
}

fn greater_than(left: &Value, right: &Value) -> Result<bool, VmError> {
    match (left, right) {
        (Value::Integer(a), Value::Integer(b)) => Ok(a > b),
        (Value::Float(a), Value::Float(b)) => Ok(a > b),
        (Value::Float(a), Value::Integer(b)) => Ok(*a > *b as f64),
        (Value::Integer(a), Value::Float(b)) => Ok((*a as f64) > *b),
        _ => Err(VmError::TypeMismatch),
    }
}

fn greater_than_or_equal(left: &Value, right: &Value) -> Result<bool, VmError> {
    match (left, right) {
        (Value::Integer(a), Value::Integer(b)) => Ok(a >= b),
        (Value::Float(a), Value::Float(b)) => Ok(a >= b),
        (Value::Float(a), Value::Integer(b)) => Ok(*a >= *b as f64),
        (Value::Integer(a), Value::Float(b)) => Ok((*a as f64) >= *b),
        _ => Err(VmError::TypeMismatch),
    }
}

fn less_than_or_equal(left: &Value, right: &Value) -> Result<bool, VmError> {
    match (left, right) {
        (Value::Integer(a), Value::Integer(b)) => Ok(a <= b),
        (Value::Float(a), Value::Float(b)) => Ok(a <= b),
        (Value::Float(a), Value::Integer(b)) => Ok(*a <= *b as f64),
        (Value::Integer(a), Value::Float(b)) => Ok((*a as f64) <= *b),
        _ => Err(VmError::TypeMismatch),
    }
}
