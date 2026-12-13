//! #446/AK2: Emergency sales and forced mortgage repayments of a single run for the digest.

use serde::{Deserialize, Serialize};

use crate::time::YearMonth;

/// A property event of a stored run as far as the digest reads it (month, kind, lump sum of a renewal).
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct StoredPropertyEvent {
    pub month: Option<YearMonth>,
    pub kind: String,
    pub lump_sum: Option<f64>,
}

/// Kind of an event the plan did not provide for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum EmergencyKind {
    /// Sale of a property other than the planned one (emergency sale threshold, affordability, buckets, care home).
    EmergencySale,
    /// One-off repayment of a mortgage at a renewal because the mortgage is no longer affordable.
    ForcedRepayment,
}

/// Month and kind of an emergency sale or a forced repayment.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Emergency {
    pub month: YearMonth,
    pub kind: EmergencyKind,
}

/// Emergency sales and forced repayments of a run in the order of the months.
pub fn emergencies(events: &[StoredPropertyEvent]) -> Vec<Emergency> {
    let mut out: Vec<Emergency> = events
        .iter()
        .filter_map(|e| {
            let kind = match e.kind.as_str() {
                "emergencySale" => EmergencyKind::EmergencySale,
                "renewal" if e.lump_sum.is_some_and(|l| l > 0.0) => EmergencyKind::ForcedRepayment,
                _ => return None,
            };
            Some(Emergency { month: e.month?, kind })
        })
        .collect();
    out.sort_by_key(|e| e.month);
    out
}
