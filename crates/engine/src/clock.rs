//! #496: The clock of the engine: running time ([`Instant`]) and seconds since 1970 ([`epoch_secs`]).
//!
//! On the desktop both come from the operating system. WebAssembly in the browser (`wasm32-unknown-unknown`) has no
//! clock of its own, `std::time` panics there: the page passes the functions `now_ms` (`performance.now()`) and
//! `epoch_ms` (`Date.now()`) as imports of the module `host`. Code of the engine takes the time only from here.

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
mod source {
    pub use std::time::Instant;

    /// Seconds since 1970-01-01 (UTC); 0 if the clock is set before that.
    pub fn epoch_secs() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs())
    }
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
#[path = "clock/browser.rs"]
mod source;

pub use source::{epoch_secs, Instant};
