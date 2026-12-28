//! Data library: a folder with series (CSV). Plans refer to it with `library:<file>`,
//! independent of where the project file is.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::import::{self, SnbCube, SnbData};
use crate::market::{DataSet, Freq};
use crate::message::Message;
use crate::time::YearMonth;
use crate::{Error, Result};

pub const PREFIX: &str = "library:";

/// US stocks in CHF combined with Swiss federal bonds.
pub const CH_BONDS_FILE: &str = "Shiller CHF + CH-Obligationen.csv";

/// #68: World stock index (JST, GDP-weighted) with Swiss Confederation bonds, annual from 1900.
pub const WORLD_FILE: &str = "Welt (JST).csv";

/// #496: In place of the library folder where there are no files (browser): only the bundled series, read from the program.
/// The NUL character makes sure that no folder has this name.
pub const NO_FOLDER: &str = "\0builtin";

pub(crate) fn no_folder(library: &Path) -> bool {
    library == Path::new(NO_FOLDER)
}

/// #503: The user's own series that come with a request where there are no files (browser): reference in the plan
/// (`library:<file>` or a path of the desktop app) → text of the file, `None` if the browser does not have it.
pub type OwnSeries = BTreeMap<String, Option<String>>;

thread_local! {
    static OWN: RefCell<OwnSeries> = const { RefCell::new(BTreeMap::new()) };
}

/// #503: Runs `f` with these own series for [`load`] with [`NO_FOLDER`]. They hold for this thread (series are loaded
/// before the computation spreads over the cores) and only during the call.
pub fn with_own<T>(series: OwnSeries, f: impl FnOnce() -> T) -> T {
    let before = OWN.replace(series);
    let out = f();
    OWN.replace(before);
    out
}

/// #503: File name of a reference, also of a path from another operating system.
fn file_of(series: &str) -> &str {
    let file = series.strip_prefix(PREFIX).unwrap_or(series);
    file.rsplit(['/', '\\']).next().unwrap_or(file)
}

/// #503: The own series of the request with this reference, read like [`DataSet::load_csv`]; `None` without one.
fn load_own(series: &str) -> Option<Result<DataSet>> {
    let file = file_of(series);
    OWN.with_borrow(|own| {
        own.get(series).map(|text| match text {
            Some(text) => {
                let name = Path::new(file).file_stem().unwrap_or_default();
                DataSet::parse_csv(&name.to_string_lossy(), text)
            }
            None => Err(Error::Invalid(msg!(library_unknown, file = file))),
        })
    })
}

/// Subfolder of the library with the SNB source data.
pub const SOURCES_DIR: &str = "quellen";

/// #424: Swiss stocks and bonds of Pictet Wealth Management (table 3 of the study, with permission), annual 1926–2024.
pub const PICTET_FILE: &str = "Pictet CH.csv";

/// Series bundled with the program. #424: «Pictet CH» is part of it again; a copy created earlier in the library
/// folder stays untouched.
pub const BUILTIN: [(&str, &str); 5] = [
    ("Shiller CHF.csv", include_str!("../data/Shiller CHF.csv")),
    (CH_BONDS_FILE, include_str!("../data/Shiller CHF + CH-Obligationen.csv")),
    ("Shiller USD.csv", include_str!("../data/Shiller USD.csv")),
    (WORLD_FILE, include_str!("../data/Welt (JST).csv")),
    (PICTET_FILE, include_str!("../data/Pictet CH.csv")),
];

/// `# Info:` of the bundled series with this name (file name without extension); for files created before the field existed.
fn builtin_info(name: &str) -> Option<Message> {
    let (_, text) = BUILTIN
        .iter()
        .find(|(file, _)| file.strip_suffix(".csv") == Some(name))?;
    crate::market::DataSet::parse_csv(name, text).ok()?.meta.info
}

/// Path to a series: `library:<file>` in the library folder, otherwise absolute or relative
/// to the directory of the project file.
pub fn resolve(series: &str, base_dir: &Path, library: Option<&Path>) -> Result<PathBuf> {
    if let Some(file) = series.strip_prefix(PREFIX) {
        let lib = library.ok_or_else(|| Error::Invalid(msg!(library_unknown, file = file)))?;
        if file.contains(['/', '\\']) || file.starts_with('.') {
            return Err(Error::Invalid(msg!(library_name_invalid, file = file)));
        }
        return Ok(lib.join(file));
    }
    let p = Path::new(series);
    Ok(if p.is_absolute() {
        p.to_path_buf()
    } else {
        base_dir.join(p)
    })
}

/// Text of the bundled series with this file name.
pub(crate) fn builtin_text(file: &str) -> Option<&'static str> {
    BUILTIN.iter().find(|(name, _)| *name == file).map(|(_, text)| *text)
}

