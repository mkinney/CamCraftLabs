//! Shot, clamp and machine fit with hand-computed values (CamCraftLabs#233): one part, the cup
//! of tests/shapes (7152 mm3, 1200 mm2 on the parting plane), with a feed system of 3000 mm3
//! and 150 mm2, on the Morgan-Press G-100T and the PIM-Shooter 150A, against the shipped
//! machines.json, materials.json and processes.json.
//!
//! Hand values (1 in = 25.4 mm; 1 in2 = 645.16 mm2; 1 in3 = 16387.064 mm3):
//! - G-100T shot 6 in3 = 98322.384 mm3; PIM-Shooter 150A shot 1.1 in3 = 18025.7704 mm3.
//! - Shot share 20-80 % (processes.json injection `shot_fraction`, Bryce vol. I p. 61).
//! - Clamp t/in2 (materials.json, Rees and Catoen): PP 2-3, PS 2-4, ABS 4-6; G-100T 20 t;
//!   the PIM-Shooter's clamp is a hand vise with no force in its source.
//! - Flow ratio at 1 mm wall (materials.json, Rees and Catoen): PP 300, ABS 150.

mod shapes;

use findings::Severity;
use mold::fit::{Feed, Fit, Flow, Job, Tables, check};
use shapes::cup;

const MORGAN: &str = "morgan-g100t";
const PIM: &str = "pim-150a";

fn job(machine: &str, material: &str, cavities: u32) -> Job {
    Job {
        process: "injection".into(),
        material: material.into(),
        machine: machine.into(),
        pull: [0.0, 0.0, 1.0],
        cavities,
        feed: Feed {
            volume_mm3: 3000.0,
            projected_mm2: 150.0,
        },
        block_mm: None,
        flow: None,
    }
}

fn run(j: &Job) -> Fit {
    let t = Tables::shipped().expect("tables");
    let fit = check(&cup(), j, &t).expect("check runs");
    for f in &fit.findings {
        f.validate().expect("shared form");
        assert_eq!(f.tool, "mold");
    }
    fit
}

fn ids(fit: &Fit) -> Vec<(&str, Severity)> {
    fit.findings
        .iter()
        .map(|f| (f.rule_id.as_str(), f.severity))
        .collect()
}

fn close(got: f64, want: f64, tol: f64) {
    assert!((got - want).abs() <= tol, "got {got}, want {want}");
}

#[test]
fn morgan_one_cup_in_pp_is_a_short_shot() {
    let fit = run(&job(MORGAN, "pp", 1));
    close(fit.part_volume_mm3, 7152.0, 1e-6);
    close(fit.part_projected_mm2, 1200.0, 1e-6);
    // 7152 + 3000 = 10152 mm3; 10152 / 98322.384 = 0.10325 (10.3 %), under 20 %.
    close(fit.shot_mm3, 10152.0, 1e-6);
    close(fit.shot_capacity_mm3.expect("capacity"), 98322.384, 1e-6);
    close(fit.shot_fraction.expect("share"), 0.10325, 1e-5);
    // 1200 + 150 = 1350 mm2 = 2.0925 in2; x 2..3 t/in2 = 4.185..6.278 t, under 20 t.
    let (lo, hi) = fit.clamp_needed_t.expect("clamp");
    close(lo, 4.1850, 1e-4);
    close(hi, 6.2775, 1e-4);
    assert_eq!(ids(&fit), vec![("MOLD-SHOT", Severity::WillFail)]);
    let f = &fit.findings[0];
    assert!(f.what.contains("below the 20-80 % range"), "{}", f.what);
    assert_eq!(
        f.why.measured.as_deref(),
        Some("10.3 % of the shot capacity")
    );
    let doc = f.why.source.document.as_deref().unwrap_or("");
    assert!(doc.contains("Bryce") && doc.contains("p. 61"), "{doc}");
    assert!(
        doc.contains("Protohaven"),
        "the machine's shot source: {doc}"
    );
}

