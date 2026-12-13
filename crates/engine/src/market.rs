//! Return paths: fixed values, historical series (annual or monthly) and their extrapolation.

use std::collections::VecDeque;
use std::path::Path;

use crate::message::Message;
use crate::model::{Extrapolation, ExtrapolationMethod};
use crate::resolve::Curve;
use crate::series_text::recognize;
use crate::time::YearMonth;
use crate::{Error, Result};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Freq {
    #[default]
    Yearly,
    Monthly,
}

/// A historical series. Annual values are annual returns; monthly values are monthly returns,
/// except inflation and SARON: these are always annual rates. Missing SARON values are `NaN`
/// (the fixed value applies there).
#[derive(Clone, Debug, Default)]
pub struct DataSet {
    pub name: String,
    pub meta: Meta,
    pub freq: Freq,
    /// First month (for annual data: January of the first year).
    pub first: YearMonth,
    pub stocks: Vec<f64>,
    pub bonds: Vec<f64>,
    pub inflation: Vec<f64>,
    pub saron: Option<Vec<f64>>,
    /// #307: yield of 10-year Swiss Confederation bonds (annual rate, `NaN` = unknown). Not part of the CSV file; added
    /// from the interest environment ([`crate::rates::RateHistory::complete`]).
    pub yield10: Option<Vec<f64>>,
    /// #100: whole stock series of the index (also beyond the years in common with the bonds), in the
    /// frequency the bootstrap uses; for the suggested values of the parametric model.
    pub stock_series: Option<StockSeries>,
}

/// #100: Stock returns of an index (monthly or annual returns from `first`).
#[derive(Clone, Debug, PartialEq)]
pub struct StockSeries {
    pub freq: Freq,
    pub first: YearMonth,
    pub values: Vec<f64>,
}

/// Data from the comment lines at the start of the CSV file (`# Titel: …`, `# Währung: CHF`, …).
#[derive(Clone, Debug, Default, PartialEq)]
///
/// #177: Title, source, info and notes are messages: texts of the bundled series get their code (also the German texts of
/// older files, see [`crate::series_text`]), other texts the code `plain_text`.
pub struct Meta {
    pub title: Option<Message>,
    pub currency: Option<String>,
    pub source: Option<Message>,
    /// Short explanation of the series (at most 2 lines) for the info popup (`# Info: …`).
    pub info: Option<Message>,
    /// Other comment lines (`# Hinweis: …` or without a key).
    pub notes: Vec<Message>,
}

impl Meta {
    fn add_line(&mut self, line: &str) {
        let line = line.trim();
        if line.is_empty() {
            return;
        }
        if let Some((k, v)) = line.split_once(':') {
            let v = v.trim();
            match k.trim().to_lowercase().as_str() {
                "titel" | "title" => return self.title = Some(recognize(v)),
                "währung" | "waehrung" | "currency" => return self.currency = Some(v.to_uppercase()),
                "quelle" | "source" => return self.source = Some(recognize(v)),
                "info" | "erklärung" | "erklaerung" => return self.info = Some(recognize(v)),
                "hinweis" | "note" => return self.notes.push(recognize(v)),
                _ => {}
            }
        }
        self.notes.push(recognize(line));
    }

    fn write(&self, out: &mut String) {
        let mut line = |k: &str, v: &Message| out.push_str(&format!("# {k}: {v}\n"));
        if let Some(v) = &self.title {
            line("Titel", v);
        }
        if let Some(v) = &self.currency {
            line("Währung", &msg!(plain_text, text = v));
        }
        if let Some(v) = &self.info {
            line("Info", v);
        }
        if let Some(v) = &self.source {
            line("Quelle", v);
        }
        for v in &self.notes {
            line("Hinweis", v);
        }
    }
}

impl DataSet {
    pub fn load_csv(path: &Path) -> Result<DataSet> {
        let text = std::fs::read_to_string(path).map_err(|e| {
            Error::Io(msg!(
                series_unreadable,
                path = path.display().to_string(),
                detail = e.to_string()
            ))
        })?;
        let name = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        DataSet::parse_csv(&name, &text)
    }

