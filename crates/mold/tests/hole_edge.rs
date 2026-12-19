//! The web beside a hole (MOLD-HOLE-EDGE, CamCraftLabs#613) on the plate 60 x 40 x 2 mm with D8
//! holes: `hole_edge` (data/mold/parts, web 4 mm to the -X edge) and the parts of
//! data/mold/test-parts from tools/mold-parts/make_parts_hole_edge.py (web 8 mm to the edge, an
//! edge with draft, two holes 12 and 16 mm apart, a D8 and a D4 12 mm apart); `hole` has its web
//! of 11 mm.

mod common;

use common::data;
use findings::{Finding, Severity};
use machinability::brep::Brep;
use mold::{Check, Settings};

fn load(name: &str) -> Brep {
    let dir = if ["hole", "hole_edge"].contains(&name) {
        "parts"
    } else {
        "test-parts"
    };
    machinability::reader::load(&data(&format!("{dir}/{name}.brep.json"))).expect("part")
}

fn run(name: &str, s: &Settings) -> Check {
    mold::check(name, &load(name), s).expect("check")
}

fn glass() -> Settings {
    Settings {
        glass_filled: true,
        ..Settings::default()
    }
}

/// The wall faces of the holes of a part (its concave cylinders).
fn hole_faces(b: &Brep) -> Vec<usize> {
    b.faces
        .iter()
        .filter(|f| f.concave == Some(true))
        .map(|f| f.id)
        .collect()
}

/// The plate's -X side face.
fn minus_x(b: &Brep) -> usize {
    b.faces
        .iter()
        .find(|f| f.kind == "plane" && f.normal[0] < -0.99)
        .map(|f| f.id)
        .expect("a -X face")
}

fn of<'a>(c: &'a Check, rule: &str) -> Vec<(&'a Finding, &'a mold::check::Mark)> {
    c.report
        .findings
        .iter()
        .zip(&c.marks)
        .filter(|(f, _)| f.rule_id == rule)
        .collect()
}

fn edge(c: &Check) -> Vec<(&Finding, &mold::check::Mark)> {
    of(c, "MOLD-HOLE-EDGE")
}

