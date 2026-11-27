# cli-exit-code

[![Crates.io](https://img.shields.io/crates/v/cli-exit-code.svg)](https://crates.io/crates/cli-exit-code)
[![Documentation](https://docs.rs/cli-exit-code/badge.svg)](https://docs.rs/cli-exit-code)
[![License](https://img.shields.io/crates/l/cli-exit-code.svg)](./LICENSE)

Tiny, dependency-free exit codes for **clap-compatible** CLI tools in Rust,
centered on an `Exit` type that implements [`std::process::Termination`]
so it can be returned directly from `main`.

## Why

Command-line tools are commonly scripted with `&&`, `||`, `if [ $? -eq 2 ]`, and
similar shell constructs. For those to work predictably, exit codes need to mean
the same thing across tools.

This crate codifies the **clap convention**:

| Code | Constant      | Meaning                    |
|------|---------------|----------------------------|
| `0`  | `Exit::OK`    | Successful exit            |
| `1`  | `Exit::ERROR` | General failure            |
| `2`  | `Exit::USAGE` | Command-line usage error   |

> This follows the clap convention (`USAGE = 2`), **not** `sysexits.h`
> (which uses `64` for usage errors). If you need the classic `sysexits.h`
> values, use the [`exitcode`](https://crates.io/crates/exitcode) crate instead.

## Installation

```toml
[dependencies]
cli-exit-code = "0.2"
```

## Usage

The idiomatic path: `Exit` implements [`Termination`], so just return it
from `main`:

```rust
use cli_exit_code::Exit;

fn main() -> Exit {
    match run() {
        Ok(()) => Exit::OK,
        Err(e) => {
            eprintln!("error: {e}");
            Exit::ERROR
        }
    }
}

fn run() -> Result<(), String> {
    // ... your logic ...
    Ok(())
}
```

For usage errors (bad flags, missing arguments, etc.), return `Exit::USAGE`:

```rust
use cli_exit_code::Exit;

fn main() -> Exit {
    // ...
    Exit::USAGE
}
```

## API

### `Exit`

`Exit` is a zero-cost `#[repr(transparent)]` wrapper around an `i32`
(same layout as the `i32` itself), with the convention values as associated
constants:

```rust
use cli_exit_code::Exit;

let code = Exit::USAGE;
assert_eq!(code.get(), 2); // raw i32, handy for std::process::exit
```

- `Exit::OK` / `Exit::ERROR` / `Exit::USAGE` — the conventional codes.
- `Exit::get()` — the raw code as `i32`, in a `const fn`.
- `Exit::to_exit_code()` — converts to `std::process::ExitCode`, returning
  `None` if the code is outside `0..=255`. Convention values always succeed,
  so nothing ever truncates.

### `to_exit_code`

```rust
pub fn to_exit_code(code: i32) -> Option<std::process::ExitCode>
```

Fallible conversion from an `i32` exit code to `std::process::ExitCode`
(same semantics as `Exit::to_exit_code`). Because `0`/`1`/`2` all fit in a
`u8`, the conventional values never produce `None`.

### `From` / `Termination`

`Exit` converts to `std::process::ExitCode` via `From` (out-of-range values
fall back to `ExitCode::FAILURE` rather than truncating), and implements
`Termination` so it can be returned from `main`.

### Backwards-compatible constants

`EXIT_OK`, `EXIT_ERROR`, and `EXIT_USAGE` are still exported as `i32`
constants (`0`/`1`/`2`), so existing `std::process::exit(EXIT_ERROR)` style
call sites keep compiling:

```rust
use cli_exit_code::{EXIT_OK, EXIT_ERROR, EXIT_USAGE};

assert_eq!(EXIT_OK, 0);
assert_eq!(EXIT_ERROR, 1);
assert_eq!(EXIT_USAGE, 2);
```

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

## Breaking changes (0.1 → 0.2)

- `to_exit_code` now returns `Option<std::process::ExitCode>` instead of a
  bare `ExitCode`: out-of-range codes are reported explicitly instead of
  silently truncating. If you want a total conversion, use `From<Exit>` for
  `ExitCode` (falls back to `ExitCode::FAILURE`).
- New: the `Exit` type, usable directly as `main`'s return type via
  `Termination`.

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

[`std::process::Termination`]: https://doc.rust-lang.org/std/process/trait.Termination.html
