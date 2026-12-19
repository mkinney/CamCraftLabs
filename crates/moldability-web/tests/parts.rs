//! Every case of data/mold/expected.json through the page's own code: from the STEP file, and from
//! an STL file made of the same part, both in the binary and the text form.

use machinability::brep::Brep;
use moldability_web::{check_json, choices_json, report, stl};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::PathBuf;

fn data(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/mold")
        .join(name)
}

/// (case, part file stem, options of the page, entry of expected.json)
fn cases() -> Vec<(String, String, Value, Value)> {
    let text = std::fs::read_to_string(data("expected.json")).expect("expected.json");
    let all: Value = serde_json::from_str(&text).expect("json");
    let parts = all["parts"].as_object().expect("parts");
    assert_eq!(parts.len(), 19);
    parts
        .iter()
        .map(|(name, want)| {
            let part = want["part"].as_str().unwrap_or(name).to_string();
            let options = want.get("settings").cloned().unwrap_or(json!({}));
            (name.clone(), part, options, want.clone())
        })
        .collect()
}

fn run(file: &str, bytes: &[u8], options: &Value) -> Value {
    let out: Value =
        serde_json::from_str(&check_json(file, bytes, &options.to_string())).expect("answer");
    assert_eq!(out["ok"], true, "{file}: {}", out["error"]);
    out
}

fn counts(out: &Value) -> BTreeMap<String, u64> {
    let mut n = BTreeMap::new();
    for f in out["check"]["report"]["findings"]
        .as_array()
        .expect("findings")
    {
        *n.entry(f["rule_id"].as_str().expect("rule").to_string())
            .or_default() += 1;
    }
    n
}

fn expect(name: &str, out: &Value, want: &Value) {
    let rules: BTreeMap<String, u64> =
        serde_json::from_value(want["rules"].clone()).expect("rules");
    let what: Vec<&Value> = out["check"]["report"]["findings"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|f| &f["what"])
        .collect();
    assert_eq!(counts(out), rules, "{name}: {what:#?}");
    let wall = out["check"]["nominal_wall"].as_f64().expect("wall");
    let r = &want["nominal_wall"];
    assert!(
        r[0].as_f64().expect("lo") <= wall && wall <= r[1].as_f64().expect("hi"),
        "{name}: nominal wall {wall}"
    );
}

#[test]
fn every_case_gives_its_expected_findings_from_step() {
    for (name, part, options, want) in cases() {
        let bytes = std::fs::read(data(&format!("parts/{part}.step"))).expect("step");
        let out = run(&format!("{part}.step"), &bytes, &options);
        expect(&name, &out, &want);
        // One card with a sketch for each finding; the first of a problem has the close-up.
        let cards = out["cards"].as_array().expect("cards");
        let marks = out["check"]["marks"].as_array().expect("marks");
        assert_eq!(cards.len(), marks.len(), "{name}");
        for (i, (c, m)) in cards.iter().zip(marks).enumerate() {
            let sketch = c["sketch"].as_str().expect("sketch");
            assert!(
                sketch.starts_with("<svg"),
                "{name}: {} has no sketch",
                m["rule_id"]
            );
            let first = marks.iter().position(|x| x["group"] == m["group"]) == Some(i);
            let close = c["closeup"].as_str().expect("closeup");
            assert_eq!(close.starts_with("<svg"), first, "{name}: close-up {i}");
            assert!(
                !c["sources"].as_array().expect("sources").is_empty(),
                "{name}"
            );
        }
        for m in marks {
            for f in m["faces"].as_array().expect("faces") {
                let id = f.as_u64().expect("id") as usize;
                assert_eq!(out["faces"][id]["id"], *f, "{name}");
            }
        }
    }
}

