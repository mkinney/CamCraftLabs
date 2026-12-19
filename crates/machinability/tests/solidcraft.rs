//! Every test part made again in SolidCraft: the command scripts are in
//! tools/solidcraft-parts/, and their STEP and reader output are stored as
//! data/machinability/solidcraft/<name>.{step,brep.json} (regenerate with make.sh).
//! The stored output runs in every CI, like tests/parts.rs. The end-to-end lane runs
//! SolidCraft headless and the STEP reader over the scripts themselves and over the
//! designs saved from them (tools/solidcraft-parts/designs/<name>.sc, read through
//! reader::load); it runs only when MACHINABILITY_SOLIDCRAFT_TESTS=1 (SolidCraft is a
//! desktop program CI does not have; see docs/machinability.md).

mod common;

use common::data;
use machinability::{Settings, analyze_with_brep, reader};
use std::sync::Mutex;

/// Both env-driven tests below read MACHINABILITY_SOLIDCRAFT; keep them apart.
static ENV: Mutex<()> = Mutex::new(());

/// Test parts whose SolidCraft command script is in tools/solidcraft-parts/ but whose stored
/// SolidCraft output (`make.sh <name>`) is not made yet. A part stays on this list until
/// `make.sh <name>` writes its files, and leaves it in the same change that adds them (the check
/// below fails as soon as the output exists). The three parts of the web research pass
/// (CamCraftLabs#33) were made with make_parts_plain2.py by a job that could not run SolidCraft,
/// and `sheet_bracket` (CamCraftLabs#314) with make_parts_plain4.py the same way.
/// `edge_round` (CamCraftLabs#291) left this list when make.sh made its output from the script.
/// `edge_chamfer` (CamCraftLabs#425) was made with make_parts_plain3.py the same way.
/// `odd_draft_rib` (CamCraftLabs#426) was made with make_parts_plain5.py by a job that could not
/// run SolidCraft, and `cross_holes` (CamCraftLabs#636) with make_parts_cross_holes.py the same way.
const AWAITING_OUTPUT: [&str; 7] = [
    "compound_angle",
    "cross_holes",
    "edge_chamfer",
    "no_clamp",
    "odd_draft_rib",
    "sheet_bracket",
    "thin_plate",
];

fn enabled() -> bool {
    std::env::var("MACHINABILITY_SOLIDCRAFT_TESTS").is_ok_and(|v| v == "1")
}

fn scripts_dir() -> String {
    format!(
        "{}/../../tools/solidcraft-parts",
        env!("CARGO_MANIFEST_DIR")
    )
}

/// What is missing for each test part: its command script (`<scripts>/<name>.json`), and its
/// stored output (`<out>/<name>.{step,brep.json}`) and design (`<scripts>/designs/<name>.sc`)
/// unless the part is in `awaiting`, which must then have none of them yet.
fn missing_solidcraft(
    parts: &[String],
    scripts: &str,
    out: &str,
    awaiting: &[&str],
) -> Vec<String> {
    let is = |p: String| std::path::Path::new(&p).is_file();
    let mut fails = Vec::new();
    for p in parts {
        if !is(format!("{scripts}/{p}.json")) {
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
            for f in made.into_iter().filter(|f| is(f.clone())) {
                fails.push(format!("{p}: {f} exists; take {p} off AWAITING_OUTPUT"));
            }
        } else {
            for f in made.into_iter().filter(|f| !is(f.clone())) {
                fails.push(format!("{p}: no SolidCraft file {f} (run make.sh {p})"));
            }
        }
    }
    fails
}

fn expected_parts() -> Vec<String> {
    let mut names: Vec<String> = common::expected()["parts"]
        .as_object()
        .expect("parts")
        .keys()
        .cloned()
        .collect();
    names.sort();
    names
}

