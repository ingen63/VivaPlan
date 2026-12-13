use super::*;

/// The message `print!` panics with for the error `e`.
fn message(e: &io::Error) -> String {
    format!("failed printing to stdout: {e}")
}

#[test]
fn issue_441_ak1_closed_pipe_is_recognized() {
    for &code in BROKEN_PIPE_CODES {
        let e = io::Error::from_raw_os_error(code);
        assert_eq!(e.kind(), io::ErrorKind::BrokenPipe, "{code}");
        assert!(is_closed_stdout(&message(&e)), "{code}");
    }
    assert!(!BROKEN_PIPE_CODES.is_empty() || cfg!(not(any(unix, windows))));
}

#[test]
fn issue_441_ak2_other_write_errors_are_not_silenced() {
    // ENOSPC (no space left on device), EBADF, EIO: not a closed pipe.
    for code in [28, 9, 5] {
        let e = io::Error::from_raw_os_error(code);
        assert!(!is_closed_stdout(&message(&e)), "{e}");
    }
    let broken = io::Error::from_raw_os_error(BROKEN_PIPE_CODES[0]);
    // A closed standard error or another panic that mentions a closed pipe still reports.
    assert!(!is_closed_stdout(&format!("failed printing to stderr: {broken}")));
    assert!(!is_closed_stdout(&format!("other: {broken}")));
    assert!(!is_closed_stdout("failed printing to stdout: "));
}
