//! #422/AK3: Setting a value from retirement drops the entries from retirement on.

use crate::optimize::adjust::set_from_retirement;
use crate::time::YearMonth;
use serde_json::json;

/// #422/AK3: An entry at a milestone that falls on the retirement month is replaced by the value from retirement;
/// one before it remains.
#[test]
fn issue_422_ak3_entry_at_the_retirement_month_is_replaced() {
    let mut s = json!({ "mode": "timed", "rows": [
        { "from": "start", "value": 0.3 }, { "from": "early", "value": 0.5 }, { "from": "pk", "value": 0.8 } ] });
    let month_of = |f: &str| match f {
        "start" => Some(YearMonth::new(2026, 1)),
        "early" => Some(YearMonth::new(2028, 1)),
        "pk" => Some(YearMonth::new(2028, 2)),
        _ => None,
    };
    set_from_retirement(&mut s, "2028-02", 0.6, &month_of);
    assert_eq!(
        s["rows"],
        json!([ { "from": "start", "value": 0.3 }, { "from": "early", "value": 0.5 }, { "from": "2028-02", "value": 0.6 } ])
    );
}
