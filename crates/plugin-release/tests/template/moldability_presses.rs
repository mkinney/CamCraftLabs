//! The list of injection presses in the moldability plugin's README (CamCraftLabs#1672): each press of
//! data/mold/machines with the numbers of its record. The list is made by
//! crates/moldability-web/presses.py; this test reads the data by itself. Original test.

use super::{AT, read, read_root};
use serde_json::Value;

/// The number and unit that the README shows first for `v`, or `None` for a value in words only.
fn amount(v: &Value) -> Option<String> {
    let sign = match v["unit"].as_str()? {
        "in3" => "in³",
        "cm3" => "cm³",
        unit => unit,
    };
    Some(format!("{} {sign}", v["max"].as_f64()?))
}

/// The value `key` of a record when a checked source gives it.
fn given<'a>(values: &'a Value, key: &str) -> Option<&'a Value> {
    values
        .get(key)
        .filter(|v| v["checked"] == true && v.get("open").is_none())
}

#[test]
fn the_readme_lists_every_press_with_the_numbers_of_the_data() {
    AT.with(|a| a.set(1));
    let readme = read("repo/README.md");
    assert!(readme.contains("\n## Injection presses it knows\n"));
    let list = readme
        .split_once("<!-- presses: made by crates/moldability-web/presses.py readme -->\n")
        .and_then(|(_, rest)| rest.split_once("<!-- /presses -->"))
        .expect("the marks of the list")
        .0;
    let rows: Vec<Vec<&str>> = list
        .lines()
        .skip(2)
        .map(|l| l.trim_matches('|').split('|').map(str::trim).collect())
        .collect();
    let mut files = Vec::new();
    super::files(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/mold/machines"),
        "",
        &mut files,
    );
    assert!(!files.is_empty());
    assert_eq!(rows.len(), files.len(), "one row for each press");
    for file in files {
        let text = read_root(&format!("data/mold/machines/{file}"));
        let press: Value = serde_json::from_str(&text).expect("json");
        let name = press["name"].as_str().expect("name");
        let row = rows
            .iter()
            .find(|r| r[0] == name)
            .unwrap_or_else(|| panic!("{name} is not in the README"));
        assert_eq!(row.len(), 6, "{name}");
        let values = &press["values"];
        for (key, cell) in [("shot", row[1]), ("clamp", row[2])] {
            match given(values, key) {
                None => assert_eq!(cell, "not known", "{name} {key}"),
                Some(v) => {
                    if let Some(want) = amount(v) {
                        assert!(cell.starts_with(&want), "{name} {key}: {want} in {cell}");
                    }
                }
            }
        }
        // The condition of a clamp force stays beside it.
        if let Some(text) = given(values, "clamp").and_then(|v| v["text"].as_str()) {
            assert!(row[2].ends_with(text), "{name}: {}", row[2]);
        }
        let mut sized = false;
        for key in [
            "mold_box_a",
            "mold_box_b",
            "mold_box_c",
            "mold_plan_a",
            "mold_plan_b",
            "mold_stack",
        ] {
            if let Some(v) = given(values, key) {
                let max = v["max"].as_f64().expect("a size").to_string();
                let own = row[3].split('(').next().unwrap_or_default();
                let all = if key == "mold_stack" { row[3] } else { own };
                assert!(
                    all.split(' ').any(|w| w == max),
                    "{name} {key}: {max} in {}",
                    row[3]
                );
                sized = true;
            }
        }
        if !sized && given(values, "mold_height").is_none() {
            assert_eq!(row[3], "not known", "{name}");
        }
    }
}
