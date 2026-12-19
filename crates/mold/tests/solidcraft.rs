//! The mold test parts as SolidCraft command scripts (tools/mold-parts/<name>.json). Their
//! SolidCraft STEP, reader output and design are stored as data/mold/solidcraft/<name>.{step,
//! brep.json} and tools/mold-parts/designs/<name>.sc by make.sh; until then a part stays on
//! AWAITING_OUTPUT. The end-to-end lane runs SolidCraft headless and the STEP reader over the
//! scripts and checks the expected findings; it runs only when MOLD_SOLIDCRAFT_TESTS=1
//! (SolidCraft is a desktop program that CI does not have; see docs/mold.md).

mod common;

use common::data;
use machinability::reader;
use std::collections::BTreeSet;

/// Parts whose SolidCraft output (`make.sh <name>`) is not made yet. All nine parts of
/// CamCraftLabs#232 are made under SolidCraft 0.58.0 and stored (data/mold/solidcraft/), so
/// the list is empty; it stays for a part whose script lands before its output, and the check
/// below fails as soon as the output exists (the same mechanism as CamCraftLabs#33).
/// `hole_edge` (CamCraftLabs#613) was written where SolidCraft headless could not run.
const AWAITING_OUTPUT: [&str; 1] = ["hole_edge"];

/// The commands the scripts may use: the SolidCraft commands of the research file, section 6.1,
/// and the sketch commands that the machinability scripts use.
const COMMANDS: [&str; 6] = [
    "solid.box",
    "solid.cylinder",
    "solid.extrude",
    "sketch.create",
    "sketch.rectangle.center",
    "sketch.finish",
];

fn enabled() -> bool {
    std::env::var("MOLD_SOLIDCRAFT_TESTS").is_ok_and(|v| v == "1")
}

fn scripts_dir() -> String {
    format!("{}/../../tools/mold-parts", env!("CARGO_MANIFEST_DIR"))
}

/// The part files that expected.json uses (a part may borrow another part's file).
fn files() -> Vec<String> {
    let exp = common::expected();
    let set: BTreeSet<String> = common::names()
        .iter()
        .map(|n| common::file_of(n, &exp["parts"][n]))
        .collect();
    set.into_iter().collect()
}

/// What is missing for each part file: its script, and its SolidCraft output unless the part is
/// in `awaiting`, which must then have none of it yet.
fn missing(parts: &[String], scripts: &str, out: &str, awaiting: &[&str]) -> Vec<String> {
    let is = |p: &str| std::path::Path::new(p).is_file();
    let mut fails = Vec::new();
    for p in parts {
        if !is(&format!("{scripts}/{p}.json")) {
            fails.push(format!(
                "{p}: no SolidCraft command script {scripts}/{p}.json"
            ));
        }
        let made = [
            format!("{out}/{p}.step"),
            format!("{out}/{p}.brep.json"),
            format!("{scripts}/designs/{p}.sc"),
        ];
        if awaiting.contains(&p.as_str()) {
            for f in made.iter().filter(|f| is(f)) {
                fails.push(format!("{p}: {f} exists; take {p} off AWAITING_OUTPUT"));
            }
        } else {
            for f in made.iter().filter(|f| !is(f)) {
                fails.push(format!("{p}: no SolidCraft file {f} (run make.sh {p})"));
            }
        }
    }
    fails
}

#[test]
fn every_test_part_has_its_script_and_its_output_or_awaits_it() {
    let fails = missing(
        &files(),
        &scripts_dir(),
        &data("solidcraft"),
        &AWAITING_OUTPUT,
    );
    assert!(fails.is_empty(), "{}", fails.join("\n"));
    for a in AWAITING_OUTPUT {
        assert!(
            files().contains(&a.to_string()),
            "{a} is on AWAITING_OUTPUT but is no part"
        );
    }
}

#[test]
fn a_part_without_its_files_fails_the_check() {
    let dir = std::env::temp_dir().join(format!("mold-sc-{}", std::process::id()));
    let (scripts, out) = (dir.join("scripts"), dir.join("out"));
    std::fs::create_dir_all(scripts.join("designs")).expect("mkdir");
    std::fs::create_dir_all(&out).expect("mkdir");
    for f in ["a.json", "designs/a.sc", "b.json"] {
        std::fs::write(scripts.join(f), b"{}").expect("write");
    }
    for f in ["a.step", "a.brep.json"] {
        std::fs::write(out.join(f), b"{}").expect("write");
    }
    let parts = ["a", "b", "c"].map(String::from);
    let (s, o) = (scripts.to_str().expect("utf8"), out.to_str().expect("utf8"));
    let plain = missing(&parts, s, o, &[]);
    let awaiting = missing(&parts, s, o, &["a", "b"]);
    std::fs::remove_dir_all(&dir).ok();
    assert!(!plain.iter().any(|f| f.starts_with("a:")), "{plain:?}");
    assert_eq!(
        plain.iter().filter(|f| f.starts_with("b:")).count(),
        3,
        "{plain:?}"
    );
    assert_eq!(
        plain.iter().filter(|f| f.starts_with("c:")).count(),
        4,
        "{plain:?}"
    );
    assert!(
        !awaiting.iter().any(|f| f.starts_with("b:")),
        "{awaiting:?}"
    );
    assert_eq!(
        awaiting.iter().filter(|f| f.contains("take a off")).count(),
        3,
        "{awaiting:?}"
    );
}

