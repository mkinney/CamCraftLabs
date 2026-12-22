//! Check orchestration retains English diagnostics and script precision (CamCraftLabs#711).
//! Provenance: regression expectations from our pre-catalog check implementation.
mod common;
use mold::{Settings, check, check_file};

#[test]
fn rejected_settings_keep_their_diagnostics() {
    let text = std::fs::read_to_string(common::data("parts/clean.brep.json")).expect("fixture");
    let brep = machinability::brep::Brep::from_json(&text).expect("brep");
    for (process, part) in [
        ("gravity-sand", "a casting"),
        ("rotational", "a rotational part"),
        ("rubber", "a rubber part"),
    ] {
        for mark in 0..3 {
            let mut s = Settings {
                process: process.into(),
                ..Default::default()
            };
            let want = match mark {
                0 => {
                    s.shutoff_faces = vec![0];
                    "shut-off faces are checked for injection molding only".into()
                }
                1 => {
                    s.hinges = vec![vec![0]];
                    format!("hinge marks are for injection molding; {part} has no living hinge")
                }
                _ => {
                    s.threads = mold::thread::parse_threads("F0:1").expect("thread");
                    "threads: MOLD-THREAD checks injection molding only".into()
                }
            };
            assert_eq!(check("sample", &brep, &s).expect_err("refused"), want);
        }
    }
    for (pull, spacing, want) in [
        ([0.0; 3], 1.0, "the pull direction must not be zero"),
        ([0.0, 0.0, 1.0], 0.0, "the sample spacing must be above 0"),
    ] {
        let s = Settings {
            pull,
            spacing,
            ..Default::default()
        };
        assert_eq!(check("sample", &brep, &s).expect_err("refused"), want);
    }
}

#[test]
fn offered_script_keeps_three_decimal_parting_height() {
    let s = Settings {
        parting: Some(1.23456),
        ..Default::default()
    };
    let c = check_file(&common::data("parts/draft.brep.json"), &s).expect("check");
    let script = c.draft_script.expect("offered draft");
    let want = format!(
        "Draft offered by mold check for {} (pull +Z, parting plane at 1.235 mm). Run these steps on the part's design, or add them to the part's command script.",
        c.file
    );
    assert_eq!(script["note"], want);
}