    /// CSV with a header row. First column: year (`1990`) or month (`1990-01`).
    /// Further columns by name: `Stocks`/`Aktien`, `Bonds`/`Obligationen`, `Inflation`, `Saron` (may be empty).
    /// Lines starting with `#` are comments; before the header row they contain the [`Meta`] data.
    #[allow(
        clippy::too_many_lines,
        reason = "parser: header row, comment lines with metadata and the value columns in one pass over the file"
    )]
    pub fn parse_csv(name: &str, text: &str) -> Result<DataSet> {
        let mut meta = Meta::default();
        let mut lines = text
            .lines()
            .enumerate()
            .filter(|(_, l)| !l.trim().is_empty())
            .filter(
                |(_, l)| match l.trim_start().trim_start_matches('\u{feff}').strip_prefix('#') {
                    Some(c) => {
                        meta.add_line(c);
                        false
                    }
                    None => true,
                },
            );
        let (_, header) = lines
            .next()
            .ok_or_else(|| Error::Invalid(msg!(series_file_empty, name = name)))?;
        let cols: Vec<String> = header
            .split(',')
            .map(|c| c.trim().trim_start_matches('\u{feff}').to_lowercase())
            .collect();
        let find = |names: &[&str]| cols.iter().position(|c| names.contains(&c.as_str()));
        let ci = |names: &[&str], label: &str| {
            find(names).ok_or_else(|| Error::Invalid(msg!(series_column_missing, name = name, column = label)))
        };
        let c_stocks = ci(&["stocks", "aktien"], "Stocks")?;
        let c_bonds = ci(&["bonds", "obligationen"], "Bonds")?;
        let c_infl = ci(&["inflation"], "Inflation")?;
        let c_saron = find(&["saron"]);

        let mut ds = DataSet {
            name: name.to_string(),
            saron: c_saron.map(|_| vec![]),
            yield10: None,
            ..Default::default()
        };
        let mut prev: Option<YearMonth> = None;
        for (lineno, line) in lines {
            let cells: Vec<&str> = line.split(',').map(str::trim).collect();
            let bad = |what: crate::message::Message| {
                Error::Invalid(msg!(series_line_problem, name = name, row = lineno + 1, problem = what))
            };
            let date = cells.first().copied().unwrap_or("");
            let (m, freq) = if date.contains('-') {
                (
                    date.parse::<YearMonth>()
                        .map_err(|_| bad(msg!(month_invalid, value = date)))?,
                    Freq::Monthly,
                )
            } else {
                // #60: Years four digits as with monthly data; otherwise the month index overflows.
                let y: i32 = date
                    .parse()
                    .ok()
                    .filter(|y| (1000..=9999).contains(y))
                    .ok_or_else(|| bad(msg!(year_invalid, value = date)))?;
                (YearMonth::new(y, 1), Freq::Yearly)
            };
            match prev {
                None => {
                    ds.first = m;
                    ds.freq = freq;
                }
                Some(p) => {
                    let step = if ds.freq == Freq::Yearly { 12 } else { 1 };
                    if freq != ds.freq || p.0.checked_add(step) != Some(m.0) {
                        return Err(bad(msg!(series_dates_not_continuous)));
                    }
                }
            }
            prev = Some(m);
            let num = |c: usize| -> Result<f64> {
                let s = cells.get(c).copied().unwrap_or("");
                s.parse::<f64>().map_err(|_| bad(msg!(not_a_number, value = s)))
            };
            ds.stocks.push(num(c_stocks)?);
            ds.bonds.push(num(c_bonds)?);
            ds.inflation.push(num(c_infl)?);
            if let (Some(c), Some(v)) = (c_saron, ds.saron.as_mut()) {
                let empty = cells.get(c).is_none_or(|s| s.is_empty());
                v.push(if empty { f64::NAN } else { num(c)? });
            }
        }
        if ds.stocks.is_empty() {
            return Err(Error::Invalid(msg!(series_no_data, name = name)));
        }
        ds.meta = meta;
        Ok(ds)
    }

    /// CSV in the format of [`DataSet::parse_csv`], with the meta data as comment lines.
    pub fn to_csv(&self) -> String {
        let mut out = String::new();
        self.meta.write(&mut out);
        let date_col = if self.freq == Freq::Monthly { "Date" } else { "Years" };
        out.push_str(&format!("{date_col},Stocks,Bonds,Inflation"));
        out.push_str(if self.saron.is_some() { ",Saron\n" } else { "\n" });
        let num = |v: f64| {
            if v.is_nan() {
                return String::new();
            }
            let s = format!("{v:.10}");
            let s = s.trim_end_matches('0').trim_end_matches('.');
            if s == "-0" {
                "0".into()
            } else {
                s.to_string()
            }
        };
        for i in 0..self.len() {
            let date = match self.freq {
                Freq::Monthly => self.first.plus(i as i32).iso(),
                Freq::Yearly => (self.first.year() + i as i32).to_string(),
            };
            out.push_str(&format!(
                "{date},{},{},{}",
                num(self.stocks[i]),
                num(self.bonds[i]),
                num(self.inflation[i])
            ));
            if let Some(s) = &self.saron {
                out.push_str(&format!(",{}", num(s[i])));
            }
            out.push('\n');
        }
        out
    }

    /// Currency according to the meta data.
    pub fn currency(&self) -> Option<&str> {
        self.meta.currency.as_deref()
    }

    /// Mean annual values over the whole series: geometric return of stocks and bonds,
    /// geometric inflation (from the annual rates, or for monthly data from the December values).
    pub fn averages(&self) -> (f64, f64, f64) {
        let per_year = if self.freq == Freq::Monthly { 12.0 } else { 1.0 };
        let years = self.len() as f64 / per_year;
        let cagr = |v: &[f64]| (v.iter().map(|r| (1.0 + r).ln()).sum::<f64>() / years).exp() - 1.0;
        let infl: Vec<f64> = match self.freq {
            Freq::Yearly => self.inflation.clone(),
            Freq::Monthly => (0..self.len())
                .filter(|&i| self.first.plus(i as i32).month() == 12)
                .map(|i| self.inflation[i])
                .collect(),
        };
        let infl_avg = if infl.is_empty() {
            f64::NAN
        } else {
            (infl.iter().map(|r| (1.0 + r).ln()).sum::<f64>() / infl.len() as f64).exp() - 1.0
        };
        (cagr(&self.stocks), cagr(&self.bonds), infl_avg)
    }

    pub fn len(&self) -> usize {
        self.stocks.len()
    }
    pub fn is_empty(&self) -> bool {
        self.stocks.is_empty()
    }

    /// Last month with data (for annual data: December of the last year).
    pub fn last(&self) -> YearMonth {
        match self.freq {
            Freq::Yearly => YearMonth::new(self.first.year() + self.len() as i32 - 1, 12),
            Freq::Monthly => self.first.plus(self.len() as i32 - 1),
        }
    }
}