/// Reads a series of the plan (reference as in [`resolve`]). #496: with [`NO_FOLDER`] the bundled series come from the
/// program, the user's own ones from the request ([`with_own`], #503); every other series of the library is unknown.
pub fn load(series: &str, base_dir: &Path, library: Option<&Path>) -> Result<DataSet> {
    let without_folder = library.is_some_and(no_folder);
    if without_folder {
        if let Some((file, text)) = series.strip_prefix(PREFIX).and_then(|f| Some((f, builtin_text(f)?))) {
            return DataSet::parse_csv(file.trim_end_matches(".csv"), text);
        }
        if let Some(own) = load_own(series) {
            return own;
        }
    }
    DataSet::load_csv(&resolve(series, base_dir, library.filter(|_| !without_folder))?)
}

/// Creates missing bundled series and SNB source data; existing files stay unchanged.
pub fn seed(dir: &Path) -> Result<()> {
    if no_folder(dir) {
        return Ok(());
    }
    let io = |e: std::io::Error| crate::io_error(dir, e);
    let src = dir.join(SOURCES_DIR);
    std::fs::create_dir_all(&src).map_err(io)?;
    for (name, text) in BUILTIN {
        write_new(&dir.join(name), text)?;
    }
    for (name, text) in import::BUILTIN_SNB {
        write_new(&src.join(name), text)?;
    }
    Ok(())
}

fn write_new(path: &Path, text: &str) -> Result<()> {
    if path.exists() {
        return Ok(());
    }
    std::fs::write(path, text).map_err(|e| crate::io_error(path, e))
}

/// #69/AK8: A part of an investment strategy with its own years. If the range is larger than the common
/// period of the series, the part is cut for the simulation.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeriesPart {
    /// For example «Bonds Swiss Confederation 10 years» (#177: message with code).
    pub label: Message,
    pub first: i32,
    pub last: i32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SeriesInfo {
    pub name: String,
    /// #177: Title, source, info and notes as messages (texts of the bundled series with their code).
    pub title: Option<Message>,
    pub currency: Option<String>,
    pub source: Option<Message>,
    /// Short explanation (at most 2 lines): `# Info:` of the file; for bundled series without their own, the bundled one.
    pub info: Option<Message>,
    pub notes: Vec<Message>,
    pub monthly: bool,
    pub first: YearMonth,
    pub last: YearMonth,
    pub entries: usize,
    pub has_saron: bool,
    /// First and last month with a SARON value.
    pub saron_range: Option<(YearMonth, YearMonth)>,
    /// Mean annual return (geometric) of stocks, bonds; mean inflation.
    pub avg_stocks: f64,
    pub avg_bonds: f64,
    pub avg_inflation: f64,
    /// Parts of the investment strategy with their own years (empty for a single series).
    pub parts: Vec<SeriesPart>,
    /// #100/#101: Suggested values of the parametric model (only in the short info about the plan).
    pub parametric: Option<crate::calibrate::Suggestion>,
}

impl SeriesInfo {
    pub fn of(ds: &DataSet) -> SeriesInfo {
        let (avg_stocks, avg_bonds, avg_inflation) = ds.averages();
        let saron_range = ds.saron.as_ref().and_then(|s| {
            let at = |i: usize| match ds.freq {
                Freq::Monthly => ds.first.plus(i as i32),
                Freq::Yearly => YearMonth::new(ds.first.year() + i as i32, 1),
            };
            let a = s.iter().position(|v| !v.is_nan())?;
            let b = s.iter().rposition(|v| !v.is_nan())?;
            Some((at(a), at(b)))
        });
        SeriesInfo {
            name: ds.name.clone(),
            title: ds.meta.title.clone(),
            currency: ds.meta.currency.clone(),
            source: ds.meta.source.clone(),
            info: ds.meta.info.clone().or_else(|| builtin_info(&ds.name)),
            notes: ds.meta.notes.clone(),
            monthly: ds.freq == Freq::Monthly,
            first: ds.first,
            last: ds.last(),
            entries: ds.len(),
            has_saron: saron_range.is_some(),
            saron_range,
            avg_stocks,
            avg_bonds,
            avg_inflation,
            parts: vec![],
            parametric: None,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    /// Reference for the plan (`library:<file>`).
    pub reference: String,
    pub file: String,
    pub info: Option<SeriesInfo>,
    pub error: Option<Message>,
}

impl Entry {
    fn of(file: String, series: Result<DataSet>) -> Entry {
        let (info, error) = match series {
            Ok(ds) => (Some(SeriesInfo::of(&ds)), None),
            Err(e) => (None, Some(e.message())),
        };
        Entry {
            reference: format!("{PREFIX}{file}"),
            file,
            info,
            error,
        }
    }
}

/// #496: The bundled series, sorted by file name like the files of a folder in [`list`].
fn builtin_list() -> Vec<Entry> {
    let mut files: Vec<&str> = BUILTIN.iter().map(|(file, _)| *file).collect();
    files.sort_unstable();
    files
        .into_iter()
        .map(|file| {
            Entry::of(
                file.to_string(),
                load(&format!("{PREFIX}{file}"), Path::new(""), Some(Path::new(NO_FOLDER))),
            )
        })
        .collect()
}

/// All series in the library folder, sorted by file name.
pub fn list(dir: &Path) -> Result<Vec<Entry>> {
    if no_folder(dir) {
        return Ok(builtin_list());
    }
    let rd = std::fs::read_dir(dir).map_err(|e| crate::io_error(dir, e))?;
    let mut files: Vec<PathBuf> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("csv")))
        .collect();
    files.sort();
    Ok(files
        .into_iter()
        .map(|p| {
            let file = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
            Entry::of(file, DataSet::load_csv(&p))
        })
        .collect())
}

