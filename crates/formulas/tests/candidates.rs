//! Checks data/formulas/candidates.jsonl: formula records with a source and a page that
//! `crates/formulas` does not implement yet. Each has the fields of formulas.jsonl, a pdf page,
//! a source rule like formulas.jsonl, an id that is neither implemented nor published, and no
//! `draft` block (a person checked it against its page and removed the block).
//! Provenance: the decision in docs/decisions/134-formula-extract.md (CamCraftLabs#185).

use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::PathBuf;

fn read(rel: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn ids_of(rel: &str) -> HashSet<String> {
    read(rel)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|v| v.get("id").and_then(Value::as_str).map(str::to_string))
        .collect()
}

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

/// What is wrong with one candidate record; empty when it is fine. `taken` holds the ids of
/// formulas.jsonl, `refs` the ids of refs.jsonl. With `new_id` false (a recorded run, kept as
/// evidence, CamCraftLabs#187), an id that is implemented or published is no problem.
fn problems(
    c: &Value,
    taken: &HashSet<String>,
    refs: &HashSet<String>,
    new_id: bool,
) -> Vec<String> {
    let mut out = Vec::new();
    let id = s(c, "id");
    let slug = !id.is_empty()
        && id
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-');
    if !slug {
        out.push(format!("id {id:?}: lower-case letters, digits and '-'"));
    }
    if new_id && (formulas::IMPLEMENTED.contains(&id) || taken.contains(id)) {
        out.push(format!(
            "{id}: implemented or published; the record belongs in formulas.jsonl"
        ));
    }
    for field in ["name", "relation", "valid"] {
        if s(c, field).is_empty() {
            out.push(format!("{id}: {field}"));
        }
    }
    if !c.get("properties").is_some_and(Value::is_array)
        || !c.get("camcraft").is_some_and(Value::is_array)
    {
        out.push(format!("{id}: properties and camcraft are lists"));
    }
    let vars = c.get("variables").and_then(Value::as_array);
    let units_ok = vars.is_some_and(|vs| {
        !vs.is_empty()
            && vs.iter().all(|v| {
                ["sym", "meaning", "unit"]
                    .iter()
                    .all(|k| !s(v, k).is_empty())
            })
    });
    if !units_ok {
        out.push(format!("{id}: variables need sym, meaning and unit"));
    }
    if c.get("draft").is_some() {
        out.push(format!(
            "{id}: still a draft; check it against its page, then remove the draft block"
        ));
    }
    // formulas-extract verify writes this block (CamCraftLabs#186); a hand-written record has none.
    if let Some(chk) = c.get("checked") {
        let verified = s(chk, "verified");
        if !(verified == "yes" || verified == "fixed") || s(chk, "verifier").is_empty() {
            out.push(format!(
                "{id}: checked needs a verifier and verified yes or fixed"
            ));
        }
    }
    let src = c.get("source").cloned().unwrap_or(Value::Null);
    if s(&src, "pdf_page").is_empty() {
        out.push(format!("{id}: source.pdf_page"));
    }
    match src.get("open_access").and_then(Value::as_bool) {
        Some(true) if !refs.contains(s(&src, "ref")) => {
            out.push(format!("{id}: ref not in refs.jsonl"))
        }
        Some(true) => {}
        Some(false) => {
            if !src.get("ref").is_some_and(Value::is_null)
                || s(&src, "citation").is_empty()
                || !s(&src, "note").contains("not open access")
            {
                out.push(format!(
                    "{id}: a closed source has ref null, a citation and the not-open-access note"
                ));
            }
        }
        None => out.push(format!("{id}: open_access must be set")),
    }
    out
}

/// Every record of a candidates-form JSONL text passes `problems`; returns how many there were.
fn check_candidates(name: &str, text: &str) -> usize {
    check_records(name, text, true)
}

fn check_records(name: &str, text: &str, new_id: bool) -> usize {
    let taken = ids_of("data/formulas/formulas.jsonl");
    let refs = ids_of("data/refs/refs.jsonl");
    let mut seen = HashSet::new();
    for (i, line) in text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
    {
        let c: Value =
            serde_json::from_str(line).unwrap_or_else(|e| panic!("{name}:{}: {e}", i + 1));
        assert!(
            seen.insert(s(&c, "id").to_string()),
            "{name}: duplicate id {}",
            s(&c, "id")
        );
        let p = problems(&c, &taken, &refs, new_id);
        assert!(p.is_empty(), "{name}:{}: {p:?}", i + 1);
    }
    seen.len()
}

#[test]
fn candidates_file_is_valid() {
    check_candidates("candidates.jsonl", &read("data/formulas/candidates.jsonl"));
}

/// CamCraftLabs#186 done-means 3: the records that passed formulas-extract verify and audit load
/// in this candidates test. tools/formulas-extract/tests/test_verify.py (TestPipeline) shows that
/// extract -> verify -> audit writes this golden file byte for byte.
#[test]
fn verified_and_audited_records_are_candidates() {
    let n = check_candidates(
        "demo-book.candidates.jsonl",
        &read("tools/formulas-extract/tests/golden/demo-book.candidates.jsonl"),
    );
    assert_eq!(n, 2, "the golden pipeline output holds both demo records");
}