/// Values per simulation month `k` (0 = start).
#[derive(Clone, Debug)]
pub struct MarketPath {
    pub label: crate::message::Message,
    /// Monthly returns.
    pub stocks: Vec<f64>,
    pub bonds: Vec<f64>,
    /// Annual rates.
    pub inflation: Vec<f64>,
    pub saron: Vec<f64>,
    /// #307: yield of 10-year Swiss Confederation bonds (annual rate) for fixed-rate mortgages from the interest
    /// environment.
    pub yield10: Vec<f64>,
    /// Lead-in (#103): monthly stock returns of up to 12 months before the start, the oldest first. It only serves the
    /// return criterion of the 3-bucket strategy (last 12 months) and changes no wealth.
    pub pre_stocks: Vec<f64>,
}

/// Number of lead-in months before the simulation start (#103).
pub const PRE_MONTHS: usize = 12;

/// Annual rate → monthly rate; rates below −100 % count as −100 % (instead of an invalid number).
pub fn monthly(yearly: f64) -> f64 {
    (1.0 + yearly).max(0.0).powf(1.0 / 12.0) - 1.0
}

/// Curves for fixed values (annual rates).
#[derive(Clone, PartialEq)]
pub struct FixedCurves {
    pub stocks: Curve,
    pub bonds: Curve,
    pub inflation: Curve,
    pub saron: Curve,
}

pub fn fixed_path(c: &FixedCurves, start: YearMonth, months: usize) -> MarketPath {
    let mut p = MarketPath::with_capacity(msg!(path_fixed), months);
    for k in 0..months {
        let m = start.plus(k as i32);
        p.stocks.push(monthly(c.stocks.at(m)));
        p.bonds.push(monthly(c.bonds.at(m)));
        p.inflation.push(c.inflation.at(m));
        p.saron.push(c.saron.at(m));
        p.yield10.push(c.bonds.at(m));
    }
    // Lead-in with the rate of the start month (no curve is defined before the start)
    p.pre_stocks = vec![monthly(c.stocks.at(start)); PRE_MONTHS];
    p
}

