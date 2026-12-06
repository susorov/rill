# Rill bytecode

Run `rill --bytecode example.rill` to inspect a program without executing it.
The VM executes instructions in order, using a stack and numbered local slots
starting at zero.

## Instructions

| Instruction | Stack effect | Behavior |
| --- | --- | --- |
| `PUSH_INTEGER value` | `[] → [value]` | Push a signed 64-bit integer. |
| `PUSH_FLOAT value` | `[] → [value]` | Push a 64-bit float. |
| `PUSH_BOOLEAN value` | `[] → [value]` | Push `true` or `false`. |
| `PUSH_STRING value` | `[] → [value]` | Push a string. |
| `STORE_LOCAL slot` | `[value] → []` | Store the top value in a local slot. |
| `LOAD_LOCAL slot` | `[] → [value]` | Push a copy of a local slot's value. |
| `JUMP_IF_FALSE target` | `[bool] → []` | Pop the condition, jump if false, otherwise continue. |
| `JUMP target` | `[] → []` | Continue at the target instruction. |
| `ADD` | `[left, right] → [result]` | Add two numbers. |
| `SUBTRACT` | `[left, right] → [result]` | Subtract `right` from `left`. |
| `MULTIPLY` | `[left, right] → [result]` | Multiply two numbers. |
| `DIVIDE` | `[left, right] → [result]` | Divide `left` by `right`. |
| `NOT` | `[bool] → [bool]` | Negate the top boolean. |
| `EQUAL` | `[left, right] → [bool]` | Compare `left == right`. |
| `NOT_EQUAL` | `[left, right] → [bool]` | Compare `left != right`. |
| `GREATER_THAN` | `[left, right] → [bool]` | Compare `left > right`. |
| `GREATER_THAN_OR_EQUAL` | `[left, right] → [bool]` | Compare `left >= right`. |
| `LESS_THAN` | `[left, right] → [bool]` | Compare `left < right`. |
| `LESS_THAN_OR_EQUAL` | `[left, right] → [bool]` | Compare `left <= right`. |
| `PRINT` | `[value] → []` | Print the value followed by a newline. |
| `PRINT_NEWLINE` | `[] → []` | Print an empty line. |

Arithmetic requires two numeric values. Integer pairs produce an integer; mixed
pairs promote the integer to `f64`. Integer operations are checked for overflow,
and integer division truncates toward zero. Division by integer or floating-point
zero is an error. Floating-point overflow follows IEEE 754 behavior.

Equality accepts any two values of the same type or two numeric values. Ordering
requires two numeric values. When one operand is an integer and the other is a
float, the VM converts the integer to `f64` before comparing. This may round
large integers; integer-only comparisons retain full `i64` precision. Other
mixed types are rejected at compile time and checked by the VM. Strings compare
by content; floats use exact numeric comparisons. With NaN, `!=` returns true
and the other comparison operators return false.

Jump targets are absolute, zero-based instruction indices and must be strictly
after the current instruction. A target equal to the instruction count ends
execution; backward, self, and larger targets are invalid, even when a
conditional jump would not be taken. Local slots are allocated for declarations
in both branches and are not reused when a block ends.

The compiler implements `left && right` with forward jumps. `JUMP_IF_FALSE`
consumes the left boolean and skips the right operand when false, pushing
`false` instead. When true, the right operand supplies the result. Both paths
leave exactly one boolean on the stack; no dedicated `AND` instruction is needed.

For `left || right`, `JUMP_IF_FALSE` consumes the left boolean and jumps to the
right operand when false. When true, the compiler emits `PUSH_BOOLEAN true`
and a jump past the right operand. Both paths leave one boolean on the stack;
no dedicated `OR` instruction is needed.

The VM reports invalid or uninitialized local slots, insufficient stack operands,
invalid operand types (including non-boolean negation operands), integer overflow, division by zero, non-boolean conditions,
and invalid jump targets. These errors preserve the failing instruction's
stack and locals and leave the instruction pointer unchanged.

## Example

```rill
let count = 42
print(count >= 40)
```

```text
PUSH_INTEGER 42
STORE_LOCAL 0
LOAD_LOCAL 0
PUSH_INTEGER 40
GREATER_THAN_OR_EQUAL
PRINT
```

The comparison consumes `42` and `40`, pushes `true`, and `PRINT` consumes and
prints that result.
