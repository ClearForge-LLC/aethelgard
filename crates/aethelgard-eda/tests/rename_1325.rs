//! `AET-WO-1325` row `1236` (`AET-WO-1313` Q4): a name-independence guard that
//! measures order, not size. Each renaming permutes the specification's
//! references among those of one prefix and one length, so no part's
//! silkscreen keep-out box changes, and rewrites every string equal to one.
//! Under a declared outline bound the placer reads no name (`AET-WO-1313c`),
//! so the board's layout, the multiset of each footprint's library id, value,
//! position and rotation, is the same under every renaming.
//!
//! Row `1237` (ruled Q6): `test_points`' document order moves no board. Every
//! committed board with test points is byte-identical under the reversed
//! order and 8 seeded shuffles. Sentinel-01's three run here; Sentinel-03's
//! three, at 70 s an emit, and the step-0 measurement compile only under
//! `RUSTFLAGS="--cfg aethelgard_measure"`. They are not `#[ignore]`d, because
//! `ci/shard.sh` refuses any ignored test in the workspace.
//!
//! Reads committed specifications at run time; excluded from the package.

// `aethelgard_measure` is set by hand only, for the runs named below.
#![allow(unexpected_cfgs)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use aethelgard_eda::sexpr;
use serde_json::Value;
use sha2::{Digest, Sha256};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// SplitMix64: a fixed, toolchain-independent sequence for the renamings.
struct SplitMix(u64);

impl SplitMix {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

/// Every value of a `reference` key, at any depth.
fn references(v: &Value, out: &mut BTreeSet<String>) {
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                if k == "reference"
                    && let Value::String(s) = x
                {
                    out.insert(s.clone());
                }
                references(x, out);
            }
        }
        Value::Array(a) => a.iter().for_each(|x| references(x, out)),
        _ => {}
    }
}

/// A reference's class: its letters and its length, which a renaming keeps.
fn class(r: &str) -> (String, usize) {
    (
        r.chars().take_while(|c| c.is_ascii_alphabetic()).collect(),
        r.len(),
    )
}

/// The renaming of `seed`: each class's references shuffled among themselves.
fn renaming(refs: &BTreeSet<String>, seed: u64) -> BTreeMap<String, String> {
    let mut classes: BTreeMap<(String, usize), Vec<String>> = BTreeMap::new();
    for r in refs {
        classes.entry(class(r)).or_default().push(r.clone());
    }
    let mut rng = SplitMix(seed);
    let mut out = BTreeMap::new();
    for members in classes.values() {
        let mut to = members.clone();
        for i in (1..to.len()).rev() {
            let j = usize::try_from(rng.next() % (i as u64 + 1)).unwrap();
            to.swap(i, j);
        }
        out.extend(members.iter().cloned().zip(to));
    }
    out
}

/// `v` with every string [`rename`]d.
fn renamed(v: &Value, map: &BTreeMap<String, String>) -> Value {
    match v {
        Value::String(s) => Value::String(rename(s, map)),
        Value::Array(a) => Value::Array(a.iter().map(|x| renamed(x, map)).collect()),
        Value::Object(m) => Value::Object(
            m.iter()
                .map(|(k, x)| (k.clone(), renamed(x, map)))
                .collect(),
        ),
        x => x.clone(),
    }
}

/// A reference renamed, and an acknowledgement id `<kind>:<reference>`
/// with its reference renamed; every other string as it is.
fn rename(s: &str, map: &BTreeMap<String, String>) -> String {
    if let Some(to) = map.get(s) {
        return to.clone();
    }
    match s.split_once(':') {
        Some((kind, r)) if map.contains_key(r) => format!("{kind}:{}", map[r]),
        _ => s.to_owned(),
    }
}

/// The board `spec` emits, from its bytes as the CLI reads them.
fn emit(bytes: &[u8]) -> Result<String, String> {
    let spec: aethelgard_ir::Specification =
        serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    spec.validate()
        .map_err(|e| format!("validate {}: {e}", e.kind()))?;
    let table = aethelgard_svd_hal::pin_table(&spec.mcu.part).map_err(|e| e.to_string())?;
    let sha: String = Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let solved = aethelgard_ir::solve(&spec, &table, &sha).map_err(|e| e.to_string())?;
    aethelgard_eda::schematic::emit(&spec, &solved, &table)
        .map(|e| e.board)
        .map_err(|e| e.to_string())
}

/// The layout: each footprint's library id, `Value`, `(at …)` and nothing
/// that names it, as a sorted list.
fn layout(board: &str) -> Vec<String> {
    let tree = sexpr::parse(board).unwrap();
    let mut out: Vec<String> = tree
        .children("footprint")
        .map(|fp| {
            let at = fp.child("at").map(sexpr::write).unwrap_or_default();
            format!(
                "{} {} {at}",
                fp.arg(1).unwrap_or(""),
                fp.property("Value").unwrap_or("")
            )
        })
        .collect();
    out.sort();
    out
}

/// One specification under `seeds`: how many renamings give its own layout,
/// and how many renamed nothing or were refused.
#[cfg(aethelgard_measure)]
fn measure(spec: &str, seeds: std::ops::Range<u64>) -> (usize, usize, Vec<String>) {
    let bytes = std::fs::read(root().join(spec)).unwrap();
    let value: Value = serde_json::from_slice(&bytes).unwrap();
    let own = layout(&emit(&bytes).unwrap_or_else(|e| panic!("{spec}: {e}")));
    // The identity control: the same rewrite with no renaming gives the
    // same layout, so a difference below is the names' and not the path's.
    let identity = serde_json::to_vec_pretty(&renamed(&value, &BTreeMap::new())).unwrap();
    assert_eq!(layout(&emit(&identity).unwrap()), own, "{spec}: identity");
    let mut refs = BTreeSet::new();
    references(&value, &mut refs);
    let (mut same, mut differ, mut refused) = (0, 0, Vec::new());
    for seed in seeds {
        let map = renaming(&refs, seed);
        let bytes = serde_json::to_vec_pretty(&renamed(&value, &map)).unwrap();
        match emit(&bytes) {
            Ok(b) if layout(&b) == own => same += 1,
            Ok(_) => differ += 1,
            Err(e) => refused.push(format!("seed {seed}: {e}")),
        }
    }
    (same, differ, refused)
}