impl MarketPath {
    fn push_fixed(&mut self, c: &FixedCurves, m: YearMonth) {
        self.stocks.push(monthly(c.stocks.at(m)));
        self.bonds.push(monthly(c.bonds.at(m)));
        self.inflation.push(c.inflation.at(m));
        self.saron.push(c.saron.at(m));
        self.yield10.push(c.bonds.at(m));
    }

    pub(crate) fn with_capacity(label: crate::message::Message, n: usize) -> Self {
        MarketPath {
            label,
            stocks: Vec::with_capacity(n),
            bonds: Vec::with_capacity(n),
            inflation: Vec::with_capacity(n),
            saron: Vec::with_capacity(n),
            yield10: Vec::with_capacity(n),
            pre_stocks: Vec::new(),
        }
    }
}

/// #435: A historical start must lie within the series (its first and last month included). The computation
/// ([`historical_path`]) and the validation (`validate::series_issues`) both decide with this function.
pub fn check_historical_start(ds: &DataSet, start: YearMonth) -> Result<()> {
    if start < ds.first || start > ds.last() {
        return Err(Error::Invalid(msg!(
            historical_start_outside,
            start = start,
            name = ds.name,
            first = ds.first,
            last = ds.last()
        )));
    }
    Ok(())
}

/// Historical path. With annual data one annual value applies per calendar year of the simulation, starting
/// with the year of `hist_start`; with monthly data the series runs month by month from `hist_start`.
/// If the series does not reach the end of the simulation, it is extrapolated according to `ex`.
#[allow(
    clippy::too_many_lines,
    reason = "one pass over the months: annual or monthly series and the extrapolation after its end"
)]
pub fn historical_path(
    ds: &DataSet,
    hist_start: YearMonth,
    sim_start: YearMonth,
    months: usize,
    ex: &Extrapolation,
    fixed: &FixedCurves,
) -> Result<MarketPath> {
    check_historical_start(ds, hist_start)?;
    let sim_end = sim_start.plus(months as i32 - 1);
    let label = match ds.freq {
        Freq::Yearly => msg!(path_historical_year, year = hist_start.year()),
        Freq::Monthly => msg!(path_historical, start = hist_start),
    };
    let mut p = MarketPath::with_capacity(label, months);
    // Extrapolation with fixed values: the values of the respective month (may depend on time).
    let fixed_ex = ex.method == ExtrapolationMethod::Fixed;
    match ds.freq {
        Freq::Yearly => {
            let offset = (hist_start.year() - ds.first.year()) as usize;
            let needed = offset + (sim_end.year() - sim_start.year()) as usize + 1;
            let fy = |c: &Curve| c.at(sim_start);
            let stocks = extend(&ds.stocks, needed, ex, fy(&fixed.stocks), 1);
            let bonds = extend(&ds.bonds, needed, ex, fy(&fixed.bonds), 1);
            let infl = extend(&ds.inflation, needed, ex, fy(&fixed.inflation), 1);
            let saron = ds.saron.as_ref().map(|s| extend(s, needed, ex, fy(&fixed.saron), 1));
            let yield10 = ds.yield10.as_ref().map(|s| extend(s, needed, ex, fy(&fixed.bonds), 1));
            for k in 0..months {
                let m = sim_start.plus(k as i32);
                let i = offset + (m.year() - sim_start.year()) as usize;
                if i >= ds.len() && fixed_ex {
                    p.push_fixed(fixed, m);
                    continue;
                }
                p.stocks.push(monthly(stocks[i]));
                p.bonds.push(monthly(bonds[i]));
                p.inflation.push(infl[i]);
                p.saron.push(or_fixed(saron.as_deref(), i, || fixed.saron.at(m)));
                p.yield10.push(or_fixed(yield10.as_deref(), i, || fixed.bonds.at(m)));
            }
            // Lead-in: the months before the start belong, as in the path, to the annual value of their calendar year
            for j in (1..=PRE_MONTHS as i32).rev() {
                let m = sim_start.plus(-j);
                let i = offset as i64 + (m.year() - sim_start.year()) as i64;
                if i < 0 {
                    continue;
                }
                p.pre_stocks.push(monthly(ds.stocks[i as usize]));
            }
        }
        Freq::Monthly => {
            let offset = hist_start.0 - ds.first.0;
            let needed = offset as usize + months;
            let fm = |c: &Curve| monthly(c.at(sim_start));
            let stocks = extend(&ds.stocks, needed, ex, fm(&fixed.stocks), 12);
            let bonds = extend(&ds.bonds, needed, ex, fm(&fixed.bonds), 12);
            // Inflation delivered monthly as an annual rate; for the extrapolation the annual rate suffices.
            let infl = extend(&ds.inflation, needed, ex, fixed.inflation.at(sim_start), 12);
            let saron = ds
                .saron
                .as_ref()
                .map(|s| extend(s, needed, ex, fixed.saron.at(sim_start), 12));
            let yield10 = ds
                .yield10
                .as_ref()
                .map(|s| extend(s, needed, ex, fixed.bonds.at(sim_start), 12));
            for k in 0..months {
                let i = offset as usize + k;
                if i >= ds.len() && fixed_ex {
                    p.push_fixed(fixed, sim_start.plus(k as i32));
                    continue;
                }
                p.stocks.push(stocks[i]);
                p.bonds.push(bonds[i]);
                p.inflation.push(infl[i]);
                p.saron.push(or_fixed(saron.as_deref(), i, || {
                    fixed.saron.at(sim_start.plus(k as i32))
                }));
                p.yield10.push(or_fixed(yield10.as_deref(), i, || {
                    fixed.bonds.at(sim_start.plus(k as i32))
                }));
            }
            // Lead-in: the real months before the historical start, as far as the series contains them
            let from = (offset - PRE_MONTHS as i32).max(0) as usize;
            p.pre_stocks.extend_from_slice(&ds.stocks[from..offset as usize]);
        }
    }
    Ok(p)
}

