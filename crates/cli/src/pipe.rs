//! #441: A reader that closes the output early (`vivaplan schema | head -1`) ends the command line quietly.
//!
//! `println!` panics when the standard output is a closed pipe. The panic hook recognizes exactly this panic and ends
//! the process with exit code 0 and without a message; every other panic, including other write errors on the
//! standard output, keeps the default hook (message on stderr, exit code 101). `vivaplan mcp` writes through its own
//! writer and handles its errors itself, so it is not affected.

use std::io;
use std::process;

/// Operating system error codes of a closed pipe.
#[cfg(unix)]
const BROKEN_PIPE_CODES: &[i32] = &[32]; // EPIPE (Linux, macOS)
#[cfg(windows)]
const BROKEN_PIPE_CODES: &[i32] = &[109, 232]; // ERROR_BROKEN_PIPE, ERROR_NO_DATA
#[cfg(not(any(unix, windows)))]
const BROKEN_PIPE_CODES: &[i32] = &[];

/// Whether `message` is the panic of `print!`/`println!` on a closed standard output.
pub(crate) fn is_closed_stdout(message: &str) -> bool {
    message
        .strip_prefix("failed printing to stdout: ")
        .is_some_and(|cause| {
            BROKEN_PIPE_CODES
                .iter()
                .any(|&code| cause == io::Error::from_raw_os_error(code).to_string())
        })
}

/// Installs the panic hook: a closed standard output ends the process quietly with exit code 0.
pub(crate) fn exit_quietly_on_closed_stdout() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if info.payload_as_str().is_some_and(is_closed_stdout) {
            process::exit(0);
        }
        default(info);
    }));
}

#[cfg(test)]
mod tests;
