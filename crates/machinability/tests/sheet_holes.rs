//! MACH-SHEET-HOLE (CamCraftLabs#641) on the bent-sheet parts of
//! tools/step-reader/make_parts_plain7.py (1.5 mm sheet, inside bend radius 1.5 mm): a hole smaller
//! than the sheet is thick, webs, a hole at a bend, a narrow tab and sharp corners.

mod common;

use common::{data, transform};
use findings::{Finding, Severity};
use machinability::brep::Brep;
use machinability::geom::{Mesh, V};
use machinability::rules::rules;
use machinability::{Settings, access, analyze, material, reader, sheet, sheet_flat, sheet_holes};

const RULE: &str = "MACH-SHEET-HOLE";

fn load(name: &str) -> Brep {
    reader::load(&data(&format!("parts/{name}.brep.json"))).expect("load")
}

fn found(b: &Brep) -> Vec<Finding> {
    let a = analyze("part", b, &Settings::default()).expect("analyze");
    let sheet = a.report.findings.iter();
    assert_eq!(
        sheet.filter(|f| f.rule_id == "MACH-SHEET-PART").count(),
        1,
        "a sheet part"
    );
    let all = a.report.findings.into_iter();
    all.filter(|f| f.rule_id == RULE).collect()
}

/// `what` without the rule's title, sorted.
fn whats(b: &Brep) -> Vec<String> {
    let title = format!("{}: ", rules().expect("rules").rules[RULE].title);
    let mut out: Vec<String> = found(b)
        .iter()
        .map(|f| f.what.strip_prefix(&title).expect("title").to_string())
        .collect();
    out.sort();
    out
}

const BAD: [&str; 6] = [
    "6 corners of the blank with no radius",
    "a tab or web 2.00 mm wide and 10.0 mm long",
    "the D1.00 hole is smaller than the sheet is thick",
    "the D4.00 hole is 3.50 mm from the inside of the bent leg",
    "the D5.00 and D5.00 holes are 2.00 mm apart",
    "the D5.00 hole is 1.00 mm from a cut edge",
];

#[test]
fn every_distance_at_its_limit_gives_no_finding() {
    assert_eq!(whats(&load("sheet_holes_ok")), Vec::<String>::new());
}

#[test]
fn each_problem_is_one_finding_with_its_value_and_limit() {
    let b = load("sheet_holes_bad");
    assert_eq!(whats(&b), BAD);
    let all = found(&b);
    let limit = |what: &str| {
        let f = all.iter().find(|f| f.what.contains(what)).expect(what);
        (f.severity, f.why.limit.clone().unwrap_or_default())
    };
    for (what, value) in [
        ("smaller than", "1.50 mm or more"),
        ("holes are", "3.00 mm or more"),
        ("cut edge", "1.50 mm or more"),
        ("bent leg", "3.75 mm or more"),
        ("tab or web", "2.25 mm or more"),
    ] {
        let (severity, text) = limit(what);
        assert_eq!(severity, Severity::Costly, "{what}");
        assert!(text.starts_with(value), "{what}: {text}");
    }
    let (severity, text) = limit("corners");
    assert_eq!(severity, Severity::Note);
    assert!(text.starts_with("R0.80 mm or more"), "{text}");
}

#[test]
fn each_finding_offers_only_the_fixes_of_its_problem() {
    for f in found(&load("sheet_holes_bad")) {
        let fixes: Vec<&str> = f.suggestions.iter().map(|s| s.fix.as_str()).collect();
        let want = [
            ("smaller than", 2, "as wide as the sheet is thick"),
            ("holes are", 1, "or the other hole"),
            ("cut edge", 1, "away from the edge"),
            ("bent leg", 3, "away from the bend"),
            ("tab or web", 1, "tab or web"),
            ("corners", 1, "Round the corners"),
        ];
        let (_, n, text) = want
            .iter()
            .find(|w| f.what.contains(w.0))
            .unwrap_or_else(|| panic!("{}", f.what));
        assert_eq!(fixes.len(), *n, "{}: {fixes:?}", f.what);
        assert!(fixes[0].contains(text), "{}: {fixes:?}", f.what);
    }
}

/// The same holes in both flanges of a channel, on one axis, are two holes. A relief window
/// between a hole and the bend, and a window between two holes, take their findings away.
#[test]
fn a_channel_with_relief_windows_reports_only_the_holes_without_one() {
    let got = whats(&load("sheet_holes_channel"));
    let bend = "the D4.00 hole is 3.60 mm from the inside of the bent leg";
    assert_eq!(got.iter().filter(|w| *w == bend).count(), 2, "{got:?}");
    assert!(!got.iter().any(|w| w.contains("apart")), "{got:?}");
    // the window in the base leaves 1 mm to each of its two D5 holes
    let edge = "the D5.00 hole is 1.00 mm from a cut edge";
    assert_eq!(got.iter().filter(|w| *w == edge).count(), 2, "{got:?}");
    assert_eq!(got.len(), 4, "{got:?}");
}