/// The triangles of a part as an STL file.
fn to_stl(b: &Brep, binary: bool) -> Vec<u8> {
    let tris: Vec<[[f64; 3]; 3]> = b
        .faces
        .iter()
        .flat_map(|f| f.triangles.iter().map(|t| t.map(|i| f.vertices[i])))
        .collect();
    if !binary {
        let mut s = String::from("solid part\n");
        for t in &tris {
            s.push_str("facet normal 0 0 0\nouter loop\n");
            for v in t {
                s.push_str(&format!("vertex {:.6e} {:.6e} {:.6e}\n", v[0], v[1], v[2]));
            }
            s.push_str("endloop\nendfacet\n");
        }
        return (s + "endsolid part\n").into_bytes();
    }
    let mut out = vec![0u8; 80];
    out.extend((tris.len() as u32).to_le_bytes());
    for t in &tris {
        out.extend([0u8; 12]);
        for x in t.iter().flatten() {
            out.extend((*x as f32).to_le_bytes());
        }
        out.extend([0u8; 2]);
    }
    out
}

#[test]
fn every_case_gives_the_same_findings_from_stl() {
    for (name, part, options, want) in cases() {
        let step = std::fs::read(data(&format!("parts/{part}.step"))).expect("step");
        let (brep, _) = report::read("x.step", &step, 1.0).expect("part");
        for binary in [true, false] {
            let file = to_stl(&brep, binary);
            let read = stl::read(&file, 1.0).expect("stl");
            assert!(
                (read.volume / brep.volume - 1.0).abs() < 1e-3,
                "{name}: volume"
            );
            let planes = |b: &Brep| b.faces.iter().filter(|f| f.kind == "plane").count();
            assert_eq!(planes(&read), planes(&brep), "{name}: flat faces");
            expect(&name, &run(&format!("{part}.STL"), &file, &options), &want);
        }
    }
}

#[test]
fn choices_name_the_materials_that_each_process_takes() {
    let c: Value = serde_json::from_str(&choices_json()).expect("choices");
    assert_eq!(c["ok"], true);
    let list = c["processes"].as_array().expect("processes");
    let ids: Vec<&str> = list.iter().filter_map(|p| p["id"].as_str()).collect();
    assert_eq!(
        ids,
        [
            "injection",
            "gravity-permanent",
            "zamak-gravity",
            "gravity-sand",
            "gravity-plaster",
            "rotational",
            "rubber"
        ]
    );
    let roto: Vec<&str> = list[5]["materials"]
        .as_array()
        .expect("materials")
        .iter()
        .filter_map(|m| m["id"].as_str())
        .collect();
    assert_eq!(roto, ["hdpe", "ldpe"]);
    // The page names what a rotational check looks for (CamCraftLabs#618).
    let clean_step = std::fs::read(data("parts/clean.step")).expect("clean");
    let out = run(
        "clean.step",
        &clean_step,
        &json!({ "process": "rotational", "material": "ldpe" }),
    );
    assert_eq!(out["check"]["process"], "rotational");
    let checks = out["check"]["checks"].as_array().expect("checks");
    assert!(
        checks
            .iter()
            .any(|c| c == "Corner too tight for the powder"),
        "{checks:?}"
    );
    let clean = std::fs::read(data("parts/clean.step")).expect("clean");
    for p in list {
        for m in p["materials"].as_array().expect("materials") {
            assert!(m["name"].as_str().is_some_and(|n| !n.is_empty()));
            run(
                "clean.step",
                &clean,
                &json!({ "process": p["id"], "material": m["id"] }),
            );
        }
    }
}

#[test]
fn bad_input_is_an_error_answer() {
    let clean = std::fs::read(data("parts/clean.step")).expect("clean");
    let bad = [
        json!({ "process": "lathe" }),
        json!({ "material": "gold" }),
        json!({ "process": "gravity-sand" }),
        json!({ "process": "gravity-sand", "material": "pp" }),
        json!({ "pull": "0,0,0" }),
        json!({ "texture_depth": -1 }),
        json!({ "stl_unit": "yard" }),
        json!({ "colour": "red" }),
    ];
    for options in bad {
        let out: Value =
            serde_json::from_str(&check_json("clean.step", &clean, &options.to_string()))
                .expect("answer");
        assert_eq!(out["ok"], false, "{options}");
        assert!(out["error"].as_str().is_some_and(|e| !e.is_empty()));
    }
    for (name, file) in [
        ("x.step", &b"solid"[..]),
        ("x.stl", b"ISO-10303-21;"),
        ("x.stl", b"\xff"),
    ] {
        assert!(
            check_json(name, file, "").contains(r#""ok":false"#),
            "{name}"
        );
    }
}