#[test]
fn morgan_four_cups_in_pp_need_more_clamp_than_it_has() {
    let fit = run(&job(MORGAN, "pp", 4));
    // 4 x 7152 + 3000 = 31608 mm3 = 32.1 %: in range.
    close(fit.shot_fraction.expect("share"), 0.32147, 1e-5);
    // 4 x 1200 + 150 = 4950 mm2 = 7.6725 in2; x 3 t/in2 = 23.02 t, above 20 t.
    close(fit.projected_mm2, 4950.0, 1e-6);
    let (lo, hi) = fit.clamp_needed_t.expect("clamp");
    close(lo, 15.3450, 1e-4);
    close(hi, 23.0175, 1e-4);
    assert_eq!(ids(&fit), vec![("MOLD-CLAMP", Severity::WillFail)]);
    let f = &fit.findings[0];
    assert_eq!(f.why.limit.as_deref(), Some("20 t"));
    assert_eq!(f.why.measured.as_deref(), Some("15.3-23.0 t needed"));
}

#[test]
fn morgan_three_cups_in_pp_fit_and_flow_is_left_to_a_fill_test() {
    let mut j = job(MORGAN, "pp", 3);
    j.block_mm = Some([120.0, 100.0, 60.0]);
    // The gate under the floor's centre; the farthest point is a top corner:
    // sqrt(20^2 + 15^2 + 20^2) = sqrt 1025 = 32.016 mm; on a 2 mm wall 16:1, under PP's 300:1.
    j.flow = Some(Flow {
        gate: [20.0, 15.0, 0.0],
        wall_mm: 2.0,
        measured: None,
    });
    let fit = run(&j);
    // 3 x 7152 + 3000 = 24456 mm3 = 24.9 %; 3750 mm2 = 5.8125 in2 x 3 = 17.44 t, under 20 t.
    close(fit.shot_fraction.expect("share"), 0.248733, 1e-5);
    close(fit.clamp_needed_t.expect("clamp").1, 17.4375, 1e-4);
    close(fit.flow_ratio.expect("ratio"), 1025f64.sqrt() / 2.0, 1e-9);
    assert_eq!(ids(&fit), vec![("MOLD-FLOW", Severity::Note)]);
    let f = &fit.findings[0];
    assert!(f.what.contains("OPEN-FLOW-HAND"), "{}", f.what);
    assert!(
        f.suggestions
            .iter()
            .all(|s| s.confidence == findings::Confidence::Unsure)
    );
}

#[test]
fn a_flow_path_beyond_the_production_ratio_is_too_long_on_any_machine() {
    let mut j = job(MORGAN, "abs", 3);
    j.block_mm = Some([120.0, 100.0, 60.0]);
    // 32.016 mm on a 0.2 mm wall = 160:1, above ABS's 150:1.
    j.flow = Some(Flow {
        gate: [20.0, 15.0, 0.0],
        wall_mm: 0.2,
        measured: None,
    });
    let fit = run(&j);
    close(fit.flow_ratio.expect("ratio"), 160.078, 1e-3);
    let flow: Vec<_> = fit
        .findings
        .iter()
        .filter(|f| f.rule_id == "MOLD-FLOW")
        .collect();
    assert_eq!(flow.len(), 1);
    assert_eq!(flow[0].severity, Severity::Costly);
    assert_eq!(flow[0].why.limit.as_deref(), Some("150:1"));
    // ABS needs 4-6 t/in2: 5.8125 in2 x 6 = 34.9 t, above the G-100T's 20 t.
    assert!(fit.findings.iter().any(|f| f.rule_id == "MOLD-CLAMP"));
}

#[test]
fn a_flow_ratio_with_no_number_leaves_a_note() {
    // A material row whose flow ratio is a text only: the path is not compared, and a note says
    // so instead of the check returning silently.
    let mut t = Tables::shipped().expect("tables");
    let v = t
        .materials
        .rows
        .get_mut("pp")
        .and_then(|r| r.values.get_mut("flow_ratio"))
        .expect("pp flow_ratio");
    (v.min, v.max, v.text) = (None, None, Some("long".into()));
    let mut j = job(MORGAN, "pp", 3);
    j.flow = Some(Flow {
        gate: [20.0, 15.0, 0.0],
        wall_mm: 2.0,
        measured: None,
    });
    let fit = check(&cup(), &j, &t).expect("check runs");
    assert!(fit.findings.iter().all(|f| f.rule_id != "MOLD-FLOW"));
    assert!(
        fit.notes
            .iter()
            .any(|n| n.starts_with("MOLD-FLOW") && n.contains("no number")),
        "{:?}",
        fit.notes
    );
}

