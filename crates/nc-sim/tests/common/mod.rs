#![allow(dead_code)] // each test file uses part of these helpers

//! Shared helpers for the nc-sim tests: the real 770MX rules and machine file.

use std::path::PathBuf;

use nc_sim::run_record::{RunRecord, serial_prefix_of};
use nc_sim::{Machine, Rules, Run, load, simulate};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn rules_and_machine() -> (Rules, Machine) {
    load(
        &root().join("machines/tormach-770mx.toml"),
        &root().join("data/ncfacts"),
    )
    .expect("the 770MX rules load from data/ncfacts")
}

/// A program preamble: inch, XY plane, absolute, a tool loaded with a feed rate.
pub const HEAD: &str = "G20 G17 G90 G91.1 G94 G40 G49 G80\nT1 M6\nG43 H1\nS3000 M3\nF20\n";

pub fn run(body: &str) -> Run {
    let (rules, machine) = rules_and_machine();
    simulate(&format!("{HEAD}{body}\nM30\n"), &rules, &machine)
}

/// The real (not `sample = true`) run records of the 770MX on file.
pub fn real_records() -> Vec<RunRecord> {
    let dir = root().join("data/machine-runs/tormach-770mx");
    let mut out = Vec::new();
    for e in std::fs::read_dir(&dir).expect("record folder") {
        let path = e.expect("entry").path();
        if path.extension().is_none_or(|x| x != "toml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("record");
        let r = RunRecord::from_toml(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        if !r.sample {
            out.push(r);
        }
    }
    out
}

/// The 770MX values that depend on the serial prefix, as
/// `[spindle.min_rpm, feed.max_per_min, feed.x, feed.y, feed.z]`, from
/// docs/nc-sim-770mx-manual-values.md: MF UM10587 0626A p. 32 and p. 33; ML UM10864 1225B
/// p. 30 and p. 98. With no prefix named, the stricter of the two
/// (docs/decisions/99-770mx-machine-values.md).
pub fn prefix_column(prefix: Option<&str>) -> [f64; 5] {
    match prefix {
        Some("MF") => [175.0, 300.0, 300.0, 300.0, 250.0],
        Some("ML") => [250.0, 450.0, 450.0, 450.0, 420.0],
        _ => [250.0, 300.0, 300.0, 300.0, 250.0],
    }
}

/// The serial prefix the machine file's column must follow: the one the real records
/// name, which the file must declare the same; with no record naming one, the one the
/// file itself declares (the owner's answer on CamCraftLabs#173, 2026-12-11, in
/// docs/decisions/174-mf-serial-prefix.md). With neither, the stricter-of-two column.
pub fn file_prefix(records: &[RunRecord], m: &Machine) -> Result<Option<String>, String> {
    let named = serial_prefix_of(records)?;
    match (named.as_deref(), m.serial_prefix.as_deref()) {
        (Some(r), Some(d)) if r != d => Err(format!(
            "the real runs name serial prefix {r}, but the machine file declares {d}"
        )),
        _ => Ok(named.or_else(|| m.serial_prefix.clone())),
    }
}

/// The same five values as they are in a machine file (a missing axis limit is NaN).
pub fn file_column(m: &Machine) -> [f64; 5] {
    let f = &m.feed;
    [
        m.spindle.min_rpm,
        f.max_per_min,
        f.x.unwrap_or(f64::NAN),
        f.y.unwrap_or(f64::NAN),
        f.z.unwrap_or(f64::NAN),
    ]
}

pub fn refusal(run: &Run) -> Option<&str> {
    run.issues
        .iter()
        .find(|i| i.refusal)
        .map(|i| i.rule_id.as_str())
}
