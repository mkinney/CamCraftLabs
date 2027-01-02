//! The manifest: the id, name and release repository of CamCraftLabs#371, every entry named and
//! covered by a package test case, the commands the code calls, the panel, and the limits
//! SolidCraft's installer takes.

use moldability_plugin::manifest::{
    self, COMMANDS, ENTRIES, ID, MIN_HOST_VERSION, NAME, UPDATES_REPO, description, manifest,
};
use serde_json::Value;
use std::collections::BTreeSet;

fn crate_file(rel: &str) -> String {
    let p = format!("{}/{rel}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{p}: {e}"))
}

fn m() -> Value {
    manifest(env!("CARGO_PKG_VERSION")).expect("manifest")
}

#[test]
fn the_plugin_is_moldability_released_from_its_own_repository() {
    let m = m();
    assert_eq!(m["id"], "moldability");
    assert_eq!(ID, "moldability");
    assert_eq!(m["name"], "Moldability");
    assert_eq!(NAME, "Moldability");
    assert_eq!(m["updates"]["github"], "mkinney/solidcraft-moldability");
    assert_eq!(UPDATES_REPO, "mkinney/solidcraft-moldability");
    assert_eq!(m["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(m["runtime"]["module"], "moldability.wasm");
    // The first release was v0.1.0 (CamCraftLabs#371), then v0.1.1; v0.2.0 is
    // CamCraftLabs#659, v0.3.0 CamCraftLabs#708, v0.3.1 CamCraftLabs#887, v0.3.2 CamCraftLabs#927, v0.3.3
    // CamCraftLabs#956, v0.3.4 CamCraftLabs#1015, v0.3.5 CamCraftLabs#1065, v0.3.6 CamCraftLabs#1072,
    // v0.3.7 CamCraftLabs#1162, v0.3.8 CamCraftLabs#1224, v0.3.9 CamCraftLabs#1303, v0.3.10
    // CamCraftLabs#1374, v0.4.0 CamCraftLabs#1593 and v0.4.1 CamCraftLabs#1667. The tag must be the
    // manifest's version.
    assert_eq!(env!("CARGO_PKG_VERSION"), "0.4.1");
    // plugin-release refuses a min_host_version below 0.49.0.
    let v: Vec<u32> = MIN_HOST_VERSION
        .split('.')
        .map(|x| x.parse().unwrap())
        .collect();
    assert!(v >= vec![0, 49, 0]);
}

#[test]
fn the_summary_fits_the_install_dialog() {
    // SolidCraft 0.60.2 takes at most 240 printable characters on one line.
    assert!(
        description().chars().count() <= 240,
        "{}",
        description().len()
    );
    assert!(!description().contains('\n'));
    assert!(description().contains("no network"));
    assert!(description().contains("make the mold"));
}

#[test]
fn every_entry_is_named_and_has_a_package_test_case() {
    let m = m();
    let entries = m["runtime"]["entries"].as_array().expect("entries");
    let names: Vec<&str> = entries
        .iter()
        .map(|e| e["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ENTRIES.map(|(n, _, _)| n));
    for e in entries {
        let name = e["name"].as_str().unwrap();
        let (title, text) = manifest::entry_text(name).expect("named");
        // The form of `check` is what **Settings** opens, and its title says so (CamCraftLabs#1505).
        let form = if name == "check" { "Settings" } else { title };
        assert_eq!(e["input_schema"]["title"], form);
        assert_eq!(e["input_schema"]["description"], text);
        assert!(
            e.get("label").is_none(),
            "{name}: plugin check refuses a label here"
        );
    }
    // `solidcraft-cli plugin test --require-cases` needs a case for every entry.
    let dir = format!("{}/package-tests", env!("CARGO_MANIFEST_DIR"));
    let mut covered = BTreeSet::new();
    for f in std::fs::read_dir(&dir).expect("package-tests") {
        let path = f.unwrap().path();
        let case: Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).expect("case json");
        let entry = case["entry"].as_str().expect("entry").to_string();
        assert!(names.contains(&entry.as_str()), "{path:?}: {entry}");
        assert!(case["expect"].is_object(), "{path:?}");
        covered.insert(entry);
    }
    assert_eq!(covered, names.iter().map(|s| s.to_string()).collect());
}

#[test]
fn only_the_commands_the_code_calls_are_asked_for() {
    let m = m();
    let asked: Vec<&str> = m["runtime"]["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c.as_str().unwrap())
        .collect();
    assert_eq!(asked, COMMANDS);
    // The fixes' solid commands are named by the plan (src/fix.rs, the mold crate's draft step);
    // Make mold's by the script of `mold make` (CamCraftLabs#576).
    let code = crate_file("src/component.rs")
        + &crate_file("src/component/apply.rs")
        + &crate_file("src/component/design.rs")
        + &crate_file("src/component/part.rs")
        + &crate_file("src/component/step.rs")
        + &crate_file("src/fix.rs")
        + &crate_file("src/pick.rs")
        + &crate_file("../mold/src/draft.rs")
        + &crate_file("../mold/src/make_script.rs");
    for c in COMMANDS {
        assert!(
            code.contains(&format!("\"{c}\"")),
            "{c} is asked for but not called"
        );
    }
    // Only the two fixes (CamCraftLabs#565) and Make mold (the commands of `mold make`'s script,
    // CamCraftLabs#576) change the design, and the delete that takes one back.
    let changing: Vec<&str> = COMMANDS
        .into_iter()
        .filter(|c| c.starts_with("solid.") || c.starts_with("timeline."))
        .collect();
    let mut allowed = vec!["solid.fillet", "timeline.delete"];
    allowed.extend(mold::make_script::COMMANDS);
    for c in &changing {
        assert!(allowed.contains(c), "{c} changes the design");
    }
    assert_eq!(changing.len(), allowed.len());
    assert_eq!(
        m["runtime"]["permissions"]["command_groups"],
        serde_json::json!(["file"])
    );
    let files = &m["runtime"]["permissions"]["files"][0];
    assert_eq!(files["name"], moldability_plugin::WORK_GRANT);
    assert_eq!(
        manifest::step_file(),
        format!(
            "{}/{}",
            moldability_plugin::WORK_GRANT,
            moldability_plugin::STEP_FILE
        )
    );
}

#[test]
fn the_check_is_a_job_and_the_panel_is_declared() {
    let m = m();
    let check = &m["runtime"]["entries"][0];
    assert_eq!(check["name"], "check");
    assert_eq!(check["job"], true);
    assert_eq!(
        m["runtime"]["ui"],
        moldability_plugin::report::panel_declarations()
    );
    // The panel's buttons and its row click call entries of the manifest.
    let entries: Vec<&str> = ENTRIES.iter().map(|(n, _, _)| *n).collect();
    let ui = m["runtime"]["ui"].to_string();
    let buttons: Vec<&str> = ui
        .split("\"entry\":\"")
        .skip(1)
        .filter_map(|x| x.split('"').next())
        .collect();
    for e in &buttons {
        assert!(entries.contains(e), "{e}");
    }
    // Make mold (#576) stays in the panel and Export report (#574) is in the workspace's ribbon;
    // every manifest entry has a name and text in ENTRIES.
    assert!(buttons.contains(&"make-mold"));
    let ribbon = &m["runtime"]["ui"]["workspaces"][0]["ribbon"];
    assert!(ribbon.to_string().contains("\"export-report\""));
    let names: Vec<&str> = m["runtime"]["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|e| e["name"].as_str())
        .collect();
    assert_eq!(names, entries);
}

#[test]
fn the_limits_are_within_what_solidcraft_takes() {
    let l = &m()["runtime"]["limits"];
    assert_eq!(l["fuel"], 100_000_000_000u64);
    assert_eq!(l["memory_mib"], 512);
    assert!(l["deadline_ms"].as_u64().unwrap() <= 30_000);
}
