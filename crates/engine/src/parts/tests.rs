use super::*;
use crate::time::YearMonth;
use serde_json::json;

fn part(index: usize, count: usize) -> Part {
    Part::new(index, count).unwrap()
}

/// #497/AK4: The ranges of the parts cover every item once and in order, also with fewer items than parts.
#[test]
fn issue_497_ak4_ranges_cover_every_item_once() {
    for (n, count) in [(1000, 3), (1000, 8), (1, 1), (3, 8), (0, 4), (1_000_000, MAX_PARTS)] {
        let ranges: Vec<_> = (0..count).map(|i| part(i, count).range(n)).collect();
        assert_eq!((ranges[0].start, ranges[count - 1].end), (0, n));
        assert!(ranges.windows(2).all(|w| w[0].end == w[1].start), "{n}/{count}");
        let (min, max) = (n / count, n.div_ceil(count));
        assert!(ranges.iter().all(|r| (min..=max).contains(&r.len())), "{n}/{count}");
        for unit in 0..20 {
            assert_eq!((0..count).filter(|&i| part(i, count).takes(unit)).count(), 1);
        }
    }
    assert_eq!(part(1, 3).range(10), 3..6);
}

#[test]
fn issue_497_part_numbers_are_checked() {
    assert!(Part::new(0, 1).is_some() && Part::new(MAX_PARTS - 1, MAX_PARTS).is_some());
    for (index, count) in [(0, 0), (3, 3), (0, MAX_PARTS + 1)] {
        assert!(Part::new(index, count).is_none(), "{index}/{count}");
    }
}

/// #497: Numbers keep all bits, and cut or foreign bytes are refused without a panic.
#[test]
fn issue_497_values_keep_their_bits() {
    type Value = (Vec<f64>, Option<YearMonth>, String);
    let v: Value = (
        vec![0.1 + 0.2, -0.0, f64::NAN, f64::INFINITY, 5e-324],
        Some(YearMonth::new(2031, 7)),
        "Zürich".into(),
    );
    let mut bytes = vec![];
    v.put(&mut bytes);
    let mut r = Reader::new(&bytes);
    let back = Value::read_from(&mut r).unwrap();
    assert!(r.is_empty());
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    assert_eq!(bits(&back.0), bits(&v.0));
    assert_eq!((back.1, back.2), (v.1, v.2));
    for n in 0..bytes.len() {
        assert!(Value::read_from(&mut Reader::new(&bytes[..n])).is_none(), "{n}");
    }
    assert!(Option::<u8>::read_from(&mut Reader::new(&[2, 0])).is_none());
    assert!(Vec::<u8>::read_from(&mut Reader::new(&u64::MAX.to_le_bytes())).is_none());
}

fn plan(paths: usize) -> serde_json::Value {
    let mut p = crate::api::example_plan();
    p["returns"]["source"] = json!("parametric");
    p["returns"]["parametric"]["paths"] = json!(paths);
    p["scenarios"] = json!({ "sweeps": [] });
    p
}

fn compute_all(cmd: &str, args: &serde_json::Value, count: usize) -> Vec<Vec<u8>> {
    let none = Path::new(crate::library::NO_FOLDER);
    (0..count)
        .map(|i| compute(cmd, args, none, Path::new("/"), part(i, count)).unwrap())
        .collect()
}

fn merge_all(cmd: &str, args: &serde_json::Value, parts: &[Vec<u8>]) -> std::result::Result<String, Message> {
    let parts: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    merge(cmd, args, Path::new(crate::library::NO_FOLDER), Path::new("/"), &parts)
}

