//! clap-compatible exit codes: 0 = ok, 1 = error, 2 = usage.
//! This is the clap convention (USAGE = 2), NOT sysexits.h (which uses 64).
//! If you need sysexits 64, use the `exitcode` crate instead.

/// Successful exit (0).
pub const EXIT_OK: i32 = 0;
/// General failure (1).
pub const EXIT_ERROR: i32 = 1;
/// Command-line usage error (2), per clap convention.
pub const EXIT_USAGE: i32 = 2;

/// Convert an exit code (`i32`) into `std::process::ExitCode`.
/// 0/1/2 all fit in `u8`, so the cast never truncates.
pub fn to_exit_code(code: i32) -> std::process::ExitCode {
    std::process::ExitCode::from(code as u8)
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
}