#[test]
fn every_test_part_has_its_solidcraft_files() {
    let fails = missing_solidcraft(
        &expected_parts(),
        &scripts_dir(),
        &data("solidcraft"),
        &AWAITING_OUTPUT,
    );
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

#[test]
fn a_test_part_without_solidcraft_files_fails_the_check() {
    let dir = std::env::temp_dir().join(format!("machinability-sc-{}", std::process::id()));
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
    let fails = missing_solidcraft(&parts, s, o, &[]);
    let awaiting = missing_solidcraft(&parts, s, o, &["a", "b"]);
    std::fs::remove_dir_all(&dir).ok();
    // a is complete; b has only its script; c has nothing.
    assert!(!fails.iter().any(|f| f.starts_with("a:")), "{fails:?}");
    assert_eq!(
        fails.iter().filter(|f| f.starts_with("b:")).count(),
        3,
        "{fails:?}"
    );
    assert_eq!(
        fails.iter().filter(|f| f.starts_with("c:")).count(),
        4,
        "{fails:?}"
    );
    // On the awaiting list, b passes, and a fails because its output now exists.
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
fn solidcraft_parts_give_the_expected_findings() {
    let fails = common::check_dir("brep.json", "solidcraft");
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

#[test]
fn solidcraft_scripts_give_the_expected_findings() {
    if !enabled() {
        eprintln!("skipped: MACHINABILITY_SOLIDCRAFT_TESTS is not 1");
        return;
    }
    let _guard = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let scripts = scripts_dir();
    let exp = common::expected();
    let mut fails: Vec<String> = Vec::new();
    let mut names: Vec<String> = std::fs::read_dir(&scripts)
        .unwrap_or_else(|e| panic!("{scripts}: {e}"))
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|f| f.ends_with(".json"))
        .map(|f| f.trim_end_matches(".json").to_string())
        .collect();
    names.sort();
    assert!(
        names.len() >= 8,
        "the scripts have a clean part and seven problem parts"
    );
    for name in names {
        let want = &exp["parts"][&name];
        let script = std::fs::read(format!("{scripts}/{name}.json")).expect("script");
        let step = reader::solidcraft_to_step(&format!("{name}.json"), &script)
            .unwrap_or_else(|e| panic!("{name}: SolidCraft: {e}"));
        let tmp = std::env::temp_dir().join(format!(
            "machinability-test-{}-{name}.step",
            std::process::id()
        ));
        std::fs::write(&tmp, &step).expect("write the fresh STEP");
        let (fresh, _) = analyze_with_brep(tmp.to_str().expect("utf8"), &Settings::default())
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        if AWAITING_OUTPUT.contains(&name.as_str()) {
            // No stored output to compare with yet: the findings must still be the expected ones.
            fails.extend(common::check_one(&name, tmp.to_str().expect("utf8"), want));
            std::fs::remove_file(&tmp).ok();
            continue;
        }
        let stored = reader::load(&data(&format!("solidcraft/{name}.brep.json"))).expect("stored");
        assert_eq!(fresh.faces.len(), stored.faces.len(), "{name}: faces");
        assert_eq!(fresh.edges.len(), stored.edges.len(), "{name}: edges");
        assert!(
            (fresh.volume - stored.volume).abs() < 1e-3 * stored.volume.max(1.0),
            "{name}: volume {} vs {}",
            fresh.volume,
            stored.volume
        );
        fails.extend(common::check_one(&name, tmp.to_str().expect("utf8"), want));
        std::fs::remove_file(&tmp).ok();
    }
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

#[test]
fn solidcraft_designs_give_the_expected_findings() {
    if !enabled() {
        eprintln!("skipped: MACHINABILITY_SOLIDCRAFT_TESTS is not 1");
        return;
    }
    let _guard = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let designs = format!(
        "{}/../../tools/solidcraft-parts/designs",
        env!("CARGO_MANIFEST_DIR")
    );
    let exp = common::expected();
    let mut fails: Vec<String> = Vec::new();
    let mut names: Vec<String> = std::fs::read_dir(&designs)
        .unwrap_or_else(|e| panic!("{designs}: {e}"))
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|f| f.ends_with(".sc"))
        .map(|f| f.trim_end_matches(".sc").to_string())
        .collect();
    names.sort();
    assert!(
        names.len() >= 8,
        "the designs have a clean part and seven problem parts"
    );
    for name in names {
        let want = &exp["parts"][&name];
        let fresh =
            reader::load(&format!("{designs}/{name}.sc")).unwrap_or_else(|e| panic!("{name}: {e}"));
        let stored = reader::load(&data(&format!("solidcraft/{name}.brep.json"))).expect("stored");
        assert_eq!(fresh.faces.len(), stored.faces.len(), "{name}: faces");
        assert_eq!(fresh.edges.len(), stored.edges.len(), "{name}: edges");
        assert!(
            (fresh.volume - stored.volume).abs() < 1e-3 * stored.volume.max(1.0),
            "{name}: volume {} vs {}",
            fresh.volume,
            stored.volume
        );
        fails.extend(common::check_brep(&name, &fresh, want));
    }
    // The `.solidcraft` extension goes the same way; the designs are stored as `.sc`.
    let clean = std::env::temp_dir().join(format!(
        "machinability-test-{}-design.solidcraft",
        std::process::id()
    ));
    std::fs::copy(format!("{designs}/clean.sc"), &clean).expect("copy the design");
    let fresh = reader::load(clean.to_str().expect("utf8"))
        .unwrap_or_else(|e| panic!("clean.solidcraft: {e}"));
    let stored = reader::load(&data("solidcraft/clean.brep.json")).expect("stored");
    assert_eq!(
        fresh.faces.len(),
        stored.faces.len(),
        "clean.solidcraft: faces"
    );
    assert_eq!(
        fresh.edges.len(),
        stored.edges.len(),
        "clean.solidcraft: edges"
    );
    assert!(
        (fresh.volume - stored.volume).abs() < 1e-3 * stored.volume.max(1.0),
        "clean.solidcraft: volume {} vs {}",
        fresh.volume,
        stored.volume
    );
    fails.extend(common::check_brep(
        "clean.solidcraft",
        &fresh,
        &exp["parts"]["clean"],
    ));
    std::fs::remove_file(&clean).ok();
    assert!(fails.is_empty(), "{}", fails.join("\n"));
}

#[test]
fn a_missing_solidcraft_gives_a_clear_error() {
    let _guard = ENV.lock().unwrap_or_else(|e| e.into_inner());
    let old = std::env::var("MACHINABILITY_SOLIDCRAFT").ok();
    // A command that cannot start, so the error does not depend on the host.
    unsafe {
        std::env::set_var(
            "MACHINABILITY_SOLIDCRAFT",
            "machinability-no-such-solidcraft",
        )
    };
    let path = std::env::temp_dir().join(format!(
        "machinability-test-{}.solidcraft",
        std::process::id()
    ));
    std::fs::write(&path, b"not a design").expect("write the test file");
    let result = reader::load(path.to_str().expect("utf8"));
    match old {
        Some(v) => unsafe { std::env::set_var("MACHINABILITY_SOLIDCRAFT", v) },
        None => unsafe { std::env::remove_var("MACHINABILITY_SOLIDCRAFT") },
    }
    std::fs::remove_file(&path).ok();
    let e = result.expect_err("a command that cannot start must fail");
    assert!(e.contains("cannot start SolidCraft"), "{e}");
    assert!(e.contains("MACHINABILITY_SOLIDCRAFT"), "{e}");
}
