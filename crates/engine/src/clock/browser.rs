//! #496: Clock of the page for WebAssembly in the browser. Tested by `make wasm` (`tests/wasm/main.rs`).

use std::time::Duration;

#[link(wasm_import_module = "host")]
unsafe extern "C" {
    /// Milliseconds since any fixed point in time, never running backwards.
    safe fn now_ms() -> f64;
    /// Milliseconds since 1970-01-01 (UTC).
    safe fn epoch_ms() -> f64;
}

/// Point in time of the clock of the page, used like `std::time::Instant`.
#[derive(Clone, Copy, Debug)]
pub struct Instant(f64);

impl Instant {
    pub fn now() -> Instant {
        Instant(now_ms())
    }

    pub fn elapsed(&self) -> Duration {
        Duration::try_from_secs_f64((now_ms() - self.0) / 1e3).unwrap_or_default()
    }
}

/// Seconds since 1970-01-01 (UTC).
pub fn epoch_secs() -> u64 {
    (epoch_ms() / 1e3) as u64
}