#[test]
fn the_scripts_use_only_known_solidcraft_commands() {
    for p in files() {
        let path = format!("{}/{p}.json", scripts_dir());
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let v: serde_json::Value =
            serde_json::from_str(&text).unwrap_or_else(|e| panic!("{path}: {e}"));
        let cmds = v["commands"]
            .as_array()
            .unwrap_or_else(|| panic!("{path}: no commands"));
        assert!(!cmds.is_empty(), "{path}");
        for c in cmds {
            let name = c["command"].as_str().unwrap_or("");
            assert!(COMMANDS.contains(&name), "{path}: command {name}");
            assert!(c["params"].is_object(), "{path}: {name} has no params");
        }
        assert!(
            v["note"]
                .as_str()
                .is_some_and(|n| n.contains("CamCraftLabs#232")),
            "{path}"
        );
    }
}

#[test]
fn stored_solidcraft_output_gives_the_expected_findings() {
    let exp = common::expected();
    let mut fails = Vec::new();
    for name in common::names() {
        let want = &exp["parts"][&name];
        let file = common::file_of(&name, want);
        let path = data(&format!("solidcraft/{file}.brep.json"));
        if AWAITING_OUTPUT.contains(&file.as_str()) {
            continue;
        }
        let b = reader::load(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        fails.extend(common::check_brep(&name, &b, want));
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

#[test]
fn solidcraft_scripts_give_the_expected_findings() {
    if !enabled() {
        eprintln!("skipped: MOLD_SOLIDCRAFT_TESTS is not 1");
        return;
    }
    let exp = common::expected();
    let mut fails = Vec::new();
    for name in common::names() {
        let want = &exp["parts"][&name];
        let file = common::file_of(&name, want);
        let script = std::fs::read(format!("{}/{file}.json", scripts_dir())).expect("script");
        let step = reader::solidcraft_to_step(&format!("{file}.json"), &script)
            .unwrap_or_else(|e| panic!("{name}: SolidCraft: {e}"));
        let tmp =
            std::env::temp_dir().join(format!("mold-test-{}-{name}.step", std::process::id()));
        std::fs::write(&tmp, &step).expect("write the fresh STEP");
        let fresh =
            reader::load(tmp.to_str().expect("utf8")).unwrap_or_else(|e| panic!("{name}: {e}"));
        std::fs::remove_file(&tmp).ok();
        if !AWAITING_OUTPUT.contains(&file.as_str()) {
            let stored =
                reader::load(&data(&format!("solidcraft/{file}.brep.json"))).expect("stored");
            assert_eq!(fresh.faces.len(), stored.faces.len(), "{name}: faces");
            assert!(
                (fresh.volume - stored.volume).abs() < 1e-3 * stored.volume.max(1.0),
                "{name}: volume"
            );
        }
        fails.extend(common::check_brep(&name, &fresh, want));
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

#[test]
fn solidcraft_designs_give_the_expected_findings() {
    if !enabled() {
        eprintln!("skipped: MOLD_SOLIDCRAFT_TESTS is not 1");
        return;
    }
    let exp = common::expected();
    let mut fails = Vec::new();
    for name in common::names() {
        let want = &exp["parts"][&name];
        let file = common::file_of(&name, want);
        if AWAITING_OUTPUT.contains(&file.as_str()) {
            continue;
        }
        let design = format!("{}/designs/{file}.sc", scripts_dir());
        let fresh = reader::load(&design).unwrap_or_else(|e| panic!("{name}: {e}"));
        fails.extend(common::check_brep(&name, &fresh, want));
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

/// The offered `solid.draft` steps run through SolidCraft on the `draft` part: the check offers
/// them for the stored part, the steps go after the part's own commands, and the fresh part
/// then has no MOLD-DRAFT or MOLD-DRAFT-TEXTURE finding left (CamCraftLabs#232: a finding can
/// offer added draft as a `solid.draft` step). Needs SolidCraft headless, like the lanes above.
#[test]
fn the_offered_draft_steps_draft_the_part_past_their_limit() {
    if !enabled() {
        eprintln!("skipped: MOLD_SOLIDCRAFT_TESTS is not 1");
        return;
    }
    let stored = data("solidcraft/draft.step");
    let offered = mold::check_file(&stored, &mold::Settings::default())
        .expect("check the stored draft part")
        .draft_script
        .expect("the draft part offers a draft step");
    let steps = offered["commands"].as_array().expect("commands");
    assert!(!steps.is_empty());
    assert!(steps.iter().all(|s| s["command"] == "solid.draft"));
    let script = std::fs::read(format!("{}/draft.json", scripts_dir())).expect("script");
    let mut v: serde_json::Value =
        serde_json::from_slice(&script).unwrap_or_else(|e| panic!("script: {e}"));
    v["commands"]
        .as_array_mut()
        .expect("commands")
        .extend(steps.iter().cloned());
    v["note"] = serde_json::json!(
        "CamCraftLabs#232: the draft part with the solid.draft steps mold check offers, appended."
    );
    let drafted = reader::solidcraft_to_step(
        "draft-drafted.json",
        &serde_json::to_vec(&v).expect("script json"),
    )
    .expect("SolidCraft on the drafted script");
    let tmp = std::env::temp_dir().join(format!(
        "mold-test-{}-draft-drafted.step",
        std::process::id()
    ));
    std::fs::write(&tmp, &drafted).expect("write the fresh STEP");
    let c = mold::check_file(tmp.to_str().expect("utf8"), &mold::Settings::default())
        .expect("check the drafted part");
    std::fs::remove_file(&tmp).ok();
    let left: Vec<&str> = c
        .report
        .findings
        .iter()
        .map(|f| f.rule_id.as_str())
        .filter(|r| r.starts_with("MOLD-DRAFT"))
        .collect();
    assert!(
        left.is_empty(),
        "the drafted part still has draft findings: {left:?}"
    );
}