#[test]
fn morgan_mold_size_checks_the_plan_and_the_stack() {
    let mut j = job(MORGAN, "pp", 3);
    // Plan 8 x 11 in = 203.2 x 279.4 mm; 300 mm is too long whichever way it turns.
    j.block_mm = Some([300.0, 200.0, 50.0]);
    let fit = run(&j);
    assert_eq!(ids(&fit), vec![("MOLD-SIZE", Severity::WillFail)]);
    assert!(fit.findings[0].what.contains("plan"));
    // The block may turn in the plan: 270 x 200 fits 279.4 x 203.2.
    j.block_mm = Some([200.0, 270.0, 50.0]);
    assert!(run(&j).findings.is_empty());
    // Stack 7.5 in = 190.5 mm along the pull.
    j.block_mm = Some([100.0, 100.0, 200.0]);
    let fit = run(&j);
    assert_eq!(ids(&fit), vec![("MOLD-SIZE", Severity::WillFail)]);
    assert_eq!(fit.findings[0].why.limit.as_deref(), Some("190.5 mm stack"));
}

#[test]
fn pim_one_cup_in_ps_fits_the_barrel_and_asks_about_the_vise() {
    let fit = run(&job(PIM, "ps", 1));
    // 10152 / 18025.7704 = 0.5632 (56.3 %).
    close(fit.shot_capacity_mm3.expect("capacity"), 18025.7704, 1e-6);
    close(fit.shot_fraction.expect("share"), 0.563192, 1e-5);
    // 2.0925 in2 x 2..4 t/in2 = 4.185..8.370 t; the source gives the vise no force.
    let (lo, hi) = fit.clamp_needed_t.expect("clamp");
    close(lo, 4.1850, 1e-4);
    close(hi, 8.3700, 1e-4);
    assert_eq!(ids(&fit), vec![("MOLD-CLAMP", Severity::Note)]);
    let f = &fit.findings[0];
    assert!(f.what.contains("hand vise"), "{}", f.what);
    assert!(f.what.contains("4.2-8.4 t"), "{}", f.what);
    // No block: the part's 40 x 30 x 20 mm fits the 8 x 5 x 5 in space, axis not named.
    assert!(
        fit.notes
            .iter()
            .any(|n| n.contains("at least one orientation"))
    );
}

#[test]
fn pim_two_cups_overfill_the_barrel() {
    let fit = run(&job(PIM, "ps", 2));
    // 2 x 7152 + 3000 = 17304 mm3 = 96.0 % of 18025.77 mm3, above 80 %.
    close(fit.shot_fraction.expect("share"), 0.959957, 1e-5);
    let shot: Vec<_> = fit
        .findings
        .iter()
        .filter(|f| f.rule_id == "MOLD-SHOT")
        .collect();
    assert_eq!(shot.len(), 1);
    assert_eq!(shot[0].severity, Severity::WillFail);
    assert!(shot[0].what.contains("above the 20-80 % range"));
    assert!(
        shot[0]
            .why
            .source
            .document
            .as_deref()
            .is_some_and(|d| d.contains("PIM-Shooter Model 150A") && d.contains("p. 6"))
    );
}

#[test]
fn pim_block_must_fit_in_some_orientation() {
    let mut j = job(PIM, "ps", 1);
    // 8 x 5 x 5 in = 203.2 x 127 x 127 mm: 140 mm fits no 127 mm side next to 150 mm.
    j.block_mm = Some([150.0, 140.0, 60.0]);
    let fit = run(&j);
    let size: Vec<_> = fit
        .findings
        .iter()
        .filter(|f| f.rule_id == "MOLD-SIZE")
        .collect();
    assert_eq!(size.len(), 1);
    assert!(size[0].what.contains("in any orientation"));
    j.block_mm = Some([150.0, 100.0, 60.0]);
    assert!(!run(&j).findings.iter().any(|f| f.rule_id == "MOLD-SIZE"));
}

