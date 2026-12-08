#[test]
fn shipped_series_have_a_short_info_of_at_most_two_lines() {
    for (file, text) in BUILTIN {
        let ds = crate::market::DataSet::parse_csv(file, text).unwrap();
        let info = ds.meta.info.unwrap_or_else(|| panic!("{file}: «# Info:» fehlt"));
        assert!(
            info.chars().count() <= 190,
            "{file}: Info zu lang für 2 Zeilen ({})",
            info.chars().count()
        );
        // Files without info (older than the field) get the bundled one
        let name = file.strip_suffix(".csv").unwrap();
        assert_eq!(builtin_info(name).as_deref(), Some(info.as_str()));
    }
    assert_eq!(builtin_info("Eigene"), None);
}

use super::*;

#[test]
fn resolve_references() {
    let base = Path::new("/plaene");
    let lib = Path::new("/bib");
    assert_eq!(
        resolve("library:Shiller CHF.csv", base, Some(lib)).unwrap(),
        Path::new("/bib/Shiller CHF.csv")
    );
    assert_eq!(resolve("x.csv", base, None).unwrap(), Path::new("/plaene/x.csv"));
    assert!(resolve("library:../x.csv", base, Some(lib)).is_err());
    // #40: each of the two conditions alone suffices
    assert!(resolve("library:.x.csv", base, Some(lib)).is_err());
    assert!(resolve("library:a/x.csv", base, Some(lib)).is_err());
    assert!(resolve("library:a\\x.csv", base, Some(lib)).is_err());
    assert!(resolve("library:x.csv", base, None).is_err());
}

#[test]
fn builtin_series_are_valid() {
    for (name, text) in BUILTIN {
        let ds = DataSet::parse_csv(name, text).unwrap();
        assert_eq!(
            ds.freq,
            // #424: the Pictet table is annual like the world series
            if name == WORLD_FILE || name == PICTET_FILE {
                Freq::Yearly
            } else {
                Freq::Monthly
            }
        );
        assert!(ds.currency().is_some());
    }
}

/// Temporary folder that is deleted when the returned guard is dropped (end of the test).
fn scratch(tag: &str) -> (tempfile::TempDir, PathBuf) {
    let d = tempfile::Builder::new()
        .prefix(&format!("vivaplan-lib-{tag}-"))
        .tempdir()
        .unwrap();
    let p = d.path().to_path_buf();
    (d, p)
}

// #40: Short info of a monthly series with SARON (first and last value, NaN at the edge) and of an annual series.
#[test]
fn series_info_saron_range_and_frequency() {
    let monthly = DataSet::parse_csv(
            "m",
            "Date,Stocks,Bonds,Inflation,Saron\n2000-01,0.01,0,0,\n2000-02,0.01,0,0,0.01\n2000-03,0.01,0,0,0.02\n2000-04,0.01,0,0,\n",
        )
        .unwrap();
    let i = SeriesInfo::of(&monthly);
    assert!(i.monthly && i.has_saron);
    assert_eq!(i.saron_range, Some((YearMonth::new(2000, 2), YearMonth::new(2000, 3))));
    assert_eq!(i.entries, 4);

    let yearly = DataSet::parse_csv(
        "y",
        "Years,Stocks,Bonds,Inflation,Saron\n2000,0.05,0,0,\n2001,0.05,0,0,0.01\n2002,0.05,0,0,0.02\n",
    )
    .unwrap();
    let i = SeriesInfo::of(&yearly);
    assert!(!i.monthly);
    assert_eq!(i.saron_range, Some((YearMonth::new(2001, 1), YearMonth::new(2002, 1))));
}

#[test]
fn list_reads_only_csv_files() {
    let (_tmp, dir) = scratch("list");
    std::fs::write(dir.join("notiz.txt"), "x").unwrap();
    std::fs::create_dir_all(dir.join("ordner.csv")).unwrap();
    std::fs::write(dir.join("b.csv"), "Date,Stocks,Bonds,Inflation\n2000-01,0.01,0,0\n").unwrap();
    std::fs::write(dir.join("a.CSV"), "kaputt").unwrap();
    let l = list(&dir).unwrap();
    assert_eq!(
        l.iter().map(|e| e.file.as_str()).collect::<Vec<_>>(),
        ["a.CSV", "b.csv"]
    );
    assert!(l[0].error.is_some() && l[0].info.is_none());
    assert_eq!(l[1].reference, "library:b.csv");
    assert!(l[1].info.is_some() && l[1].error.is_none());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn snb_data_uses_csv_sources_only() {
    let (_tmp, dir) = scratch("snb");
    let builtin = import::SnbData::builtin();
    assert_eq!(snb_data(&dir).unwrap().usd_chf, builtin.usd_chf);
    std::fs::create_dir_all(dir.join(SOURCES_DIR)).unwrap();
    std::fs::write(dir.join(SOURCES_DIR).join("liesmich.txt"), "keine SNB-Datei").unwrap();
    // Other sources in the folder (JST extract) are not SNB files.
    std::fs::write(dir.join(SOURCES_DIR).join("jst-r6.csv"), "year,iso\n").unwrap();
    assert_eq!(snb_data(&dir).unwrap().cpi, builtin.cpi);
    // A file of its own replaces the built-in series.
    std::fs::write(
        dir.join(SOURCES_DIR).join("snb-plkopr.csv"),
        "\"CubeId\";\"plkopr\"\n\n\"Date\";\"D0\";\"Value\"\n\"2000-01\";\"LD2010100\";\"100\"\n",
    )
    .unwrap();
    assert_eq!(snb_data(&dir).unwrap().cpi.len(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn shiller_import_notes_when_snb_data_end_earlier() {
    let (_tmp, dir) = scratch("shiller");
    let mut raw = import::ShillerRaw::default();
    // 2020-01 to 2099-12: longer than the built-in SNB data.
    for i in 0..960 {
        let m = YearMonth::new(2020, 1).plus(i);
        raw.cpi.insert(m, 100.0 + i as f64);
        raw.real_tr_price.insert(m, 50.0 + i as f64);
        raw.real_tr_bonds.insert(m, 10.0);
    }
    let r = import_shiller_raw(&dir, &raw).unwrap();
    assert_eq!(r.written.len(), 3);
    assert_eq!(r.notes.len(), 1, "{:?}", r.notes);
    assert!(r.notes[0].contains("The CHF series ends"));
    assert!(dir.join("Shiller USD.csv").exists() && dir.join(CH_BONDS_FILE).exists());

    // If the series does not extend beyond the SNB data, there is no warning.
    let snb = import::SnbData::builtin();
    let snb_end = *snb
        .usd_chf
        .keys()
        .next_back()
        .unwrap()
        .min(snb.cpi.keys().next_back().unwrap());
    raw.cpi.retain(|m, _| *m <= snb_end);
    let r = import_shiller_raw(&dir, &raw).unwrap();
    assert!(r.notes.is_empty(), "{:?}", r.notes);
    let _ = std::fs::remove_dir_all(&dir);
}
