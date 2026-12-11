# Contributing

Thanks for your interest in contributing to `arithlib`.

`arithlib` is a small arithmetic expression parser and evaluator. Changes should preserve the library's focused scope, predictable behavior, and dependency-free design unless a change is explicitly intended to alter those goals.

## Development requirements

You need a working Rust toolchain with Cargo.

## Get the source

```sh
git clone https://github.com/havinaccount/arithlib.git
cd arithlib
```

## Run the tests

```sh
cargo test
```

Run the full test suite after making a change. Add tests for new behavior and for bugs that have been fixed.

## Check formatting

```sh
cargo fmt --check
```

To apply formatting:

```sh
cargo fmt
```

## Run Clippy

```sh
cargo clippy --all-targets
```

Address relevant warnings introduced by your changes.

## Guidelines

- Keep the implementation free of external dependencies unless there is a clear reason to add one.
- Preserve checked arithmetic behavior.
- Return errors for invalid expressions and arithmetic failures instead of panicking.
- Add tests for parser and evaluator behavior.
- Update the documentation when public behavior or supported syntax changes.
- Do not document a feature as supported until it is implemented and tested.

## Pull requests

When submitting a change, include a concise explanation of the problem and solution. Mention relevant tests and any behavior that users should know about.