/// With FORMULAS_EXTRACT_E2E_FILE set (the CI end-to-end step), the file that a live CLI run
/// wrote (tools/formulas-extract/tests/e2e_to_candidates.py) is checked too.
#[test]
fn e2e_cli_output_is_a_candidate_file() {
    let Ok(path) = std::env::var("FORMULAS_EXTRACT_E2E_FILE") else {
        eprintln!("FORMULAS_EXTRACT_E2E_FILE not set: the live end-to-end check runs in CI");
        return;
    };
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    assert!(
        check_candidates(&path, &text) > 0,
        "the end-to-end run wrote no records"
    );
}

fn good() -> Value {
    json!({"id": "chord-gap", "name": "Gap between arc and chord", "relation": "e = r*(1 - cos(t/2))",
        "variables": [{"sym": "e", "meaning": "gap", "unit": "mm"}, {"sym": "r", "meaning": "radius", "unit": "mm"},
                      {"sym": "t", "meaning": "angle", "unit": "rad"}],
        "valid": "r > 0", "properties": [],
        "source": {"ref": null, "citation": "Demo, A., Demo Book", "pdf_page": "1", "open_access": false,
                   "note": "not open access; citation only"},
        "camcraft": []})
}

#[test]
fn problems_accepts_a_checked_record_and_refuses_each_fault() {
    let taken: HashSet<String> = ["published-one".to_string()].into();
    let refs: HashSet<String> = ["demo2026".to_string()].into();
    assert_eq!(problems(&good(), &taken, &refs, true), Vec::<String>::new());

    let mut open = good();
    open["source"] = json!({"ref": "demo2026", "pdf_page": "3", "open_access": true});
    assert_eq!(problems(&open, &taken, &refs, true), Vec::<String>::new());

    let mut checked = good();
    checked["checked"] = json!({"extractor": "a@one", "verifier": "b@two", "verified": "fixed"});
    assert_eq!(
        problems(&checked, &taken, &refs, true),
        Vec::<String>::new()
    );

    let faults: [(&str, Value, &str); 11] = [
        ("id", json!("scallop-ball-flat"), "implemented or published"),
        ("id", json!("published-one"), "implemented or published"),
        ("id", json!("Bad Id"), "lower-case"),
        ("relation", json!(""), "relation"),
        (
            "variables",
            json!([{"sym": "e", "meaning": "gap"}]),
            "sym, meaning and unit",
        ),
        ("draft", json!({"verified": "no"}), "still a draft"),
        (
            "checked",
            json!({"verifier": "b@two", "verified": "no"}),
            "checked needs",
        ),
        ("checked", json!({"verified": "yes"}), "checked needs"),
        (
            "source",
            json!({"ref": null, "citation": "x", "open_access": false, "note": "not open access"}),
            "pdf_page",
        ),
        (
            "source",
            json!({"ref": "nowhere", "pdf_page": "1", "open_access": true}),
            "ref not in refs",
        ),
        (
            "source",
            json!({"ref": null, "pdf_page": "1", "open_access": false}),
            "closed source",
        ),
    ];
    for (field, value, why) in faults {
        let mut c = good();
        c[field] = value;
        let p = problems(&c, &taken, &refs, true);
        assert!(p.iter().any(|m| m.contains(why)), "{field}: {p:?}");
    }
}

#[test]
fn a_recorded_run_may_hold_a_published_id_but_no_other_fault() {
    let taken: HashSet<String> = ["published-one".to_string()].into();
    let refs: HashSet<String> = HashSet::new();
    for id in ["scallop-ball-flat", "published-one"] {
        let mut c = good();
        c["id"] = json!(id);
        assert_eq!(problems(&c, &taken, &refs, false), Vec::<String>::new());
        assert!(!problems(&c, &taken, &refs, true).is_empty());
    }
    let mut draft = good();
    draft["draft"] = json!({"verified": "no"});
    assert!(!problems(&draft, &taken, &refs, false).is_empty());
}

/// CamCraftLabs#187: the records of each recorded run on a real document
/// (tools/formulas-extract/tests/golden/runs/<name>.candidates.jsonl, written by
/// `formulas-extract record`) load here too. They are evidence of the run, so their ids may be
/// published already. A missing or empty runs folder fails the test: CI must always check a
/// committed run (the review of PR #217 left this open for the run that lands now).
#[test]
fn recorded_runs_are_candidate_records() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("tools/formulas-extract/tests/golden/runs");
    let entries = std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    let mut checked = 0;
    for entry in entries {
        let path = entry
            .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
            .path();
        let name = path.display().to_string();
        if !name.ends_with(".candidates.jsonl") {
            continue;
        }
        checked += 1;
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(check_records(&name, &text, false) > 0, "{name}: no records");
    }
    assert!(checked > 0, "no recorded runs under {}", dir.display());
}