/// #497: Missing, doubled, cut, extended and foreign parts give an error instead of a wrong result.
#[test]
fn issue_497_parts_that_do_not_fit_are_refused() {
    let cmd = "run_simulation";
    let args = json!({ "plan": plan(20) });
    let mut reseeded = plan(20);
    reseeded["returns"]["parametric"]["seed"] = json!(987);
    let good = compute_all(cmd, &args, 3);
    assert!(merge_all(cmd, &args, &good).is_ok());
    let changed = |f: &dyn Fn(&mut Vec<Vec<u8>>)| {
        let mut parts = good.clone();
        f(&mut parts);
        parts
    };
    let cases = [
        ("none", vec![]),
        ("missing", changed(&|p| p.truncate(2))),
        ("doubled", changed(&|p| p[2] = p[1].clone())),
        ("one too many", changed(&|p| p.push(p[0].clone()))),
        ("empty", changed(&|p| p[1].clear())),
        ("cut", changed(&|p| p[1].truncate(200))),
        ("cut in the bands", changed(&|p| _ = p[2].pop())),
        ("extended", changed(&|p| p[0].push(0))),
        (
            "of another division",
            changed(&|p| p[0] = compute_all(cmd, &args, 2)[0].clone()),
        ),
        // same number and size of all values: only the fingerprint of the request tells
        (
            "of the plan before a change",
            changed(&|p| p[0] = compute_all(cmd, &json!({ "plan": reseeded }), 3)[0].clone()),
        ),
        (
            "of another plan",
            changed(&|p| p[0] = compute_all(cmd, &json!({ "plan": plan(21) }), 3)[0].clone()),
        ),
    ];
    for (what, parts) in cases {
        assert_eq!(merge_all(cmd, &args, &parts).unwrap_err(), mismatch(), "{what}");
    }
}

/// #497: The same for the recomputed runs, and only the long computations can be divided.
#[test]
fn issue_497_reruns_and_other_commands_are_checked() {
    let args = json!({ "plan": plan(20), "picks": [[0, 1], [50, 2]] });
    let mut parts = compute_all("rerun_paths", &args, 2);
    parts[1].push(0);
    assert_eq!(merge_all("rerun_paths", &args, &parts).unwrap_err(), mismatch());
    let none = Path::new("");
    for cmd in ["preview", "", "bench_plan"] {
        assert!(compute(cmd, &args, none, none, part(0, 1)).is_err(), "{cmd}");
        assert!(merge(cmd, &args, none, none, &[&[]]).is_err(), "{cmd}");
    }
}

/// #497: A part computes only its own paths and searches; the merging computes none of them.
#[test]
fn issue_497_every_part_computes_only_its_share() {
    let source = Paths::List(vec![]);
    let whole = Runs::Whole;
    let one = Runs::part(part(1, 3), 0);
    let bytes = compute_all("optimize", &json!({}), 1);
    let refs: Vec<&[u8]> = bytes.iter().map(Vec::as_slice).collect();
    let merged = Runs::merged(&refs, fingerprint("optimize", &json!({}))).unwrap();
    assert!(whole.computes(0..1) && whole.is_whole() && !whole.is_part());
    assert!(one.computes(0..2) && !one.computes(2..4) && one.is_part() && !one.is_whole());
    assert!(!merged.computes(0..9) && !merged.is_whole() && !merged.is_part());
    assert!(matches!(whole.share(source), Paths::List(_)));
    let named = |s: &str| crate::market::MarketPath::with_capacity(msg!(raw_error, detail = s), 0);
    let shared = one.share(Paths::List(vec![named("a"), named("b"), named("c")]));
    assert_eq!((shared.len(), shared.get(0).label.to_string()), (1, "b".to_string()));
    assert_eq!(shared.label(0), shared.get(0).label);
}

/// #497: Work that the merging saves: it generates no paths, and as many runs as allowed are recomputed in the parts.
#[test]
fn issue_497_merging_leaves_the_work_to_the_parts() {
    let p: crate::model::Plan = serde_json::from_value(plan(5)).unwrap();
    let sim = Simulator::new(&p).unwrap();
    let source = || batch::path_source(&p, &sim, None).unwrap();
    let args = json!({});
    let bytes = compute_all("optimize", &args, 1);
    let merged = Runs::merged(&[&bytes[0]], fingerprint("optimize", &args)).unwrap();
    let mut cache = PathCache::default();
    assert!(matches!(merged.cached(source(), &mut cache), Paths::Parametric(_)));
    assert!(matches!(Runs::Whole.cached(source(), &mut cache), Paths::Shared(_)));

    let none = Path::new(crate::library::NO_FOLDER);
    let part_of = |count: usize| {
        let args = json!({ "plan": plan(5), "picks": vec![(50, 1); count] });
        rerun_part(&args, none, Path::new("/"), part(0, 50))
    };
    assert!(part_of(crate::api::MAX_PICKS).is_some());
    assert!(part_of(crate::api::MAX_PICKS + 1).is_none());
}
