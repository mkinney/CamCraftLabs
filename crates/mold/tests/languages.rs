//! A language changes the words of a check and nothing else (CamCraftLabs#1107): each stored test
//! part gives the same findings, faces, numbers and verdict as in English. A normal run takes each
//! part in two settings and two languages, in turn, so that a new language adds no time; with
//! `MOLD_LANGUAGES=all` it takes each part in each setting and each language (run it in release).
//! Provenance: our own tests on our own parts (data/mold/parts and data/mold/test-parts).

use machinability::brep::Brep;
use machinability::text::with_language;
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

/// What part number `i` is checked with, as (setting, language) by their numbers.
fn turns(i: usize, settings: usize, all: bool) -> Vec<(usize, usize)> {
    let tags = LANGUAGES.len();
    if all {
        return (0..settings)
            .flat_map(|s| (0..tags).map(move |t| (s, t)))
            .collect();
    }
    vec![(0, i % tags), (1 + i % (settings - 1), (i + 1) % tags)]
}

/// The note for molded lettering names the worst severity of the findings that it stands for, in
/// the language of the note.
#[test]
fn the_worst_severity_of_the_lettering_note_is_in_its_language() {
    let brep = parts()
        .into_iter()
        .find_map(|(name, brep)| (name == "boss_dots_low").then_some(brep))
        .expect("boss_dots_low");
    let why = |tag| {
        let check = || mold::check("part", &brep, &Settings::default()).expect("a check");
        let found = with_language(tag, check).report.findings;
        let note = found.into_iter().find(|f| f.rule_id == "MOLD-TEXT");
        note.expect("a MOLD-TEXT note").why.text
    };
    let english = why("en");
    assert!(english.contains(", worst costly: "), "{english}");
    for (tag, _) in LANGUAGES {
        let own = why(tag);
        assert!(!own.contains("costly"), "{tag}: {own}");
    }
}

#[test]
fn a_language_changes_no_finding() {
    let (parts, settings) = (parts(), settings());
    assert!(parts.len() >= 90, "{} parts", parts.len());
    assert!(LANGUAGES.len() >= 2, "{LANGUAGES:?}");
    let all = std::env::var("MOLD_LANGUAGES").is_ok_and(|v| v == "all");
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get().min(6));
    let counts: Vec<[usize; 2]> = std::thread::scope(|scope| {
        let work: Vec<_> = (0..threads)
            .map(|t| {
                let (parts, settings) = (&parts, &settings);
                scope.spawn(move || {
                    let mut counts = vec![[0, 0]; LANGUAGES.len()];
                    for (i, (name, brep)) in parts.iter().enumerate().skip(t).step_by(threads) {
                        let mut english = (usize::MAX, (Value::Null, Vec::new()));
                        for (n, language) in turns(i, settings.len(), all) {
                            let (s, (tag, _)) = (&settings[n], LANGUAGES[language]);
                            if english.0 != n {
                                english = (n, facts(brep, name, s));
                            }
                            let (want, whys_en) = &english.1;
                            let (got, whys) = with_language(tag, || facts(brep, name, s));
                            assert_eq!(&got, want, "{name}, {}, {tag}", s.process);
                            for (own, en) in whys.iter().zip(whys_en) {
                                assert_ne!(own, en, "{name}, {}, {tag}: English", s.process);
                            }
                            counts[language][0] += 1;
                            counts[language][1] += whys.len();
                        }
                    }
                    counts
                })
            })
            .collect();
        work.into_iter()
            .map(|w| w.join().expect("a thread"))
            .reduce(|a, b| {
                let add = |(x, y): (&[usize; 2], &[usize; 2])| [x[0] + y[0], x[1] + y[1]];
                a.iter().zip(&b).map(add).collect()
            })
            .expect("a thread")
    });
    for ((tag, _), [checks, findings]) in LANGUAGES.iter().zip(&counts) {
        println!("{tag}: {checks} checks, {findings} findings");
        // The parts are shared among the languages, so each new language leaves fewer for the others.
        assert!(*findings >= 25, "{tag}: only {findings} findings compared");
    }
}
