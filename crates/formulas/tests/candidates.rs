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
/// formulas.jsonl, `refs` the ids of refs.jsonl.
fn problems(c: &Value, taken: &HashSet<String>, refs: &HashSet<String>) -> Vec<String> {
    let mut out = Vec::new();
    let id = s(c, "id");
    let slug = !id.is_empty()
        && id
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-');
    if !slug {
        out.push(format!("id {id:?}: lower-case letters, digits and '-'"));
    }
    if formulas::IMPLEMENTED.contains(&id) || taken.contains(id) {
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

#[test]
fn candidates_file_is_valid() {
    let taken = ids_of("data/formulas/formulas.jsonl");
    let refs = ids_of("data/refs/refs.jsonl");
    let mut seen = HashSet::new();
    for (i, line) in read("data/formulas/candidates.jsonl")
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
    {
        let c: Value = serde_json::from_str(line)
            .unwrap_or_else(|e| panic!("candidates.jsonl:{}: {e}", i + 1));
        assert!(
            seen.insert(s(&c, "id").to_string()),
            "duplicate id {}",
            s(&c, "id")
        );
        let p = problems(&c, &taken, &refs);
        assert!(p.is_empty(), "candidates.jsonl:{}: {p:?}", i + 1);
    }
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
    assert_eq!(problems(&good(), &taken, &refs), Vec::<String>::new());

    let mut open = good();
    open["source"] = json!({"ref": "demo2026", "pdf_page": "3", "open_access": true});
    assert_eq!(problems(&open, &taken, &refs), Vec::<String>::new());

    let faults: [(&str, Value, &str); 9] = [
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
        let p = problems(&c, &taken, &refs);
        assert!(p.iter().any(|m| m.contains(why)), "{field}: {p:?}");
    }
}
