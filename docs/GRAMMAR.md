# Rill Grammar

## Syntax

```rill
let name = "Rill"
let version = 1
let active = true

print(name)
print(version)
print()
```

Separate consecutive statements with a newline, including inside blocks. Blank lines are allowed, and the final newline is optional.

## Data Types

Rill supports four data types:

- `int` - 64-bit signed integers (`i64`)
- `float` - 64-bit floating point numbers (`f64`)
- `bool` - `true` or `false`
- `string` - text enclosed in double quotes

Numeric literal overflow is rejected. Numbers cannot contain spaces.

## Variables

Variables are declared using `let` and must be initialized.

Names may contain letters, digits, and underscores, but cannot start with a digit. Names are case sensitive.

Variables must be declared before use. Redeclaration and reassignment are not allowed.

Reserved words: `let`, `if`, `else`, `int`, `float`, `bool`, `true`, `false`, `print`.

## Conditionals

`if (condition) { ... }` executes its block when the condition is true, with an
optional `else { ... }` block for false. Conditions must be boolean; parentheses
around the condition are required. Both branches are checked at compile time.

```rill
if (10 > 5) {
    print("greater")
} else {
    print("not greater")
}
```

The opening brace can appear on the next line. The `else` keyword may follow
the closing brace on the same line or after blank lines and comments.
Blocks may be empty or contain nested conditionals. `else if` is not supported;
use a nested `if` inside an `else` block.

Variables declared inside a block are visible only within that block.
They cannot shadow visible outer variables. Separate branches may declare the
same name.

## Printing

`print(value)` outputs a value followed by a newline.

`print()` outputs an empty line.

Values can be literals, previously declared variables, or comparisons.

## Comments and Strings

Comments start with `//` and continue to the end of the line.

Spaces and tabs are ignored outside strings.

Strings use double quotes. They cannot contain double quotes or newlines. Backslashes are treated as normal characters; escape sequences are not supported.

## Comparisons

`==` tests equality and `!=` tests inequality: `let b = 10 != 20`.
Both return a boolean and require operands of the same type or two numeric
operands (integers or floats). Other mixed types are compile time errors. Strings compare by
content; floats use exact numeric equality, so `0.0 != -0.0` is false.
`>=` tests whether the left number is greater than or equal to the right:
`print(10 >= 5)`. Each operand must be an integer or a float.
The result is a boolean. Strings and booleans are rejected
at compile time. `0.0 >= -0.0` is true.

`<=` tests whether the left number is less than or equal to the right:
`print(5 <= 10)`. It uses the same numeric type rules as `>=` and returns a
boolean. `0.0 <= -0.0` is true.

`>` tests whether the left number is strictly greater than the right:
`print(10 > 5)`. It uses the same numeric type rules as `>=` and returns a
boolean. Equal values return false, including `0.0 > -0.0`.

`<` tests whether the left number is strictly less than the right:
`print(5 < 10)`. It uses the same numeric type rules as `>` and returns a
boolean. Equal values return false, including `0.0 < -0.0`.

For all six comparison operators, comparing an integer with a float promotes
the integer to `f64`: `1 == 1.0` and `1 < 1.5` are true. This conversion can
round integers outside the exact range from `-2^53` to `2^53`; for example,
`9007199254740993 == 9007199254740992.0` is true. Comparing two integers retains
full `i64` precision. Promotion does not change the types or values of variables.

Comparisons cannot be chained.

## Arithmetic

Rill supports `+`, `-`, `*`, and `/` for integer and floating-point values.
Multiplication and division bind
more tightly than addition and subtraction, and operators at the same precedence
are left-associative. Mixed integer/float arithmetic promotes the integer to
`f64`. Integer division truncates toward zero. Integer overflow and division by
zero are runtime errors; floating-point overflow follows IEEE 754 behavior.
Parentheses override the normal precedence: `(1 + 2) * 3` evaluates to `9`.

Negative numeric literals remain supported. The sign must immediately precede
the number, so `-1` is valid while `- 1` is not.

## Logical Negation

Unary `!` negates a boolean value, including repeated negation
(`!!flag`). `!` binds more tightly than arithmetic and comparisons; use
parentheses to negate a whole comparison, as in `!(1 == 2)`. Operand type
checking belongs to the compiler; integers, floats, and strings are rejected.

## Logical Conjunction

`left && right` returns true when both operands are true. Both operands must
be boolean and are checked at compile time. At runtime, the right operand is
evaluated only when the left operand is true. For example,
`false && (1 / 0 == 0)` returns false without dividing by zero.

`&&` binds less tightly than comparisons, arithmetic, and unary `!`. Chains associate to the
left: `a && b && c` parses as `(a && b) && c`. Parentheses can override grouping.
A standalone `&` is a lexical error.

## Logical Disjunction

`left || right` returns true when either operand is true. Both operands must
be boolean and are checked at compile time. At runtime, the right operand is
evaluated only when the left operand is false. For example,
`true || (1 / 0 == 0)` returns true without dividing by zero.

`||` binds less
tightly than `&&`, comparisons, arithmetic, and unary `!`. Chains associate to
the left: `a || b || c` parses as `(a || b) || c`. Parentheses can override grouping.
A standalone `|` is a lexical error.

## Limitations

Rill currently does not support type annotations, loops, or variable reassignment.

Line endings can be LF, CRLF, or CR.
