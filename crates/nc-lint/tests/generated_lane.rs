//! The nc-lint lane with the generated rule sets (CamCraftLabs#125; moved out of
//! `generated.rs` in CamCraftLabs#363): the lane loads the sets its family table
//! names, and a partial lane lints what has a set and skips the rest.

use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap()
}

#[test]
fn the_lane_loads_the_generated_directory_as_a_partial_set() {
    let fam = nc_lint::lane::Families::from_toml(&read("lane/families.toml")).unwrap();
    let dir = root().join("rules/generated");
    let sets = nc_lint::lane::load_rule_sets_partial(&dir, &fam).unwrap();
    let ids: Vec<&str> = sets.keys().map(String::as_str).collect();
    assert_eq!(ids, fam.rule_set_ids());

    let tmp = std::env::temp_dir().join(format!("nclint-gen-partial-{}", std::process::id()));
    let partial_dir = tmp.join("rules");
    std::fs::create_dir_all(&partial_dir).unwrap();
    std::fs::copy(
        root().join("rules/generated/fanuc-0if-mc.toml"),
        partial_dir.join("fanuc-0if-mc.toml"),
    )
    .unwrap();
    assert!(nc_lint::lane::load_rule_sets(&partial_dir, &fam).is_err());
    let partial = nc_lint::lane::load_rule_sets_partial(&partial_dir, &fam).unwrap();
    assert_eq!(
        partial.keys().map(String::as_str).collect::<Vec<_>>(),
        ["fanuc-0if-mc"]
    );
    std::fs::remove_dir_all(&tmp).unwrap();
}

#[test]
fn a_partial_lane_lints_what_has_a_generated_set_and_skips_the_rest() {
    let mut fam = nc_lint::lane::Families::from_toml(&read("lane/families.toml")).unwrap();
    let tmp = std::env::temp_dir().join(format!("nclint-gen-lane-{}", std::process::id()));
    let dir = tmp.join("rules");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(
        root().join("rules/generated/fanuc-0if-mc.toml"),
        dir.join("fanuc-0if-mc.toml"),
    )
    .unwrap();
    let sets = nc_lint::lane::load_rule_sets_partial(&dir, &fam).unwrap();
    fam.without_missing_sets(&sets);
    let nc = tmp.join("crates/app/tests/golden/nc");
    std::fs::create_dir_all(nc.join("grbl")).unwrap();
    std::fs::create_dir_all(tmp.join("examples/catalog")).unwrap();
    std::fs::write(nc.join("ok.nc"), "G01 X1. F10.\n").unwrap();
    std::fs::write(nc.join("bad.nc"), "G90\nG01 X1.\n").unwrap();
    std::fs::write(nc.join("grbl/g.nc"), "G90\nG01 X1.\n").unwrap();
    let files = nc_lint::lane::run(&tmp, &fam, &sets).unwrap();
    std::fs::remove_dir_all(&tmp).unwrap();
    let by = |name: &str| files.iter().find(|f| f.path.ends_with(name)).unwrap();
    assert!(by("ok.nc").findings.is_empty() && by("ok.nc").rules.is_some());
    assert!(
        by("bad.nc")
            .findings
            .iter()
            .any(|f| f.rule == "FANUC-0IF-MC-03")
    );
    assert!(
        by("g.nc").rules.is_none(),
        "a Grbl program has no generated set"
    );
}
