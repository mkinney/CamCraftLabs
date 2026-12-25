//! The page in another language (CamCraftLabs#1106): every test part gives in every language the
//! same rating as in English, with three groups of settings in turn. The same findings in the same order, the same score, setups, marks, fixes and
//! pictures; only words differ, and each keeps its numbers, units and codes.
//! Provenance: our own tests.

#[path = "../../findings/tests/translation_check/mod.rs"]
mod translation_check;

use machinability::text::CATALOGS;
use machinability_web::{analyze_json, fix_json};
use serde_json::{Value, json};
use std::path::Path;
use translation_check::errors;

/// Every STEP file of the test parts, as (name, text).
fn parts() -> Vec<(String, String)> {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/machinability");
    let mut out = Vec::new();
    for folder in ["parts", "solidcraft", "fixed", "fixes", "other-ways"] {
        for entry in std::fs::read_dir(data.join(folder)).expect(folder) {
            let path = entry.expect("entry").path();
            if path.extension().is_some_and(|e| e == "step") {
                let name = path.file_name().expect("name").to_string_lossy();
                let text = std::fs::read_to_string(&path).expect("STEP");
                out.push((format!("{folder}/{name}"), text));
            }
        }
    }
    out.sort();
    assert!(out.len() > 40, "{} parts", out.len());
    out
}

/// Settings that reach most of the texts: the defaults, a hardened steel part with threads, and
/// a plastic one on a small machine.
fn settings() -> [Value; 3] {
    [
        json!({}),
        json!({ "directions": "6", "material": "steel-4140", "coolant": "none", "finish": "0.4",
                "hardened": true, "threads": ["M6:12"], "travel": [60, 60, 60],
                "stock": [50, 50, 50] }),
        json!({ "directions": "4axis-b-reclamp", "material": "acetal", "coolant": "mist",
                "finish": "0.8", "tool_min_radius": 1.0, "travel": [400, 400, 400],
                "workholding_height": 80, "tool_length": 90 }),
    ]
}

fn in_language(tag: &str, options: &Value) -> Value {
    let mut options = options.clone();
    options["language"] = json!(tag);
    options
}

/// Compares two answers place by place. Everything but a text must be equal; a text may differ,
/// but not in its numbers and codes. Counts the texts that differ.
fn compare(at: &str, en: &Value, other: &Value, found: &mut Vec<String>, words: &mut usize) {
    match (en, other) {
        (Value::Object(a), Value::Object(b)) if a.keys().eq(b.keys()) => {
            for (key, value) in a {
                compare(&format!("{at}.{key}"), value, &b[key], found, words);
            }
        }
        (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                compare(&format!("{at}[{i}]"), x, y, found, words);
            }
        }
        (Value::String(a), Value::String(b)) if a != b => {
            *words += 1;
            // A picture holds its texts inside markup.
            if !a.contains("<svg") {
                let wrong = errors(a, b);
                found.extend(wrong.iter().map(|e| format!("{at}: {e}\n  {a}\n  {b}")));
            }
        }
        _ if en == other => {}
        _ => found.push(format!("{at}: {en} in English, {other} here")),
    }
}

fn tags() -> Vec<&'static str> {
    CATALOGS.others.iter().map(|(tag, _)| *tag).collect()
}

/// Rates every part with one group of the settings, in the languages whose turn it is: each part
/// is rated in each language in one of the three tests that call this.
fn check(group: usize) {
    let all = settings();
    let settings = &all[group];
    let (mut found, mut words, mut findings) = (Vec::new(), 0, 0);
    let read = |s: String| serde_json::from_str::<Value>(&s).expect("json");
    for (at, (name, step)) in parts().into_iter().enumerate() {
        let turn = |(i, tag)| ((at + i) % all.len() == group).then_some(tag);
        let now: Vec<&str> = tags().into_iter().enumerate().filter_map(turn).collect();
        if now.is_empty() {
            continue;
        }
        let en = read(analyze_json(&name, &step, &settings.to_string()));
        assert_eq!(en["ok"], true, "{name}: {}", en["error"]);
        let list = en["analysis"]["report"]["findings"].as_array();
        let list = list.expect("findings");
        findings += list.len();
        for tag in now {
            let options = in_language(tag, settings).to_string();
            let other = read(analyze_json(&name, &step, &options));
            compare(
                &format!("{tag} {name}"),
                &en,
                &other,
                &mut found,
                &mut words,
            );
            // No finding keeps its English explanation.
            for (i, f) in list.iter().enumerate() {
                let same = &other["analysis"]["report"]["findings"][i]["why"]["text"];
                assert_ne!(&f["why"]["text"], same, "{tag} {name}: finding {i}");
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
    assert!(findings > 40 && words > 500, "{findings}, {words}");
}

#[test]
fn a_part_is_rated_the_same_in_every_language_with_the_default_settings() {
    check(0);
}

#[test]
fn a_hardened_steel_part_is_rated_the_same_in_every_language() {
    check(1);
}

#[test]
fn a_plastic_part_on_a_rotary_axis_is_rated_the_same_in_every_language() {
    check(2);
}

#[test]
fn a_fix_gives_the_same_part_in_every_language() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/machinability/parts");
    let step = std::fs::read_to_string(data.join("sharp_corner.step")).expect("STEP");
    let fix = |options: Value| -> Value {
        let request = json!({ "rule": "MACH-SHARP-CORNER", "options": options });
        serde_json::from_str(&fix_json("sharp_corner.step", &step, &request.to_string()))
            .expect("json")
    };
    let en = fix(json!({}));
    assert_eq!(en["ok"], true, "{}", en["error"]);
    for tag in tags() {
        let (mut found, mut words) = (Vec::new(), 0);
        let other = fix(in_language(tag, &json!({})));
        compare(tag, &en, &other, &mut found, &mut words);
        assert!(found.is_empty(), "{}", found.join("\n"));
        assert!(words > 0, "{tag}: every text is English");
    }
}

/// The page offers English and every language that has a catalog, by its own name.
#[test]
fn the_page_offers_every_language() {
    let html = include_str!("../web/index.html");
    let (_, list) = html
        .split_once("<select id=\"language\"")
        .expect("a language list");
    let (list, _) = list.split_once("</select>").expect("</select>");
    let mut offered: Vec<String> = list
        .split("<option value=\"")
        .skip(1)
        .filter_map(|o| o.split_once('"'))
        .map(|(tag, _)| tag.to_ascii_lowercase())
        .collect();
    offered.sort();
    let mut want: Vec<String> = tags().iter().map(|t| t.to_string()).collect();
    want.push("en".into());
    want.sort();
    assert_eq!(offered, want);
}
