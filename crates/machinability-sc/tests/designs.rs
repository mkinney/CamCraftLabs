//! Every SolidCraft test design (`tools/solidcraft-parts/designs/*.sc`) through the page's path:
//! the design to STEP with SolidCraft's engine (this crate), the STEP read by the page's reader
//! (machinability-web) and analyzed. It must give the findings of `data/machinability/expected.json`
//! and the same findings as the command-line tool, which reads a design through SolidCraft headless
//! and the OpenCascade reader: its output for each design is stored as
//! `data/machinability/solidcraft/<name>.brep.json` (decision 33-solidcraft-input, item 3).

use machinability::brep::Brep;
use machinability::{Analysis, Settings, analyze};
use std::collections::BTreeMap;

fn root(rel: &str) -> String {
    format!("{}/../../{rel}", env!("CARGO_MANIFEST_DIR"))
}

fn designs() -> Vec<String> {
    let dir = root("tools/solidcraft-parts/designs");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{dir}: {e}"))
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter_map(|f| f.strip_suffix(".sc").map(String::from))
        .collect();
    names.sort();
    names
}

fn expected() -> serde_json::Value {
    let text = std::fs::read_to_string(root("data/machinability/expected.json")).expect("expected");
    serde_json::from_str(&text).expect("expected.json parses")
}

/// The six sides and the default tool radius: the settings of expected.json.
fn settings() -> Settings {
    Settings {
        directions: machinability::settings::six_axes(),
        ..Settings::default()
    }
}

/// What must be the same: each rule with its severity and count, the setups, the score, the
/// verdict and the faces each finding marks.
fn summary(a: &Analysis) -> String {
    let mut by: BTreeMap<String, usize> = BTreeMap::new();
    for f in &a.report.findings {
        *by.entry(format!("{} {:?}", f.rule_id, f.severity))
            .or_default() += 1;
    }
    let marks: Vec<_> = a.marks.iter().map(|m| (&m.rule_id, &m.faces)).collect();
    format!(
        "{by:?} setups {} {:?} score {:.1} {} marks {marks:?}",
        a.setups, a.setup_directions, a.score, a.verdict
    )
}

/// The findings of `a` against the part's entry in expected.json: each rule's exact count, no
/// other rule, the score range and the setups.
fn check_expected(name: &str, a: &Analysis, want: &serde_json::Value) -> Vec<String> {
    let mut fails = Vec::new();
    let mut got: BTreeMap<&str, u64> = BTreeMap::new();
    for f in &a.report.findings {
        *got.entry(f.rule_id.as_str()).or_default() += 1;
    }
    let rules = want["rules"].as_object().cloned().unwrap_or_default();
    let want_rules: BTreeMap<&str, u64> = rules
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_u64().unwrap_or(0)))
        .collect();
    if got != want_rules {
        fails.push(format!("{name}: rules {got:?}, expected {want_rules:?}"));
    }
    if let Some([lo, hi]) = want["score"].as_array().map(|s| {
        [
            s[0].as_f64().unwrap_or(f64::NAN),
            s[1].as_f64().unwrap_or(f64::NAN),
        ]
    }) && !(lo..=hi).contains(&a.score)
    {
        fails.push(format!("{name}: score {} not in [{lo}, {hi}]", a.score));
    }
    if let Some(s) = want["setups"].as_u64()
        && a.setups as u64 != s
    {
        fails.push(format!("{name}: {} setups, expected {s}", a.setups));
    }
    fails
}

#[test]
fn every_test_design_gives_the_cli_findings_on_the_page_path() {
    let names = designs();
    // The issue's ten test parts and more: every design in the folder is checked.
    assert!(names.len() >= 10, "{names:?}");
    let exp = expected();
    let mut fails = Vec::new();
    for name in &names {
        let design = std::fs::read(root(&format!("tools/solidcraft-parts/designs/{name}.sc")))
            .expect("design");
        let step = match machinability_sc::design_to_step(&design) {
            Ok(s) => s,
            Err(e) => {
                fails.push(format!("{name}: {e}"));
                continue;
            }
        };
        let text = String::from_utf8(step).expect("STEP is text");
        let page = machinability_web::step::read(&text).unwrap_or_else(|e| panic!("{name}: {e}"));
        let page = analyze(name, &page, &settings()).expect("page analysis");
        let stored = std::fs::read_to_string(root(&format!(
            "data/machinability/solidcraft/{name}.brep.json"
        )))
        .expect("stored CLI output");
        let cli = Brep::from_json(&stored).expect("brep json");
        let cli = analyze(name, &cli, &settings()).expect("cli analysis");
        let (c, p) = (summary(&cli), summary(&page));
        if c != p {
            fails.push(format!("{name}:\n  cli  {c}\n  page {p}"));
        }
        fails.extend(check_expected(name, &page, &exp["parts"][name]));
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

#[test]
fn what_is_not_a_design_gets_a_clear_error() {
    let e = machinability_sc::design_to_step(b"ISO-10303-21;").expect_err("STEP is not a design");
    assert!(e.contains("not a SolidCraft design"), "{e}");
    let e = machinability_sc::design_to_step(b"").expect_err("empty");
    assert!(e.contains("not a SolidCraft design"), "{e}");
    // A zip that is not a design: SolidCraft's own error, named as such.
    let e = machinability_sc::design_to_step(b"PK\x03\x04garbage").expect_err("broken zip");
    assert!(e.starts_with("SolidCraft cannot open the design"), "{e}");
}

#[test]
fn a_cut_off_design_gets_solidcraft_s_error() {
    let design = std::fs::read(root("tools/solidcraft-parts/designs/clean.sc")).expect("design");
    let cut = &design[..design.len() / 2];
    let e = machinability_sc::design_to_step(cut).expect_err("a cut-off design");
    assert!(e.starts_with("SolidCraft cannot open the design"), "{e}");
}

#[test]
fn a_design_over_solidcraft_s_size_limit_is_refused_before_it_is_read() {
    let max = solidcraft_engine_limit();
    let big = vec![b'P'; max + 1];
    let e = machinability_sc::design_to_step(&big).expect_err("too large");
    assert!(e.contains("SolidCraft reads designs up to"), "{e}");
}

fn solidcraft_engine_limit() -> usize {
    machinability_sc::max_design_bytes()
}
