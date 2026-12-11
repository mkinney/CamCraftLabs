//! Shared by the part tests: the expected findings of each test part (data/mold/expected.json).
#![allow(dead_code)]

use machinability::brep::Brep;
use mold::{Check, Settings};
use serde_json::Value;
use std::collections::BTreeMap;

pub fn data(name: &str) -> String {
    format!("{}/../../data/mold/{name}", env!("CARGO_MANIFEST_DIR"))
}

pub fn expected() -> Value {
    let text = std::fs::read_to_string(data("expected.json")).expect("expected.json");
    serde_json::from_str(&text).expect("expected.json parses")
}

/// The parts of expected.json, sorted.
pub fn names() -> Vec<String> {
    let mut n: Vec<String> = expected()["parts"]
        .as_object()
        .expect("parts")
        .keys()
        .cloned()
        .collect();
    n.sort();
    n
}

/// The file name a part is stored under (its own, or the part it borrows).
pub fn file_of(name: &str, want: &Value) -> String {
    want.get("part")
        .and_then(Value::as_str)
        .unwrap_or(name)
        .to_string()
}

/// The settings of a part's entry.
pub fn settings(want: &Value) -> Settings {
    let args = want.get("settings").cloned().unwrap_or(Value::Null);
    let mut obj = serde_json::Map::new();
    if let Some(o) = args.as_object() {
        obj.extend(o.clone());
    }
    obj.insert("path".into(), Value::String(String::new()));
    mold::mcp::settings_from(&Value::Object(obj)).expect("settings")
}

pub fn counts(c: &Check) -> BTreeMap<String, u64> {
    let mut m = BTreeMap::new();
    for f in &c.report.findings {
        *m.entry(f.rule_id.clone()).or_insert(0) += 1;
    }
    m
}

/// Compares the check of a B-rep with its entry in expected.json; the list of differences.
pub fn check_brep(name: &str, b: &Brep, want: &Value) -> Vec<String> {
    let c = mold::check(name, b, &settings(want)).expect("check");
    let got = counts(&c);
    let rules = want["rules"].as_object().expect("rules");
    let mut ok = got.keys().all(|k| rules.contains_key(k));
    for (rule, n) in rules {
        ok &= got.get(rule).copied().unwrap_or(0) == n.as_u64().expect("count");
    }
    let mut fails = Vec::new();
    if !ok {
        let seen: Vec<String> = c
            .report
            .findings
            .iter()
            .map(|f| {
                format!(
                    "  {} {} | {:?} | {:?}",
                    f.rule_id, f.what, f.why.measured, f.why.limit
                )
            })
            .collect();
        fails.push(format!(
            "{name}: expected {rules:?}, got {got:?}\n{}",
            seen.join("\n")
        ));
    }
    if let Some(r) = want.get("nominal_wall") {
        let (lo, hi) = (r[0].as_f64().expect("lo"), r[1].as_f64().expect("hi"));
        if !c.nominal_wall.is_some_and(|t| (lo..=hi).contains(&t)) {
            fails.push(format!(
                "{name}: nominal wall {:?} not in {lo}..{hi}",
                c.nominal_wall
            ));
        }
    }
    for f in &c.report.findings {
        if let Err(e) = f.validate() {
            fails.push(format!("{name}: {e}"));
        }
        if f.tool != "mold" {
            fails.push(format!("{name}: tool {}", f.tool));
        }
    }
    let drafts = [
        "MOLD-DRAFT",
        "MOLD-DRAFT-TEXTURE",
        "CAST-DRAFT",
        "CAST-DRAFT-SAND",
    ]
    .iter()
    .map(|r| got.get(*r).copied().unwrap_or(0))
    .sum::<u64>();
    let steps = c
        .draft_script
        .as_ref()
        .and_then(|s| s["commands"].as_array().map(Vec::len))
        .unwrap_or(0) as u64;
    if steps != drafts {
        fails.push(format!(
            "{name}: {drafts} draft finding(s) but {steps} solid.draft step(s)"
        ));
    }
    if c.marks.len() != c.report.findings.len() {
        fails.push(format!(
            "{name}: {} marks for {} findings",
            c.marks.len(),
            c.report.findings.len()
        ));
    }
    fails
}

/// Checks every part of expected.json from `<dir>/<file>.<ext>`.
pub fn check_dir(dir: &str, ext: &str) -> Vec<String> {
    let exp = expected();
    let mut fails = Vec::new();
    for name in names() {
        let want = &exp["parts"][&name];
        let path = data(&format!("{dir}/{}.{ext}", file_of(&name, want)));
        match machinability::reader::load(&path) {
            Ok(b) => fails.extend(check_brep(&name, &b, want)),
            Err(e) => fails.push(format!("{name}: {e}")),
        }
    }
    fails
}