/// The guard: a bounded board's layout is the same under every renaming.
/// The reference with a 60 x 60 mm bound (it is 44.1 x 48.5 mm unbounded),
/// so the placer takes the bounded path; each seed renames for real (both
/// its `U` and its `J` references are three of one length).
#[test]
fn a_bounded_boards_layout_reads_no_name() {
    let mut value: Value = serde_json::from_slice(
        &std::fs::read(root().join("examples/sentinel-01-minimal.json")).unwrap(),
    )
    .unwrap();
    value["board"]["max_outline_um"] = serde_json::json!({"width": 60_000, "height": 60_000});
    let bytes = serde_json::to_vec_pretty(&value).unwrap();
    let own = layout(&emit(&bytes).unwrap());
    let mut refs = BTreeSet::new();
    references(&value, &mut refs);
    for seed in 0..8 {
        let map = renaming(&refs, seed);
        assert!(
            map.iter().any(|(a, b)| a != b),
            "seed {seed} renames nothing"
        );
        let renamed = serde_json::to_vec_pretty(&renamed(&value, &map)).unwrap();
        let board = emit(&renamed).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        assert_eq!(layout(&board), own, "seed {seed}: {map:?}");
    }
}

/// The measurement behind row 1236 (`AET-WO-1313` Q4): every committed
/// board, bounded or not, under `SEEDS` renamings (20 by default):
/// `RUSTFLAGS="--cfg aethelgard_measure" cargo test -p aethelgard-eda --test rename_1325 -- measure_every --nocapture`.
#[cfg(aethelgard_measure)]
#[test]
fn measure_every_committed_board() {
    let list = std::fs::read_to_string(root().join("spike/1325/specs.txt")).unwrap();
    let seeds = std::env::var("SEEDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(20u64);
    let only = std::env::var("ONLY").ok();
    let skip = std::env::var("SKIP").ok();
    for spec in list.lines().filter(|l| {
        only.as_deref().is_none_or(|o| l.contains(o))
            && skip.as_deref().is_none_or(|s| !l.contains(s))
    }) {
        let bytes = std::fs::read(root().join(spec)).unwrap();
        if emit(&bytes).is_err() {
            continue;
        }
        let (same, differ, refused) = measure(spec, 0..seeds);
        println!(
            "RENAME {spec} same={same} differ={differ} refused={} {}",
            refused.len(),
            refused.first().map(String::as_str).unwrap_or("")
        );
    }
}

/// `v` with its `test_points` in the order `perm` gives.
fn reordered(v: &Value, perm: &[usize]) -> Vec<u8> {
    let mut v = v.clone();
    let tps = v["test_points"].as_array().unwrap().clone();
    v["test_points"] = Value::Array(perm.iter().map(|&i| tps[i].clone()).collect());
    serde_json::to_vec_pretty(&v).unwrap()
}

/// Each order the guard tries: reversed, then 8 seeded shuffles
/// (Fisher-Yates on [`SplitMix`]).
fn orders(n: usize) -> Vec<(String, Vec<usize>)> {
    let mut out = vec![("reversed".to_owned(), (0..n).rev().collect())];
    for seed in 1..=8u64 {
        let mut perm: Vec<usize> = (0..n).collect();
        let mut rng = SplitMix(seed);
        for i in (1..n).rev() {
            let j = usize::try_from(rng.next() % (i as u64 + 1)).unwrap();
            perm.swap(i, j);
        }
        out.push((format!("shuffle {seed}"), perm));
    }
    out
}

fn order_moves_nothing(spec: &str) {
    let v: Value = serde_json::from_slice(&std::fs::read(root().join(spec)).unwrap()).unwrap();
    let n = v["test_points"].as_array().map_or(0, Vec::len);
    assert!(n >= 2, "{spec} has {n} test points");
    let declared = emit(&reordered(&v, &(0..n).collect::<Vec<_>>())).unwrap();
    for (what, perm) in orders(n) {
        let board = emit(&reordered(&v, &perm)).unwrap_or_else(|e| panic!("{spec} {what}: {e}"));
        assert!(
            board == declared,
            "{spec}: the board moves with test_points {what} ({perm:?})"
        );
    }
}

#[test]
fn test_point_order_moves_no_sentinel_01_board() {
    for spec in [
        "examples/sentinel-01.json",
        "examples/sentinel-01-ext-bmp581.json",
        "crates/aethelgard-cli/tests/fixtures/sentinel-01-bench.json",
    ] {
        order_moves_nothing(spec);
    }
}

/// 27 emits at 70 s:
/// `RUSTFLAGS="--cfg aethelgard_measure" cargo test -p aethelgard-eda --release --test rename_1325 -- test_point_order`.
#[cfg(aethelgard_measure)]
#[test]
fn test_point_order_moves_no_sentinel_03_board() {
    for spec in [
        "examples/sentinel-03.json",
        "crates/aethelgard-cli/tests/fixtures/sentinel-03-radio.json",
        "crates/aethelgard-cli/tests/fixtures/sentinel-03-unsplit.json",
    ] {
        order_moves_nothing(spec);
    }
}