/// The hole and bend of each bend finding are the ones marked.
#[test]
fn the_marks_of_a_bend_finding_are_the_hole_and_the_bend() {
    let b = load("sheet_holes_bad");
    let a = analyze("part", &b, &Settings::default()).expect("analyze");
    let i = a
        .report
        .findings
        .iter()
        .position(|f| f.what.contains("bent leg"))
        .expect("finding");
    let radii: Vec<Option<f64>> = a.marks[i]
        .faces
        .iter()
        .map(|&f| b.faces[f].radius)
        .collect();
    // the two halves of the hole's wall, then the inside or the outside of the bend
    assert_eq!(radii[..2], [Some(2.0), Some(2.0)]);
    assert!(
        radii.len() == 3 && [Some(1.5), Some(3.0)].contains(&radii[2]),
        "{radii:?}"
    );
}

/// A hole whose wall meets the bend's face runs into the bend: the finding says so.
#[test]
fn a_hole_that_meets_the_bend_runs_into_it() {
    let mut b = load("sheet_holes_bad");
    let face = |r: f64, hollow: bool| {
        let is = |f: &&machinability::brep::Face| f.radius == Some(r) && f.concave == Some(hollow);
        b.faces.iter().find(is).map(|f| f.id).expect("face")
    };
    let mut e = b.edges[0].clone();
    e.faces = vec![face(2.0, true), face(1.5, true)];
    b.edges.push(e);
    let got = whats(&b);
    assert!(
        got.contains(&"the D4.00 hole runs into the bend".to_string()),
        "{got:?}"
    );
    assert_eq!(got.len(), BAD.len(), "{got:?}");
}

#[test]
fn a_turned_or_mirrored_part_gives_the_same_findings() {
    let b = load("sheet_holes_bad");
    let (s, c) = 0.6_f64.sin_cos();
    let turn = |v: V| {
        let w = [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]];
        [w[0] + 5.0, c * w[1] - s * w[2], s * w[1] + c * w[2]]
    };
    let turned = transform(&b, turn, false);
    let mirrored = transform(&b, |v| [-v[0], v[1], v[2]], true);
    for p in [turned, mirrored] {
        let mesh = Mesh::from_brep(&p);
        let acc = access::compute(&p, &mesh, &Settings::default());
        let sh = sheet::detect(&p, &mesh, &acc, sheet::SHEET_THIN).expect("a sheet part");
        let (_, m) = material::lookup(material::DEFAULT).expect("material");
        let hits = sheet_holes::check(&rules().expect("rules"), &p, &mesh, &sh, &m);
        let mut got: Vec<&str> = hits
            .iter()
            .filter_map(|h| h.finding.what.split_once(": ").map(|w| w.1))
            .collect();
        got.sort_unstable();
        assert_eq!(got, BAD);
    }
}

#[test]
fn the_legs_have_their_outline_and_their_own_holes() {
    let b = load("sheet_holes_channel");
    let mesh = Mesh::from_brep(&b);
    let acc = access::compute(&b, &mesh, &Settings::default());
    let sh = sheet::detect(&b, &mesh, &acc, sheet::SHEET_THIN).expect("a sheet part");
    let legs = sheet_flat::legs(&b, &mesh, &sh);
    assert_eq!(legs.len(), 3);
    for leg in &legs {
        assert!((leg.thickness - 1.5).abs() < 1e-9);
        assert_eq!(leg.holes.len(), 2);
        for h in &leg.holes {
            assert!((h.depth - 1.5).abs() < 1e-9, "{}", h.depth);
        }
        assert!(leg.segs.iter().any(|s| s.outer) && leg.segs.iter().any(|s| !s.outer));
    }
}

/// The bracket of CamCraftLabs#314 has no hole; its free flange has two sharp corners.
#[test]
fn the_plain_bracket_gets_one_note_for_its_sharp_corners() {
    let b = load("sheet_bracket");
    assert_eq!(whats(&b), ["2 corners of the blank with no radius"]);
}

/// A flat plate with holes is no bent sheet: the rule does not run.
#[test]
fn a_part_that_is_no_bent_sheet_gets_no_finding() {
    for name in ["thin_plate", "machinability_demo", "slot_plate"] {
        let a = analyze(name, &load(name), &Settings::default()).expect("analyze");
        assert!(
            a.report.findings.iter().all(|f| f.rule_id != RULE),
            "{name}"
        );
    }
}