fn listing(c: &Check) -> String {
    c.report
        .findings
        .iter()
        .map(|f| {
            format!(
                "{} {:?}: {} | {:?}",
                f.rule_id, f.severity, f.what, f.why.measured
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn a_web_of_half_a_diameter_to_the_edge_is_costly_in_a_glass_filled_plastic() {
    let c = run("hole_edge", &glass());
    let e = edge(&c);
    assert_eq!(e.len(), 1, "{}", listing(&c));
    let (f, m) = e[0];
    assert_eq!(f.severity, Severity::Costly);
    assert!(f.what.contains("hole D8.00"), "{}", f.what);
    assert!(f.what.contains("web of 4.00 mm to the edge"), "{}", f.what);
    assert_eq!(f.why.measured.as_deref(), Some("web 4.00 mm (0.50 x D)"));
    assert_eq!(f.why.limit.as_deref(), Some("8.00 mm or more (1 x D)"));
    // The panel marks the hole and the edge.
    let b = load("hole_edge");
    let mut want = hole_faces(&b);
    want.push(minus_x(&b));
    assert_eq!(m.faces, want);
    // The page is taken from the issue and not re-read (OPEN-HOLE-EDGE-PAGE): shown as unchecked.
    let doc = f.why.source.document.clone().unwrap_or_default();
    assert!(doc.contains("DARCOM-P 706-314"), "{doc}");
    assert!(doc.ends_with("(page not yet checked)"), "{doc}");
    assert!(f.suggestions[0].fix.contains("Move the hole"));
    assert!(f.suggestions[1].fix.contains("MOLD-THICK"));
    // The nominal wall is 2 mm, so MOLD-THICK takes a rim of up to 2 / 0.6 = 3.33 mm.
    assert!(f.why.text.contains("up to 3.33 mm"), "{}", f.why.text);
}

#[test]
fn a_glass_filled_grade_of_the_material_table_is_costly_without_the_flag() {
    for material in ["pa66-gf", "pa6-gf"] {
        let s = Settings {
            material: material.into(),
            ..Settings::default()
        };
        let c = run("hole_edge", &s);
        let e = edge(&c);
        assert_eq!(e.len(), 1, "{material}: {}", listing(&c));
        assert_eq!(e[0].0.severity, Severity::Costly, "{material}");
        assert!(
            !e[0].0.why.text.contains("unfilled"),
            "{material}: {}",
            e[0].0.why.text
        );
    }
}

#[test]
fn an_unfilled_grade_of_the_material_table_stays_a_note() {
    let s = Settings {
        material: "pa66".into(),
        ..Settings::default()
    };
    let c = run("hole_edge", &s);
    let e = edge(&c);
    assert_eq!(e.len(), 1, "{}", listing(&c));
    assert_eq!(e[0].0.severity, Severity::Note);
    assert!(e[0].0.why.text.contains("unfilled plastic"));
}

#[test]
fn the_same_web_is_a_note_in_an_unfilled_plastic() {
    let c = run("hole_edge", &Settings::default());
    let e = edge(&c);
    assert_eq!(e.len(), 1, "{}", listing(&c));
    assert_eq!(e[0].0.severity, Severity::Note);
    assert!(
        e[0].0.why.text.contains("unfilled plastic"),
        "{}",
        e[0].0.why.text
    );
}

#[test]
fn an_edge_with_draft_is_judged_by_its_thinnest_web() {
    // The sides lean in 2 degrees: the web is 4 mm at the bottom and 3.93 mm at the top.
    let c = run("hole_edge_draft", &glass());
    let e = edge(&c);
    assert_eq!(e.len(), 1, "{}", listing(&c));
    let (f, m) = e[0];
    assert!(f.what.contains("web of 3.93 mm to the edge"), "{}", f.what);
    let b = load("hole_edge_draft");
    let mut want = hole_faces(&b);
    want.push(minus_x(&b));
    assert_eq!(m.faces, want);
}

#[test]
fn a_web_of_one_diameter_to_the_edge_passes() {
    let c = run("hole_edge_far", &glass());
    assert!(edge(&c).is_empty(), "{}", listing(&c));
    let c = run("hole", &glass());
    assert!(edge(&c).is_empty(), "{}", listing(&c));
}

#[test]
fn two_holes_with_a_web_of_four_mm_are_a_finding() {
    let c = run("holes_close", &glass());
    let e = edge(&c);
    assert_eq!(e.len(), 1, "{}", listing(&c));
    let (f, m) = e[0];
    assert_eq!(f.severity, Severity::Costly);
    assert!(f.what.contains("web of 4.00 mm between them"), "{}", f.what);
    assert_eq!(m.faces, hole_faces(&load("holes_close")));
}

#[test]
fn a_notch_between_two_holes_leaves_no_web_to_report() {
    // The same two D8 holes as `holes_close`, 12 mm apart, but a through notch (x = -1..1, from
    // the +Y edge) lies between them: air, not a 4 mm web, faces each hole. No pair finding.
    let c = run("holes_notched", &glass());
    assert!(
        edge(&c)
            .iter()
            .all(|(f, _)| !f.what.contains("between them")),
        "{}",
        listing(&c)
    );
    // The solid twin still gives its finding.
    assert_eq!(edge(&run("holes_close", &glass())).len(), 1);
}

#[test]
fn a_web_off_the_line_of_the_face_normal_is_found() {
    // An inside corner of the outline 2 mm off the hole's centre line: hypot(5, 2) - 4.
    let c = run("hole_edge_step", &glass());
    let e = edge(&c);
    assert_eq!(e.len(), 1, "{}", listing(&c));
    assert!(
        e[0].0.what.contains("web of 1.39 mm to the edge"),
        "{}",
        e[0].0.what
    );
}

#[test]
fn a_slit_that_stops_beside_the_line_of_two_holes_gives_each_hole_its_web() {
    // Each hole has hypot(5.8, 0.5) - 4 to the end of the slit; the pair keeps its 4 mm.
    let c = run("holes_slit", &glass());
    let e = edge(&c);
    let to_edge = e
        .iter()
        .filter(|(f, _)| f.what.contains("web of 1.82 mm to the edge"))
        .count();
    assert_eq!(to_edge, 2, "{}", listing(&c));
}

#[test]
fn two_holes_sixteen_mm_apart_pass() {
    let c = run("holes_apart", &glass());
    assert!(edge(&c).is_empty(), "{}", listing(&c));
}

#[test]
fn two_holes_of_different_size_are_judged_by_the_larger() {
    // Web 6 mm: over the D4's 4 mm, under the D8's 8 mm.
    let c = run("holes_mixed", &glass());
    let e = edge(&c);
    assert_eq!(e.len(), 1, "{}", listing(&c));
    assert_eq!(
        e[0].0.why.limit.as_deref(),
        Some("8.00 mm or more (1 x D8.00)")
    );
}

#[test]
fn a_threaded_hole_needs_three_diameters() {
    // `hole_edge_far` passes at 1 x D; named threaded, its 8 mm web is under 3 x 8 = 24 mm.
    let b = load("hole_edge_far");
    let s = Settings {
        threaded_faces: hole_faces(&b),
        ..glass()
    };
    let c = mold::check("hole_edge_far", &b, &s).expect("check");
    let e = edge(&c);
    assert_eq!(e.len(), 1, "{}", listing(&c));
    let f = e[0].0;
    assert!(f.what.contains("web of 8.00 mm to the edge"), "{}", f.what);
    assert_eq!(f.why.limit.as_deref(), Some("24.00 mm or more (3 x D)"));
    assert!(f.why.text.contains("named as threaded"), "{}", f.why.text);
    // Two holes 16 mm apart: one of them threaded makes their 8 mm web too thin.
    let b = load("holes_apart");
    let s = Settings {
        threaded_faces: vec![hole_faces(&b)[0]],
        ..Settings::default()
    };
    let c = mold::check("holes_apart", &b, &s).expect("check");
    let pair: Vec<_> = edge(&c)
        .into_iter()
        .filter(|(f, _)| f.what.contains("between them"))
        .collect();
    assert_eq!(pair.len(), 1, "{}", listing(&c));
    assert_eq!(pair[0].0.severity, Severity::Note);
}

#[test]
fn a_threaded_face_that_is_no_hole_wall_is_refused() {
    let s = Settings {
        threaded_faces: vec![0],
        ..Settings::default()
    };
    let e = mold::check("hole_edge", &load("hole_edge"), &s).expect_err("refused");
    assert!(e.contains("threaded face F0"), "{e}");
}

#[test]
fn the_command_line_and_mcp_take_the_glass_fill_and_threaded_faces() {
    let mut s = Settings::default();
    let args: Vec<String> = ["--threaded", "F6,7"]
        .iter()
        .map(|x| x.to_string())
        .collect();
    let mut it = args.iter();
    let a = it.next().expect("arg");
    assert!(mold::render_cli::check_option(a, &mut it, &mut s).expect("ok"));
    assert_eq!(s.threaded_faces, vec![6, 7]);
    let flag = ["--glass-filled".to_string()];
    let mut it = flag.iter();
    let a = it.next().expect("arg");
    assert!(mold::render_cli::check_option(a, &mut it, &mut s).expect("ok"));
    assert!(s.glass_filled);
    let v = serde_json::json!({ "path": "", "glass_filled": true, "threaded_faces": [3] });
    let s = mold::mcp::settings_from(&v).expect("settings");
    assert!(s.glass_filled);
    assert_eq!(s.threaded_faces, vec![3]);
    let bad = serde_json::json!({ "path": "", "glass_filled": "yes" });
    assert!(mold::mcp::settings_from(&bad).is_err());
}
