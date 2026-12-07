//! #422/AK3: Rounding and measured time of the section `performance`.

use super::*;
use std::path::Path;
use std::time::Instant;

/// #422/AK3: Microseconds are given to one decimal place.
#[test]
fn issue_422_ak3_tenth_rounds_to_one_decimal() {
    assert_eq!(tenth(12.34), 12.3);
    assert_eq!(tenth(12.36), 12.4);
    assert_eq!(tenth(0.04), 0.0);
}

/// #422/AK3: The measured time is given in whole milliseconds: at most the time around the call and at least half of
/// it (the measurement is most of the call).
#[test]
fn issue_422_ak3_measured_time_in_milliseconds() {
    let t = Instant::now();
    let p = performance(None, Path::new("."), None);
    let outside = t.elapsed().as_secs_f64() * 1e3;
    assert!(
        p.measured_ms >= 1.0 && p.measured_ms >= outside / 2.0,
        "{} {outside}",
        p.measured_ms
    );
    assert!(p.measured_ms <= outside.ceil(), "{} {outside}", p.measured_ms);
    assert_eq!(p.measured_ms, p.measured_ms.round());
}
