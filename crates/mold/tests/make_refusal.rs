//! The refusals of Make mold name what the dialog shows (CamCraftLabs#1503): a material that does
//! not go with the process is refused with the material's name, the process's name as the dialog
//! shows them, and the materials that do go with it — never an id, a file name or a field name.
//! Provenance: our own tests against data/mold/.

mod make_common;

use make_common::{data, part};
use mold::data::{materials, processes};
use mold::make::MakeSettings;
use mold::settings::Settings;
use mold::{cast, epoxy, silicone};

/// The settings of `mold make` for a process and a material, as the dialog gives them.
fn settings(process: &str, material: &str) -> MakeSettings {
    MakeSettings {
        cavities: 1,
        check: Settings {
            material: material.into(),
            process: process.into(),
            ..Settings::default()
        },
        process: process.into(),
        mold_material: None,
        machine: String::new(),
        crucible: None,
        crucible_cm3: None,
        add_draft: false,
        shrink_pct: None,
        part_body: "clean".into(),
        gate_at: None,
        cosmetic_faces: Vec::new(),
        gate: Default::default(),
        open_mold: false,
    }
}

#[test]
fn a_metal_that_injection_does_not_take_is_refused_by_its_name() {
    let procs = processes().expect("processes");
    let mats = materials().expect("materials");
    // The dialog offers the metal and the process; the refusal names both as the dialog shows
    // them, with the plastics that injection does take (CamCraftLabs#1503).
    let s = settings("injection", "aluminium-a356");
    let e = epoxy::select(&s, "aluminium-a356", &procs, &mats).expect_err("no metal");
    assert!(
        e.contains("Aluminium casting alloy (A356 and similar)"),
        "{e}"
    );
    assert!(
        e.contains("Injection on a small upright machine (PP, PE, PS, ABS)"),
        "{e}"
    );
    assert!(e.contains("Polypropylene (PP)"), "{e}");
    // No id, file name or field name is in the refusal.
    assert!(
        !e.contains("aluminium-a356") && !e.contains("materials.json"),
        "{e}"
    );
}

#[test]
fn a_resin_that_the_pewter_process_does_not_take_is_refused_by_its_name() {
    // The dialog offers the resin of the resin processes and the pewter process; the refusal
    // names both as the dialog shows them, with the pewter that does go with it.
    let s = settings("pewter-silicone", "smooth-cast-300");
    let e =
        silicone::make(&data("parts/clean.brep.json"), &part("clean"), &s).expect_err("no resin");
    assert!(
        e.contains("Smooth-On Smooth-Cast 300 series (urethane casting resin)"),
        "{e}"
    );
    assert!(
        e.contains("Pewter by gravity into high-temperature silicone (Zamak refused)"),
        "{e}"
    );
    assert!(e.contains("Low-melting pewter (Smooth-On tutorial)"), "{e}");
    assert!(
        !e.contains("smooth-cast-300") && !e.contains("pewter-silicone"),
        "{e}"
    );
}

#[test]
fn a_plastic_that_the_sand_process_does_not_take_is_refused_by_its_name() {
    // The casting check names the metal as the dialog shows it, the process as processes.json
    // shows it, and the metals that do go with it (CamCraftLabs#1503).
    let e = cast::metal("gravity-sand", "pp").expect_err("no plastic");
    assert!(e.contains("Polypropylene (PP)"), "{e}");
    assert!(e.contains("Gravity, sand (reference)"), "{e}");
    assert!(
        e.contains("Aluminium casting alloy (A356 and similar)") && e.contains("Bronze"),
        "{e}"
    );
    assert!(
        !e.contains("gravity-sand") && !e.contains("materials.json"),
        "{e}"
    );
}

/// The check runs before `epoxy::select`, so its refusal is the one that a user meets.
#[test]
fn the_check_refuses_a_metal_for_injection_by_its_name() {
    let s = settings("injection", "aluminium-a356");
    let brep = part("clean");
    let make = mold::make::make("clean", &brep, &s).expect_err("no metal");
    let check = mold::check("clean", &brep, &s.check).expect_err("no metal");
    for e in [make, check] {
        assert!(
            e.starts_with("Aluminium casting alloy (A356 and similar): Injection "),
            "{e}"
        );
        assert!(e.contains("Polypropylene (PP)"), "{e}");
        assert!(
            !e.contains("aluminium-a356") && !e.contains("pa66-gf"),
            "{e}"
        );
    }
}

/// The programs themselves take the names that the refusals offer (every name of every list is
/// typed back in moldability-plugin/tests/offered_names.rs).
#[test]
fn the_command_line_takes_the_offered_names() {
    let run = |args: &[&str]| {
        let o = std::process::Command::new(env!("CARGO_BIN_EXE_mold"))
            .args(args)
            .output()
            .expect("run mold");
        let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
        (o.status.success(), text(&o.stdout), text(&o.stderr))
    };
    let clean = data("parts/clean.brep.json");
    let check = |more: [&str; 4]| run(&[&["check", clean.as_str()], &more[..]].concat());
    let (_, _, refusal) = check(["--process", "gravity-permanent", "--material", "pp"]);
    let (metal, process) = (
        "Aluminium casting alloy (A356 and similar)",
        "Gravity, permanent metal mold (aluminium, copper alloys)",
    );
    assert!(
        refusal.contains(metal) && refusal.contains(process),
        "{refusal}"
    );
    let by_name = check(["--process", process, "--material", metal]);
    assert!(by_name.0, "{}", by_name.2);
    let by_id = check([
        "--process",
        "gravity-permanent",
        "--material",
        "aluminium-a356",
    ]);
    assert_eq!(by_name, by_id);
    let press = |machine| check(["--machine", machine, "--material", "Polypropylene (PP)"]);
    let by_name = press("Morgan-Press G-100T");
    assert!(by_name.0, "{}", by_name.2);
    assert_eq!(by_name, press("morgan-g100t"));

    let dir = std::env::temp_dir().join(format!("mold-make-names-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let out = dir.join("m.json");
    let make = |machine: &str| {
        let out = out.to_str().expect("path");
        let part = ["make", &clean, "--part-body", "clean", "--out", out];
        run(&[&part[..], &["--machine", machine, "--format", "json"]].concat())
    };
    let (_, _, refusal) = make("nope");
    assert!(refusal.contains("Morgan-Press G-100T"), "{refusal}");
    let by_name = make("Morgan-Press G-100T");
    let by_id = make("morgan-g100t");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(by_name.0, "{}", by_name.2);
    assert_eq!(by_name, by_id);
}