/// SNB source data of the library (`quellen/snb-*.csv`), otherwise the built-in data.
pub fn snb_data(dir: &Path) -> Result<SnbData> {
    let src = dir.join(SOURCES_DIR);
    let mut cubes: Vec<SnbCube> = import::BUILTIN_SNB
        .iter()
        .map(|(_, t)| import::parse_snb(t))
        .collect::<Result<_>>()?;
    if let Ok(rd) = std::fs::read_dir(&src) {
        let mut files: Vec<PathBuf> = rd.filter_map(|e| e.ok().map(|e| e.path())).collect();
        files.sort();
        // Only the files of the SNB import (`snb-<cube>.csv`); other sources lie next to them (JST extract).
        let snb_file = |p: &&PathBuf| {
            p.extension().is_some_and(|x| x == "csv")
                && p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("snb-"))
        };
        for p in files.iter().filter(snb_file) {
            cubes.push(import::read_snb(p)?);
        }
    }
    SnbData::from_cubes(&cubes)
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    /// Written files (name in the library) with short info.
    pub written: Vec<(String, SeriesInfo)>,
    pub notes: Vec<Message>,
}

fn write_series(dir: &Path, file: &str, ds: &DataSet) -> Result<(String, SeriesInfo)> {
    let path = dir.join(file);
    std::fs::write(&path, ds.to_csv()).map_err(|e| crate::io_error(&path, e))?;
    Ok((file.to_string(), SeriesInfo::of(ds)))
}

/// Import a Shiller file: writes «Shiller USD.csv» and «Shiller CHF.csv» into the library.
#[cfg(feature = "spreadsheet")]
pub fn import_shiller(dir: &Path, shiller: &Path) -> Result<ImportReport> {
    import_shiller_raw(dir, &import::read_shiller(shiller)?)
}

/// Like [`import_shiller`], with the columns already read (testable without a spreadsheet file).
#[cfg(feature = "spreadsheet")]
fn import_shiller_raw(dir: &Path, raw: &import::ShillerRaw) -> Result<ImportReport> {
    let usd = import::shiller_dataset(raw)?;
    let snb = snb_data(dir)?;
    let chf = import::to_chf(&usd, &snb)?;
    let ch = import::with_ch_bonds(&chf, &snb)?;
    let mut notes = vec![];
    if chf.last() < usd.last() {
        notes.push(msg!(import_chf_ends, month = chf.last()));
    }
    Ok(ImportReport {
        written: vec![
            write_series(dir, "Shiller USD.csv", &usd)?,
            write_series(dir, "Shiller CHF.csv", &chf)?,
            write_series(dir, CH_BONDS_FILE, &ch)?,
        ],
        notes,
    })
}

/// Take over SNB cubes (CSV from data.snb.ch) and recompute the CHF series.
pub fn import_snb(dir: &Path, files: &[PathBuf]) -> Result<ImportReport> {
    let src = dir.join(SOURCES_DIR);
    std::fs::create_dir_all(&src).map_err(|e| crate::io_error(&src, e))?;
    let mut notes = vec![];
    for f in files {
        let cube = import::read_snb(f)?;
        let text = SnbData::extract_csv(&cube)?;
        let target = src.join(format!("snb-{}.csv", cube.id));
        std::fs::write(&target, text).map_err(|e| crate::io_error(&target, e))?;
        notes.push(match &cube.published {
            Some(p) => msg!(import_snb_cube_dated, id = cube.id, published = p),
            None => msg!(import_snb_cube, id = cube.id),
        });
    }
    let mut written = vec![];
    let usd_path = dir.join("Shiller USD.csv");
    if usd_path.exists() {
        let usd = DataSet::load_csv(&usd_path)?;
        let snb = snb_data(dir)?;
        let chf = import::to_chf(&usd, &snb)?;
        written.push(write_series(dir, "Shiller CHF.csv", &chf)?);
        written.push(write_series(dir, CH_BONDS_FILE, &import::with_ch_bonds(&chf, &snb)?)?);
    } else {
        notes.push(msg!(import_shiller_usd_missing));
    }
    Ok(ImportReport { written, notes })
}

#[cfg(test)]
mod tests;