/// All historical start dates for which the series covers the whole simulation period.
pub fn rolling_starts(ds: &DataSet, sim_start: YearMonth, months: usize) -> Vec<YearMonth> {
    let sim_end = sim_start.plus(months as i32 - 1);
    match ds.freq {
        Freq::Yearly => {
            let years = (sim_end.year() - sim_start.year() + 1) as usize;
            if ds.len() < years {
                return vec![];
            }
            (0..=ds.len() - years)
                .map(|i| YearMonth::new(ds.first.year() + i as i32, sim_start.month()))
                .collect()
        }
        Freq::Monthly => {
            if ds.len() < months {
                return vec![];
            }
            (0..=ds.len() - months).map(|i| ds.first.plus(i as i32)).collect()
        }
    }
}

/// Value `i` of the series; if the series or the value (`NaN`) is missing, the fixed value applies.
fn or_fixed(values: Option<&[f64]>, i: usize, fixed: impl FnOnce() -> f64) -> f64 {
    match values.map(|v| v[i]) {
        Some(v) if !v.is_nan() => v,
        _ => fixed(),
    }
}

/// Extends `values` to `needed` entries (longer series stay unchanged). `per_year` = values per year (for the
/// averaging window of `ex.range` years).
fn extend(values: &[f64], needed: usize, ex: &Extrapolation, fixed: f64, per_year: usize) -> Vec<f64> {
    let mut out = values.to_vec();
    if out.len() >= needed {
        return out;
    }
    let range = (ex.range.max(1) * per_year).min(values.len().max(1));
    // Window of the last `range` values (unused with `Fixed`).
    let mut window: VecDeque<f64> = values[values.len().saturating_sub(range)..].iter().copied().collect();
    while out.len() < needed {
        let v = match ex.method {
            ExtrapolationMethod::Fixed => fixed,
            ExtrapolationMethod::Average => window.iter().sum::<f64>() / window.len() as f64,
            ExtrapolationMethod::Geometric => {
                window
                    .iter()
                    .map(|v| 1.0 + v)
                    .product::<f64>()
                    .powf(1.0 / window.len() as f64)
                    - 1.0
            }
        };
        window.pop_front();
        window.push_back(v);
        out.push(v);
    }
    out
}

#[cfg(test)]
mod tests;