#[test]
fn a_shot_given_as_a_mass_and_a_machine_without_size_numbers_are_notes() {
    // The Tormach molder gives 1 oz, a mass; it gives no mold size as numbers.
    let fit = run(&job("tormach", "ps", 1));
    let notes: Vec<_> = fit
        .findings
        .iter()
        .filter(|f| f.severity == Severity::Note)
        .map(|f| f.rule_id.as_str())
        .collect();
    assert_eq!(notes, vec!["MOLD-SHOT", "MOLD-CLAMP", "MOLD-SIZE"]);
    assert_eq!(fit.shot_fraction, None);
}

#[test]
fn a_mini_jector_area_above_its_limit_fires_clamp() {
    // Mini-Jector Model 55: 6 in2 projected area at most. Four cups: 7.67 in2.
    let fit = run(&job("mini-jector-55", "pp", 4));
    let clamp: Vec<_> = fit
        .findings
        .iter()
        .filter(|f| f.rule_id == "MOLD-CLAMP")
        .collect();
    // Above 6 in2, and 23.0 t above its 11.75 t.
    assert_eq!(clamp.len(), 2);
    assert_eq!(clamp[0].why.limit.as_deref(), Some("6 in2"));
    assert_eq!(clamp[1].why.limit.as_deref(), Some("11.75 t"));
}

#[test]
fn epoxy_tooling_runs_without_the_flow_rule() {
    let mut j = job(MORGAN, "pp", 1);
    j.process = "epoxy-tooling".into();
    j.flow = Some(Flow {
        gate: [20.0, 15.0, 0.0],
        wall_mm: 0.01,
        measured: None,
    });
    let fit = run(&j);
    // MOLD-FLOW lists only injection; the shot share comes from the injection row.
    assert_eq!(ids(&fit), vec![("MOLD-SHOT", Severity::WillFail)]);
    assert_eq!(fit.flow_ratio, None);
}

#[test]
fn bad_jobs_are_refused() {
    let t = Tables::shipped().expect("tables");
    let part = cup();
    let mut j = job(MORGAN, "pp", 1);
    j.process = "gravity-permanent".into();
    j.material = "aluminium-a356".into();
    assert!(check(&part, &j, &t).is_err_and(|e| e.contains("CAST-MELT")));
    let j = job(MORGAN, "bronze", 1);
    assert!(check(&part, &j, &t).is_err_and(|e| e.contains("does not take")));
    let j = job(MORGAN, "pp", 0);
    assert!(check(&part, &j, &t).is_err());
    let j = job("nothing", "pp", 1);
    assert!(check(&part, &j, &t).is_err());
    let mut j = job(MORGAN, "pp", 1);
    j.feed.volume_mm3 = f64::NAN;
    assert!(check(&part, &j, &t).is_err());
    let mut j = job(MORGAN, "pp", 1);
    j.flow = Some(Flow {
        gate: [0.0; 3],
        wall_mm: 0.0,
        measured: None,
    });
    assert!(check(&part, &j, &t).is_err());
    assert!(check(&[], &job(MORGAN, "pp", 1), &t).is_err());
}

/// Each mold size number in machines.json restates a number of the same row's envelope text,
/// with the same source and page.
#[test]
fn the_size_numbers_restate_the_envelope_text() {
    let t = Tables::shipped().expect("tables");
    let mut seen = 0;
    for (id, row) in &t.machines.rows {
        let Some(env) = row.values.get("mold_envelope") else {
            continue;
        };
        let text = env.text.as_deref().unwrap_or("");
        let nums: Vec<f64> = text
            .split(|c: char| !(c.is_ascii_digit() || c == '.'))
            .filter_map(|s| s.parse().ok())
            .collect();
        for (key, v) in &row.values {
            if !(key.starts_with("mold_plan") || key.starts_with("mold_box") || key == "mold_stack")
            {
                continue;
            }
            seen += 1;
            let x = v.max.expect("a size has a max");
            assert!(nums.contains(&x), "{id}.{key} {x} not in {text:?}");
            assert_eq!((&v.src, &v.page), (&env.src, &env.page), "{id}.{key}");
        }
    }
    assert_eq!(seen, 3 + 3 + 3 + 2 + 3 + 3 + 3 + 3);
}
