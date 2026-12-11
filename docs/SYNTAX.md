# Expression syntax

`arithlib` currently supports a deliberately limited arithmetic expression language.

## Supported operators

| Operator | Operation      | Precedence |
|----------|----------------|-----------:|
| `+`      | Addition       |          1 |
| `-`      | Subtraction    |          1 |
| `*`      | Multiplication |          2 |
| `/`      | Division       |          2 |

A higher precedence means that the operator is evaluated before operators with lower precedence.

## Parentheses

Parentheses can be used to group expressions and override the normal precedence rules.

```text
1 + 2 * 3
```

Multiplication is evaluated first, producing `7`.

```text
(1 + 2) * 3
```

The parenthesized addition is evaluated first, producing `9`.

## Associativity

Binary operators are left-associative.

For example:

```text
20 / 5 / 2
```

is grouped as:

```text
(20 / 5) / 2
```

It evaluates to `2`.

## Integer arithmetic

Numbers are represented as signed 64-bit integers (`i64`). The evaluator uses checked arithmetic so that integer overflow is reported as an error rather than silently wrapping.

Division is integer division. It does not produce a floating-point result.

Division by zero is an evaluation error.

## Unsupported syntax

The current implementation does not support:

- Floating-point literals such as `3.14`.
- Unary operators such as a standalone negative sign.
- Variables or named constants.
- Function calls.
- Exponentiation.
- Modulo.
- Implicit multiplication.

These are limitations of the current expression language, not syntax that users should assume will work.

## Example expressions

The following expressions use supported syntax:

| Expression    | Result |
|---------------|-------:|
| `1 + 2`       |    `3` |
| `2 + 3 * 4`   |   `14` |
| `(2 + 3) * 4` |   `20` |
| `20 / 5 / 2`  |    `2` |
| `18 - 6 / 2`  |   `15` |

Use `calculate` to evaluate an expression and handle its returned `Result`. See [Usage](USAGE.md).
