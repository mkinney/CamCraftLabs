//! The coverage cases (coverage/*.json) and worked examples (examples/*.json) that CI runs through
//! SolidCraft headless (ci/coverage_check.py) are well formed, and the crate README's coverage
//! table has a row for each, so the table cannot drift from what CI runs. CamCraftLabs#742.

use make_parametric_plugin::skip::Reason;
use serde_json::Value;
use std::fs;
use std::path::Path;

const REASONS: [Reason; 7] = [
    Reason::Expression,
    Reason::Text,
    Reason::Driven,
    Reason::Error,
    Reason::Zero,
    Reason::NoDimension,
    Reason::NoNumericInput,
];

fn cases(folder: &str) -> Vec<(String, Value)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(folder);
    let mut out: Vec<(String, Value)> = fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{folder}: {e}"))
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .map(|p| {
            let text = fs::read_to_string(&p).unwrap_or_default();
            let v = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{p:?}: {e}"));
            let stem = p.file_stem().and_then(|s| s.to_str()).unwrap_or_default();
            (stem.to_string(), v)
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

fn check(name: &str, case: &Value) {
    let text = |k: &str| case.get(k).and_then(Value::as_str).unwrap_or_default();
    assert!(!text("kind").is_empty(), "{name}: no kind");
    assert!(!text("description").is_empty(), "{name}: no description");
    let design = case["design"].as_array().map_or(0, Vec::len);
    assert!(design > 0, "{name}: no design commands");
    if let Some(skip) = case.get("skip") {
        let reason = skip["reason"].as_str().unwrap_or_default();
        assert!(
            REASONS.iter().any(|r| r.code() == reason),
            "{name}: unknown reason {reason}"
        );
        assert!(skip["owner"].is_string(), "{name}: skip has no owner");
        assert!(
            skip["evidence"].as_str().is_some_and(|e| e.len() > 20),
            "{name}: a skip states its evidence"
        );
        return;
    }
    let inputs = case["inputs"].as_object().expect("inputs");
    for (owner, fields) in inputs {
        for f in fields.as_array().expect("fields") {
            let q = f["quantity"].as_str().unwrap_or_default();
            assert!(
                matches!(q, "length" | "angle" | "count"),
                "{name}: {owner} has quantity {q}"
            );
        }
    }
    let params = case["parameters"].as_array().expect("parameters");
    assert!(!params.is_empty(), "{name}: no parameter is changed");
    for p in params {
        let (owner, field) = (p["owner"].as_str(), p["field"].as_str());
        let listed = owner
            .and_then(|o| inputs.get(o))
            .and_then(Value::as_array)
            .is_some_and(|fs| fs.iter().any(|f| f["field"].as_str() == field));
        assert!(listed, "{name}: {owner:?}.{field:?} is not a listed input");
        assert!(p["to"].is_string() && p["name"].is_string(), "{name}: {p}");
    }
    assert!(
        case["reference"].as_array().map_or(0, Vec::len) > 0,
        "{name}: no reference design"
    );
}

#[test]
fn every_case_and_example_is_well_formed() {
    let all: Vec<_> = cases("coverage")
        .into_iter()
        .chain(cases("examples"))
        .collect();
    assert!(all.len() >= 30, "the sweep has {} cases", all.len());
    for (name, case) in &all {
        check(name, case);
    }
}

#[test]
fn the_readme_table_has_a_row_for_every_case() {
    let readme = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("README.md"))
        .unwrap_or_default();
    for (name, case) in cases("coverage").into_iter().chain(cases("examples")) {
        let row = format!("| {name} |");
        let line = readme.lines().find(|l| l.starts_with(&row));
        let line = line.unwrap_or_else(|| panic!("README.md: no row for {name}"));
        let verdict = if case.get("skip").is_some() {
            "skipped"
        } else {
            "yes"
        };
        assert!(
            line.contains(verdict),
            "README.md: the row of {name} should say {verdict}"
        );
    }
}
