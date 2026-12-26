//! The plugin's check path (STEP text read by the web page's reader, then the mold checks) gives
//! the findings of data/mold/expected.json on every mold test part in its committed SolidCraft
//! export (data/mold/solidcraft/<part>.step, made by tools/mold-parts/make.sh), and the same
//! findings as the CLI's path (the OpenCascade reader's `<part>.brep.json`). A committed export
//! can be older than the SolidCraft that CI installs, so CI also exports every part with that
//! SolidCraft and runs the first test on those files (MOLD_PARTS_STEP_DIR), and runs the same
//! check through SolidCraft headless with the package's test cases
//! (.github/workflows/moldability-plugin.yml).

use machinability::brep::Brep;
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn data(rel: &str) -> String {
    format!("{}/../../data/mold/{rel}", env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(data(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn expected() -> Value {
    serde_json::from_str(&read("expected.json")).expect("expected.json")
}

/// The cases of expected.json: name, part file, dialog values.
fn cases() -> Vec<(String, String, Value)> {
    let e = expected();
    let parts = e["parts"].as_object().expect("parts");
    parts
        .iter()
        .map(|(name, c)| {
            let part = c["part"].as_str().unwrap_or(name).to_string();
            let mut values = json!({});
            if let Some(s) = c["settings"].as_object() {
                for (k, v) in s {
                    values[k] = v.clone();
                }
            }
            (name.clone(), part, values)
        })
        .collect()
}

fn counts(reply: &Value) -> BTreeMap<String, u64> {
    reply["rules"]
        .as_object()
        .expect("rules")
        .iter()
        .map(|(k, v)| (k.clone(), v.as_u64().expect("count")))
        .collect()
}

fn want(name: &str) -> BTreeMap<String, u64> {
    expected()["parts"][name]["rules"]
        .as_object()
        .expect("rules")
        .iter()
        .map(|(k, v)| (k.clone(), v.as_u64().expect("count")))
        .collect()
}

/// The folder of the committed files of `part`: its SolidCraft export, or, for a part whose
/// export is not made yet (AWAITING_OUTPUT of crates/mold/tests/solidcraft.rs), the stand-in of
/// tools/mold-parts/make_parts_plain.py in data/mold/parts.
fn stored(part: &str) -> &'static str {
    if std::path::Path::new(&data(&format!("solidcraft/{part}.step"))).is_file() {
        "solidcraft"
    } else {
        "parts"
    }
}

/// The STEP export of `part`: from MOLD_PARTS_STEP_DIR when it is set (CI's fresh exports),
/// else the committed one.
fn export(part: &str) -> String {
    match std::env::var("MOLD_PARTS_STEP_DIR") {
        Ok(dir) => {
            let path = format!("{dir}/{part}.step");
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
        }
        Err(_) => read(&format!("{}/{part}.step", stored(part))),
    }
}

#[test]
fn every_part_as_solidcraft_exports_it_gives_its_expected_findings() {
    let mut wrong = Vec::new();
    for (name, part, values) in cases() {
        let s = moldability_plugin::options::settings(&values).expect("settings");
        let step = export(&part);
        match moldability_plugin::check(&step, &s, std::slice::from_ref(&part), &[]) {
            Ok(c) => {
                let got = counts(&c.reply);
                if got != want(&name) {
                    wrong.push(format!("{name}: {got:?}, expected {:?}", want(&name)));
                }
                let range = &expected()["parts"][name.as_str()]["nominal_wall"];
                let t = c.reply["nominal_wall"].as_f64().expect("nominal wall");
                let (lo, hi) = (range[0].as_f64().unwrap(), range[1].as_f64().unwrap());
                if !(lo..=hi).contains(&t) {
                    wrong.push(format!("{name}: nominal wall {t}, expected {lo}..{hi}"));
                }
            }
            Err(e) => wrong.push(format!("{name}: {e}")),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_plugin_and_the_cli_find_the_same_on_every_part() {
    for (name, part, values) in cases() {
        let s = moldability_plugin::options::settings(&values).expect("settings");
        let step = read(&format!("{}/{part}.step", stored(&part)));
        let plugin =
            moldability_plugin::check(&step, &s, std::slice::from_ref(&part), &[]).expect("plugin");
        let brep =
            Brep::from_json(&read(&format!("{}/{part}.brep.json", stored(&part)))).expect("brep");
        let cli = mold::check(&part, &brep, &s).expect("cli");
        assert_eq!(
            counts(&plugin.reply),
            moldability_plugin::report::rule_counts(&cli)
                .into_iter()
                .map(|(k, v)| (k, v as u64))
                .collect::<BTreeMap<_, _>>(),
            "{name}"
        );
    }
}

#[test]
fn a_finding_names_and_selects_the_faces_solidcraft_lists() {
    // A `model.faces` reply made from the part itself, as SolidCraft lists a body's faces.
    let step = read("solidcraft/draft.step");
    let brep = machinability_web::step::read(&step).expect("step");
    let faces: Vec<Value> = brep
        .faces
        .iter()
        .enumerate()
        .map(|(i, f)| {
            json!({"index": i, "name": format!("Face{i}"), "surface_type": f.kind,
                   "area": f.area, "centroid": machinability_plugin::faces::centroid(f),
                   "plane_normal": f.normal})
        })
        .collect();
    let bodies = ["Box".to_string()];
    let c = moldability_plugin::check(
        &step,
        &mold::Settings::default(),
        &bodies,
        &[json!({ "faces": faces })],
    )
    .expect("check");
    assert_eq!(c.reply["faces_named"], c.reply["faces"]);
    let first = &c.reply["findings"][0];
    let row = first["row"].as_str().expect("row");
    let names = first["faces"].as_array().expect("faces");
    assert!(
        !names.is_empty()
            && names
                .iter()
                .all(|n| n.as_str().unwrap().starts_with("Face"))
    );
    // The shop report of Export report names the faces as the panel does (CamCraftLabs#574).
    let report = c.report.to_markdown();
    assert!(
        report.starts_with("# Moldability report: Box\n"),
        "{report}"
    );
    let first_face = names[0].as_str().expect("name");
    assert!(
        report.contains(&format!("   - Faces: {first_face}")),
        "{report}"
    );
    let sel = moldability_plugin::select_params(row, &bodies).expect("select");
    let items = sel["items"].as_array().expect("items");
    assert_eq!(
        items.len(),
        names.len().min(moldability_plugin::report::MAX_ROW_FACES)
    );
    assert!(
        items
            .iter()
            .all(|i| i["body"] == "Box" && i["type"] == "face")
    );
}

#[test]
fn a_file_that_is_not_step_is_refused_with_the_readers_reason() {
    let err =
        match moldability_plugin::check("not a step file", &mold::Settings::default(), &[], &[]) {
            Ok(_) => panic!("read"),
            Err(e) => e,
        };
    assert!(!err.is_empty());
}
