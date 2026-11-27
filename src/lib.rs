//! Clap-compatible exit codes: `0` = ok, `1` = error, `2` = usage.
//!
//! This follows the clap convention (`USAGE = 2`), NOT `sysexits.h`
//! (which uses `64`). If you need `sysexits` values, use the `exitcode` crate.

use std::process::{ExitCode, Termination};

/// A process exit code following the clap convention.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct Exit(i32);

impl Exit {
    /// Successful exit (`0`).
    pub const OK: Self = Self(0);
    /// General failure (`1`).
    pub const ERROR: Self = Self(1);
    /// Command-line usage error (`2`), per clap convention.
    pub const USAGE: Self = Self(2);

    /// The raw code as `i32` (handy for `std::process::exit`).
    #[inline]
    #[must_use]
    pub const fn get(self) -> i32 {
        self.0
    }

    /// Convert into [`std::process::ExitCode`].
    ///
    /// Returns `None` if the code is outside `0..=255`. The convention
    /// values (`0`/`1`/`2`) always succeed, so this never truncates.
    #[inline]
    #[must_use]
    pub fn to_exit_code(self) -> Option<ExitCode> {
        // `ExitCode::from(u8)` is not yet const-stable, so this is a plain
        // (zero-cost) fn. The convention values (`0`/`1`/`2`) always fit.
        if 0 <= self.0 && self.0 <= 255 {
            Some(ExitCode::from(self.0 as u8))
        } else {
            None
        }
    }
}

/// Backwards-compatible free constants (same values as before).
pub const EXIT_OK: i32 = Exit::OK.get();
pub const EXIT_ERROR: i32 = Exit::ERROR.get();
pub const EXIT_USAGE: i32 = Exit::USAGE.get();

/// Convert an `i32` exit code into [`std::process::ExitCode`].
///
/// Returns `None` if `code` is outside `0..=255`. `0`/`1`/`2` always fit,
/// so the cast never truncates for conventional values.
#[inline]
#[must_use]
pub fn to_exit_code(code: i32) -> Option<ExitCode> {
    Exit(code).to_exit_code()
}

impl From<Exit> for ExitCode {
    #[inline]
    fn from(e: Exit) -> Self {
        // Convention values always fit; fall back to failure for out-of-range.
        e.to_exit_code().unwrap_or(ExitCode::FAILURE)
    }
}

impl Termination for Exit {
    #[inline]
    fn report(self) -> ExitCode {
        self.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values() {
        assert_eq!(EXIT_OK, 0);
        assert_eq!(EXIT_ERROR, 1);
        assert_eq!(EXIT_USAGE, 2);
    }

    #[test]
    fn exit_constants() {
        assert_eq!(Exit::OK.get(), 0);
        assert_eq!(Exit::ERROR.get(), 1);
        assert_eq!(Exit::USAGE.get(), 2);
    }

    #[test]
    fn to_exit_code_roundtrip() {
        assert_eq!(to_exit_code(0).unwrap(), ExitCode::from(0u8));
        assert_eq!(to_exit_code(2).unwrap(), ExitCode::from(2u8));
        assert!(to_exit_code(-1).is_none());
        assert!(to_exit_code(256).is_none());
    }
}
