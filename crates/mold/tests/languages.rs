//! A language changes the words of a check and nothing else (CamCraftLabs#1107): each stored test
//! part, in each process, gives the same findings, faces, numbers and verdict as in English.
//! Provenance: our own tests on our own parts (data/mold/parts and data/mold/test-parts).

use machinability::brep::Brep;
use machinability::text::set_language;
use mold::catalog::LANGUAGES;
use mold::settings::process_and_material;
use mold::{Settings, cards, cast};
use serde_json::{Value, json};
use std::path::PathBuf;

fn parts() -> Vec<(String, Brep)> {
    let data = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/mold");
    let mut out = Vec::new();
    for folder in ["parts", "test-parts"] {
        for entry in std::fs::read_dir(data.join(folder)).expect("a folder of parts") {
            let path = entry.expect("a file").path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if let Some(stem) = name.strip_suffix(".brep.json") {
                let text = std::fs::read_to_string(&path).expect("a part");
                out.push((stem.to_string(), Brep::from_json(&text).expect(stem)));
            }
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// The settings that the parts are checked with: each process once, and a texture.
fn settings() -> Vec<Settings> {
    let mut all = vec![Settings {
        texture_depth: Some(0.05),
        ..Settings::default()
    }];
    let metals = cast::CASTING.map(|p| (p, Some(cast::metals(p).expect(p).remove(0))));
    let others = [("injection", None), ("rotational", None), ("rubber", None)];
    for (process, material) in metals.into_iter().chain(others) {
        let (process, material) =
            process_and_material(Some(process), material.as_deref()).expect("a process");
        all.push(Settings {
            process,
            material,
            ..Settings::default()
        });
    }
    all
}

/// The answer without its words: the texts that a catalog gives are left out, by their fields.
fn facts(brep: &Brep, name: &str, s: &Settings) -> (Value, Vec<String>) {
    let c = match mold::check(name, brep, s) {
        Ok(c) => c,
        // A part that a process refuses is refused in each language.
        Err(_) => return (json!("refused"), Vec::new()),
    };
    let (_, groups, of) = cards::cards(brep, &c);
    let findings: Vec<Value> = c
        .report
        .findings
        .iter()
        .map(|f| json!([f.rule_id, f.severity, f.suggestions.len()]))
        .collect();
    let whys = c.report.findings.iter().map(|f| f.why.text.clone());
    let facts = json!({
        "findings": findings,
        "marks": c.marks.iter().map(|m| json!([m.rule_id, m.faces])).collect::<Vec<_>>(),
        "groups": [json!(groups.len()), json!(of)],
        "verdict": json!(c)["rating"]["verdict"],
        "score": json!(c)["rating"]["score"],
        "wall": c.nominal_wall,
        "parting": c.parting,
    });
    (facts, whys.collect())
}

#[test]
fn a_language_changes_no_finding() {
    let (parts, settings) = (parts(), settings());
    assert!(parts.len() >= 90, "{} parts", parts.len());
    assert!(LANGUAGES.len() >= 2, "{LANGUAGES:?}");
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get().min(6));
    let count: usize = std::thread::scope(|scope| {
        let work: Vec<_> = (0..threads)
            .map(|t| {
                let (parts, settings) = (&parts, &settings);
                scope.spawn(move || {
                    let mut count = 0;
                    for (name, brep) in parts.iter().skip(t).step_by(threads) {
                        for s in settings {
                            set_language("en");
                            let (want, english) = facts(brep, name, s);
                            for (tag, _) in LANGUAGES {
                                set_language(tag);
                                let (got, whys) = facts(brep, name, s);
                                assert_eq!(got, want, "{name}, {}, {tag}", s.process);
                                for (own, en) in whys.iter().zip(&english) {
                                    assert_ne!(own, en, "{name}, {}, {tag}: English", s.process);
                                }
                                count += whys.len();
                            }
                        }
                    }
                    count
                })
            })
            .collect();
        work.into_iter().map(|w| w.join().expect("a thread")).sum()
    });
    assert!(count > 500, "only {count} findings compared");
}
