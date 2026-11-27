# cli-exit-code

[![Crates.io](https://img.shields.io/crates/v/cli-exit-code.svg)](https://crates.io/crates/cli-exit-code)
[![Documentation](https://docs.rs/cli-exit-code/badge.svg)](https://docs.rs/cli-exit-code)
[![License](https://img.shields.io/crates/l/cli-exit-code.svg)](./LICENSE)

Tiny, dependency-free constants and helpers for **clap-compatible** process exit
codes in Rust.

## Why

Command-line tools are commonly scripted with `&&`, `||`, `if [ $? -eq 2 ]`, and
similar shell constructs. For those to work predictably, exit codes need to mean
the same thing across tools.

This crate codifies the **clap convention**:

| Code | Constant       | Meaning                    |
|------|----------------|----------------------------|
| `0`  | `EXIT_OK`      | Successful exit            |
| `1`  | `EXIT_ERROR`   | General failure            |
| `2`  | `EXIT_USAGE`   | Command-line usage error   |

> This follows the clap convention (`USAGE = 2`), **not** `sysexits.h`
> (which uses `64` for usage errors). If you need the classic `sysexits.h`
> values, use the [`exitcode`](https://crates.io/crates/exitcode) crate instead.

## Installation

```toml
[dependencies]
cli-exit-code = "0.1"
```

## Usage

```rust
use std::process::ExitCode;
use cli_exit_code::{EXIT_OK, EXIT_ERROR, EXIT_USAGE, to_exit_code};

fn main() -> ExitCode {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        return to_exit_code(EXIT_ERROR);
    }
    to_exit_code(EXIT_OK)
}

fn run() -> Result<(), String> {
    // ... your logic ...
    Ok(())
}
```

For usage errors (bad flags, missing arguments, etc.), return `EXIT_USAGE`:

```rust
use cli_exit_code::{EXIT_USAGE, to_exit_code};

fn main() -> to_exit_code::ReturnType {
    // ...
    std::process::exit(EXIT_USAGE);
}
```

### Constants

All constants are typed as `i32` so they drop straight into `std::process::exit`:

```rust
use cli_exit_code::{EXIT_OK, EXIT_ERROR, EXIT_USAGE};

assert_eq!(EXIT_OK, 0);
assert_eq!(EXIT_ERROR, 1);
assert_eq!(EXIT_USAGE, 2);
```

### `to_exit_code`

```rust
pub fn to_exit_code(code: i32) -> std::process::ExitCode
```

Converts an `i32` exit code into a `std::process::ExitCode`, suitable for
returning from `main`. Because `0`/`1`/`2` all fit in a `u8`, the internal
cast never truncates.

## Why `2` for usage errors?

`2` is what clap (and many Unix tools such as `grep`, `diff`, and bash
builtins) use to signal a command-line usage problem, distinct from a runtime
failure (`1`). Scripts can therefore tell "you called me wrong" apart from
"something broke while running".

## Relationship to `sysexits.h`

The BSD `sysexits.h` header defines `EX_USAGE = 64`. This crate deliberately
does **not** follow that scheme, because the clap/`2` convention is far more
widely expected by modern Rust CLI tooling. If you need `64`-style codes, use
the [`exitcode`](https://crates.io/crates/exitcode) crate.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](./LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](./LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

## Contributing

Contributions are welcome! Please open an issue or PR. Run the test suite with:

```bash
cargo test
```
