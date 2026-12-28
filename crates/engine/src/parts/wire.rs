//! Bytes of the parts (#497): numbers with all their bits (JSON would round the last digit), the monthly wealth of all
//! paths as sorted columns.

use crate::batch::{Bands, Paths};
use crate::optimize::Metrics;
use crate::sim::{SimResult, Simulator, Summary};
use crate::time::YearMonth;

/// Bytes of a part that are not read yet.
pub(crate) struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    pub(super) fn new(bytes: &'a [u8]) -> Self {
        Reader(bytes)
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn bytes(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(head)
    }
}

/// A value in the bytes of a part. `read_from` is `None` if the bytes end too early or do not fit.
pub(crate) trait Wire: Sized {
    fn put(&self, out: &mut Vec<u8>);
    fn read_from(r: &mut Reader) -> Option<Self>;
}

macro_rules! numbers {
    ($($t:ty),*) => {$(
        impl Wire for $t {
            fn put(&self, out: &mut Vec<u8>) {
                out.extend(self.to_le_bytes());
            }
            fn read_from(r: &mut Reader) -> Option<Self> {
                let bytes = r.bytes(std::mem::size_of::<$t>())?;
                Some(<$t>::from_le_bytes(bytes.try_into().ok()?))
            }
        }
    )*};
}
numbers!(u8, i32, u64, f64);

impl Wire for usize {
    fn put(&self, out: &mut Vec<u8>) {
        (*self as u64).put(out);
    }
    fn read_from(r: &mut Reader) -> Option<Self> {
        u64::read_from(r)?.try_into().ok()
    }
}

impl Wire for YearMonth {
    fn put(&self, out: &mut Vec<u8>) {
        self.0.put(out);
    }
    fn read_from(r: &mut Reader) -> Option<Self> {
        i32::read_from(r).map(YearMonth)
    }
}

impl Wire for String {
    fn put(&self, out: &mut Vec<u8>) {
        self.len().put(out);
        out.extend(self.as_bytes());
    }
    fn read_from(r: &mut Reader) -> Option<Self> {
        let n = usize::read_from(r)?;
        String::from_utf8(r.bytes(n)?.to_vec()).ok()
    }
}

impl<T: Wire> Wire for Option<T> {
    fn put(&self, out: &mut Vec<u8>) {
        u8::from(self.is_some()).put(out);
        if let Some(v) = self {
            v.put(out);
        }
    }
    fn read_from(r: &mut Reader) -> Option<Self> {
        match u8::read_from(r)? {
            0 => Some(None),
            1 => T::read_from(r).map(Some),
            _ => None,
        }
    }
}

impl<T: Wire> Wire for Vec<T> {
    fn put(&self, out: &mut Vec<u8>) {
        self.len().put(out);
        self.iter().for_each(|v| v.put(out));
    }
    fn read_from(r: &mut Reader) -> Option<Self> {
        let n = usize::read_from(r)?;
        (0..n).map(|_| T::read_from(r)).collect()
    }
}

impl<A: Wire, B: Wire, C: Wire> Wire for (A, B, C) {
    fn put(&self, out: &mut Vec<u8>) {
        self.0.put(out);
        self.1.put(out);
        self.2.put(out);
    }
    fn read_from(r: &mut Reader) -> Option<Self> {
        Some((A::read_from(r)?, B::read_from(r)?, C::read_from(r)?))
    }
}

/// Every field in the order given; a new field of the struct does not compile until it is added here.
macro_rules! fields {
    ($t:ident { $($f:ident),* $(,)? }) => {
        impl $crate::parts::wire::Wire for $t {
            fn put(&self, out: &mut Vec<u8>) {
                let $t { $($f),* } = self;
                $($f.put(out);)*
            }
            fn read_from(r: &mut $crate::parts::wire::Reader) -> Option<Self> {
                Some($t { $($f: $crate::parts::wire::Wire::read_from(r)?),* })
            }
        }
    };
}
pub(crate) use fields;

fields!(Summary {
    emergency_sales,
    lump_sums,
    affordability_sales,
    unaffordable_renewals,
    end_total,
    end_liquid,
    start_total,
    start_liquid,
    depleted,
    total_at_retirement,
    min_liquid,
    min_liquid_month,
    pension_fund_monthly,
    lumpsum_net,
    lumpsum_tax,
    taxes_total,
    end_total_real,
});

fields!(Metrics {
    runs,
    ruin,
    median,
    p10,
    volatility,
    draw_rate,
    emergency_share,
    planned,
    end_total,
    floor_share,
});

impl<const N: usize> Wire for [f64; N] {
    fn put(&self, out: &mut Vec<u8>) {
        self.iter().for_each(|v| v.put(out));
    }
    fn read_from(r: &mut Reader) -> Option<Self> {
        let mut v = [0.0; N];
        for x in &mut v {
            *x = f64::read_from(r)?;
        }
        Some(v)
    }
}

/// Summaries of the runs of a part.
pub(super) fn put_results(results: &[SimResult], out: &mut Vec<u8>) {
    results.len().put(out);
    results.iter().for_each(|r| r.summary.put(out));
}

/// The results of all `paths` from the parts, in the order of the paths.
pub(super) fn take_results(parts: &mut [Reader], paths: &Paths) -> Option<Vec<SimResult>> {
    let mut all = Vec::with_capacity(paths.len());
    for r in parts {
        for summary in Vec::<Summary>::read_from(r)? {
            if all.len() == paths.len() {
                return None;
            }
            all.push(SimResult {
                label: paths.label(all.len()),
                summary,
                events: vec![],
                renewals: vec![],
                property_events: vec![],
                bucket_refills: vec![],
                records: vec![],
                pillar3a: vec![],
                wealth_tax: vec![],
            });
        }
    }
    (all.len() == paths.len()).then_some(all)
}

/// The values of all runs per month, each month sorted: merging sorted columns is fast.
pub(super) fn put_columns(runs: &[Vec<f32>], months: usize, out: &mut Vec<u8>) {
    runs.len().put(out);
    out.reserve(runs.iter().map(|t| std::mem::size_of_val(t.as_slice())).sum());
    let mut column = Vec::with_capacity(runs.len());
    for k in 0..months {
        column.clear();
        column.extend(runs.iter().map(|t| t[k]));
        column.sort_unstable_by(f32::total_cmp);
        out.extend(column.iter().flat_map(|v| v.to_le_bytes()));
    }
}

/// Bands over the columns of all parts, read in place: a long run fills hundreds of megabytes.
pub(super) fn take_bands(parts: &mut [Reader], sim: &Simulator) -> Option<Bands> {
    let months: Vec<YearMonth> = (0..sim.months()).map(|k| sim.start.plus(k as i32)).collect();
    let columns: Vec<(usize, &[u8])> = parts
        .iter_mut()
        .map(|r| {
            let width = usize::read_from(r)?.checked_mul(std::mem::size_of::<f32>())?;
            Some((width, r.bytes(width.checked_mul(months.len())?)?))
        })
        .collect::<Option<_>>()?;
    Some(Bands::from_months(months, |k, column| {
        for (width, bytes) in &columns {
            let month = &bytes[k * width..(k + 1) * width];
            column.extend(month.as_chunks::<4>().0.iter().map(|b| f32::from_le_bytes(*b)));
        }
    }))
}
