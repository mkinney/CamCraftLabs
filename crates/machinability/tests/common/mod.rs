//! Shared by the part tests: the expected findings of each test part (data/machinability/expected.json).
#![allow(dead_code)]

use machinability::{Analysis, Settings, analyze_file};
use serde_json::Value;
use std::collections::BTreeMap;

pub fn data(name: &str) -> String {
    format!(
        "{}/../../data/machinability/{name}",
        env!("CARGO_MANIFEST_DIR")
    )
}

pub fn expected() -> Value {
    let text = std::fs::read_to_string(data("expected.json")).expect("expected.json");
    serde_json::from_str(&text).expect("expected.json parses")
}

pub fn counts(a: &Analysis) -> BTreeMap<String, u64> {
    let mut m = BTreeMap::new();
    for f in &a.report.findings {
        *m.entry(f.rule_id.clone()).or_insert(0) += 1;
    }
    m
}

/// Analyzes every part as `parts/<name>.<ext>` and compares it with its expected findings.
/// Returns the list of differences (empty when all match).
pub fn check_parts(ext: &str) -> Vec<String> {
    let exp = expected();
    let parts = exp["parts"].as_object().expect("parts");
    assert!(
        parts.len() >= 8,
        "the set has a clean part and seven problem parts"
    );
    let mut fails: Vec<String> = Vec::new();
    for (name, want) in parts {
        let path = data(&format!("parts/{name}.{ext}"));
        let a = analyze_file(&path, &Settings::default()).unwrap_or_else(|e| panic!("{name}: {e}"));
        let got = counts(&a);
        let rules = want["rules"].as_object().expect("rules");
        let mut ok = got.keys().all(|k| rules.contains_key(k));
        for (rule, n) in rules {
            ok &= got.get(rule).copied().unwrap_or(0) == n.as_u64().expect("count");
        }
        if !ok {
            let seen: Vec<String> = a
                .report
                .findings
                .iter()
                .map(|f| format!("{} {} @ {:?}", f.rule_id, f.what, f.location.detail))
                .collect();
            fails.push(format!(
                "{name}: expected {rules:?}, got {got:?}\n{}",
                seen.join("\n")
            ));
        }
        if a.setups as u64 != want["setups"].as_u64().expect("setups") {
            fails.push(format!(
                "{name}: setups {} {:?}",
                a.setups, a.setup_directions
            ));
        }
        let (lo, hi) = (
            want["score"][0].as_f64().expect("lo"),
            want["score"][1].as_f64().expect("hi"),
        );
        if !(lo..=hi).contains(&a.score) {
            fails.push(format!("{name}: score {} not in {lo}..{hi}", a.score));
        }
        for f in &a.report.findings {
            if let Err(e) = f.validate() {
                fails.push(format!("{name}: {e}"));
            }
        }
        if let Some(face) = want.get("undercut_face_normal") {
            let n: Vec<f64> = (0..3).map(|k| face[k].as_f64().unwrap_or(9.0)).collect();
            let b = machinability::reader::load(&path).expect("load");
            let found = a
                .marks
                .iter()
                .filter(|m| m.rule_id == "MACH-UNDERCUT")
                .flat_map(|m| m.faces.iter())
                .any(|id| {
                    b.faces[*id]
                        .normal
                        .iter()
                        .zip(&n)
                        .all(|(x, y)| (x - y).abs() < 1e-6)
                });
            if !found {
                fails.push(format!(
                    "{name}: no undercut finding on a face with normal {n:?}"
                ));
            }
        }
    }
    fails
}