/// The STEP files through the OpenCascade reader (its own mesh and faces) give the same findings.
/// Runs only when MACHINABILITY_DOCKER_TESTS=1, as tests/step_reader.rs.
#[test]
fn the_step_files_give_the_same_findings() {
    if !std::env::var("MACHINABILITY_DOCKER_TESTS").is_ok_and(|v| v == "1") {
        eprintln!("skipped: MACHINABILITY_DOCKER_TESTS is not 1");
        return;
    }
    for name in ["sheet_holes_ok", "sheet_holes_bad", "sheet_holes_channel"] {
        let fresh = reader::load(&data(&format!("parts/{name}.step"))).expect("fresh read");
        assert_eq!(whats(&fresh), whats(&load(name)), "{name}");
    }
}

/// The MACH-SHEET-HOLE findings of a part in the material `id`, without the rule's title, sorted.
fn whats_in(b: &Brep, id: &str) -> Vec<(String, Severity, String)> {
    let s = Settings {
        material: id.to_string(),
        ..Settings::default()
    };
    let a = analyze("part", b, &s).expect("analyze");
    let mut out: Vec<(String, Severity, String)> = a
        .report
        .findings
        .into_iter()
        .filter(|f| f.rule_id == RULE)
        .map(|f| {
            let what = f
                .what
                .split_once(": ")
                .map_or(f.what.clone(), |w| w.1.to_string());
            (what, f.severity, f.why.limit.unwrap_or_default())
        })
        .collect();
    out.sort_by(|x, y| x.0.cmp(&y.0));
    out
}

/// Bralla, Design for Manufacturability Handbook, 2nd ed., Fig. 3.2.16, p. 3.29: a pierced hole
/// of t or more, 2 t or more in alloy and stainless steel (CamCraftLabs#589).
#[test]
fn a_hole_of_one_thickness_is_too_small_in_alloy_and_stainless_steel() {
    let b = load("sheet_holes_ok");
    for id in [
        "stainless-303",
        "stainless-304",
        "stainless-316",
        "stainless-17-4ph",
        "steel-4140",
    ] {
        let got = whats_in(&b, id);
        assert_eq!(got.len(), 1, "{id}: {got:?}");
        let (what, severity, limit) = &got[0];
        assert_eq!(
            what, "the D1.50 hole is smaller than 2 times the sheet thickness",
            "{id}"
        );
        assert_eq!(*severity, Severity::Costly, "{id}");
        assert!(
            limit.starts_with("3.00 mm or more (2 x t in "),
            "{id}: {limit}"
        );
    }
    for id in [
        "steel-sheet",
        "steel-1018",
        "aluminum-1050-h14",
        "tool-steel-o1",
    ] {
        assert_eq!(whats_in(&b, id), Vec::new(), "{id}");
    }
}

#[test]
fn a_stainless_sheet_keeps_every_other_finding_of_the_rule() {
    let b = load("sheet_holes_bad");
    let got: Vec<String> = whats_in(&b, "stainless-304")
        .into_iter()
        .map(|w| w.0)
        .collect();
    let small = "the D1.00 hole is smaller than 2 times the sheet thickness";
    let mut want: Vec<&str> = BAD
        .iter()
        .map(|w| if w.contains("smaller than") { small } else { w })
        .collect();
    want.sort_unstable();
    assert_eq!(got, want);
}

/// The fixes of the small-hole finding of a part in the material `id`.
fn small_hole_fixes(b: &Brep, id: &str) -> Vec<String> {
    let s = Settings {
        material: id.to_string(),
        ..Settings::default()
    };
    let a = analyze("part", b, &s).expect("analyze");
    let small: Vec<Finding> = a
        .report
        .findings
        .into_iter()
        .filter(|f| f.rule_id == RULE && f.what.contains("smaller than"))
        .collect();
    assert_eq!(small.len(), 1, "{id}: one small hole");
    small[0].suggestions.iter().map(|g| g.fix.clone()).collect()
}

/// The fix of a 2 t finding asks for the 2 t hole, not the one thickness that the hole may
/// already have (CamCraftLabs#589, review of PR #1082).
#[test]
fn the_fix_of_a_small_hole_names_the_limit_of_the_material() {
    let one_t = "Make the hole at least as wide as the sheet is thick.";
    let two_t = "Make the hole at least twice as wide as the sheet is thick, the least pierced hole in alloy and stainless steel.";
    let laser = "Have the small hole drilled or laser cut instead of punched.";
    for id in ["stainless-304", "steel-4140"] {
        for part in ["sheet_holes_ok", "sheet_holes_bad"] {
            let got = small_hole_fixes(&load(part), id);
            assert_eq!(got, [two_t, laser], "{id} {part}");
        }
    }
    let got = small_hole_fixes(&load("sheet_holes_bad"), "aluminum-6061");
    assert_eq!(got, [one_t, laser]);
    // The fix says "twice": a material with another pierce_k needs its own fix text.
    for id in material::ids().expect("ids") {
        let (_, m) = material::lookup(&id).expect("material");
        assert!(m.pierce_k.is_none_or(|k| k == 2.0), "{id}: pierce_k");
    }
}
