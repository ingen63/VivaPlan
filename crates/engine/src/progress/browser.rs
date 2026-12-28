//! #498: Progress of a job for the page in the browser. Tested by `make wasm` (`tests/wasm/main.rs`).

#[link(wasm_import_module = "host")]
unsafe extern "C" {
    /// Runs computed so far and their estimated total. The page decides how often it shows them.
    safe fn progress(done: f64, total: f64);
    /// Return paths generated so far and their number; `done == total` ends a preparation.
    safe fn preparing(done: f64, total: f64);
}

pub(super) fn report(done: u64, total: u64) {
    progress(done as f64, total as f64);
}

/// `f(0..n)`, telling the page how far it is.
pub fn prepare<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync + Send) -> Vec<T> {
    let step = (n / 100).max(1);
    let one = |i| {
        let value = f(i);
        if (i + 1) % step == 0 || i + 1 == n {
            preparing((i + 1) as f64, n as f64);
        }
        value
    };
    (0..n).map(one).collect()
}
