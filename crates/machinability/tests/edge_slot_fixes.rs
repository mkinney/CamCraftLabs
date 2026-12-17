//! The chamfer and widen-slot fixes (CamCraftLabs#573) on test parts: the plan of each fix, the
//! part after it (data/machinability/fixes/, written by tools/step-reader/make_parts_plain6.py)
//! rated again with the finding gone and the volume the fix said, and the refusals with their
//! reasons.

mod common;

use common::data;
use machinability::analysis::Analysis;
use machinability::brep::Brep;
use machinability::geom::Mesh;
use machinability::holefix::{self, Action, DEEP_NARROW, EDGE_ROUND, SMALL_RADIUS};
use machinability::{Settings, analyze, chamferfix, reader, slotfix};
use serde_json::json;
use std::f64::consts::{FRAC_PI_2, PI};

fn rated(path: &str, s: &Settings) -> (Brep, Analysis) {
    let b = reader::load(&data(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
    let a = analyze(path, &b, s).unwrap_or_else(|e| panic!("{path}: {e}"));
    (b, a)
}

fn numbers(a: &Analysis, rule: &str) -> Vec<usize> {
    a.report
        .findings
        .iter()
        .enumerate()
        .filter(|(_, f)| f.rule_id == rule)
        .map(|(i, _)| i + 1)
        .collect()
}

fn number(a: &Analysis, rule: &str, needle: &str) -> usize {
    let got: Vec<usize> = numbers(a, rule)
        .into_iter()
        .filter(|n| a.report.findings[n - 1].what.contains(needle))
        .collect();
    assert_eq!(got.len(), 1, "{rule} {needle}: {:#?}", a.report.findings);
    got[0]
}

#[test]
fn each_fix_is_offered_on_its_own_rule() {
    assert_eq!(holefix::actions_for(EDGE_ROUND), vec![Action::Chamfer]);
    assert_eq!(holefix::actions_for(DEEP_NARROW), vec![Action::Widen]);
    assert_eq!(Action::parse("chamfer-edge"), Some(Action::Chamfer));
    assert_eq!(Action::parse("widen-slot"), Some(Action::Widen));
}

#[test]
fn the_cutter_is_the_smallest_common_one_that_clears_the_ratio() {
    let c = slotfix::cutter_for(3.0, 18.05, 4.0).expect("cutter");
    assert!((c.d - 4.7625).abs() < 1e-9 && c.name == "3/16 in", "{c:?}");
    let c = slotfix::cutter_for(3.0, 20.05, 4.0).expect("cutter");
    assert_eq!((c.d, c.name.as_str()), (6.0, "D6"));
    // Always wider than the slot, even when the slot is shallow.
    let c = slotfix::cutter_for(6.0, 1.0, 4.0).expect("cutter");
    assert!((c.d - 6.35).abs() < 1e-9, "{c:?}");
    assert_eq!(slotfix::cutter_for(3.0, 200.0, 4.0), None);
    let all = slotfix::cutters();
    assert!(all.windows(2).all(|w| w[0].d <= w[1].d));
}

#[test]
fn a_round_edge_becomes_a_chamfer_and_its_finding_is_gone_after_rate_again() {
    let s = Settings::default();
    let (b, before) = rated("parts/edge_round.brep.json", &s);
    let n = number(&before, EDGE_ROUND, "R7.00 mm round");
    let bevel = chamferfix::bevel(&b, &before, n, &s).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        (bevel.radius, bevel.tool, bevel.from.as_str()),
        (7.0, 90.0, "top")
    );
    let segment = 49.0 * (PI / 4.0 - 0.5) * 40.0;
    assert!((bevel.removed - segment).abs() < 1e-6, "{bevel:?}");
    assert!((bevel.removed_most - segment).abs() < 1e-6, "{bevel:?}");
    let e = chamferfix::bevel_edit(
        &bevel,
        &json!(4),
        "Fillet2",
        &json!({"edges": [[30, 0, 12]]}),
    );
    assert_eq!(e.commands.len(), 1);
    let c = &e.commands[0];
    assert_eq!(c["command"], "timeline.redefine");
    assert_eq!(c["params"]["feature"], 4);
    assert_eq!(c["params"]["command"], "solid.chamfer");
    assert_eq!(c["params"]["params"]["distance"], 7.0);
    assert_eq!(c["params"]["params"]["edges"], json!([[30, 0, 12]]));
    assert!(
        e.text.contains("45 deg chamfer, 7.00 mm each way"),
        "{}",
        e.text
    );

    // Rate again: the part as the fix leaves it.
    let (_, after) = rated("fixes/edge_round_chamfered.brep.json", &s);
    assert_eq!(
        numbers(&after, EDGE_ROUND).len(),
        1,
        "{:#?}",
        after.report.findings
    );
    assert!(
        after
            .report
            .findings
            .iter()
            .all(|f| !f.what.contains("R7.00"))
    );
    // The chamfer is a 90 degree chamfer mill's: a tool line, no finding.
    assert_eq!(after.tools.len(), 2, "{:#?}", after.tools);
    let grown = after.volume - before.volume;
    assert!((grown + segment).abs() < 0.5, "{grown}");
    let o = holefix::accept(&e, &before, &after, grown, 0.5).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(o.gone.len(), 1, "{o:?}");
    assert!(o.new.is_empty(), "{o:?}");
    // The unchanged part fails the check: the finding is still there.
    let why = holefix::accept(&e, &before, &before, 0.0, 0.5)
        .err()
        .unwrap_or_default();
    assert!(why.contains("still finds MACH-EDGE-ROUND"), "{why}");
}

#[test]
fn a_chamfer_is_refused_on_an_inside_radius_and_says_why() {
    let s = Settings {
        directions: machinability::settings::six_axes(),
        ..Settings::default()
    };
    let (b, a) = rated("solidcraft/deep_slot.brep.json", &s);
    let n = numbers(&a, SMALL_RADIUS)[0];
    let why = chamferfix::bevel(&b, &a, n, &s).err().unwrap_or_default();
    assert!(
        why.contains("is MACH-SMALL-RADIUS; this fix is for MACH-EDGE-ROUND only"),
        "{why}"
    );
    let offers = holefix::offers(&b, &a, &s);
    assert!(offers.iter().all(|o| o.action != Action::Chamfer));
}

#[test]
fn the_rating_offers_the_chamfer_with_what_it_does() {
    let s = Settings::default();
    let (b, a) = rated("parts/edge_round.brep.json", &s);
    let offers = holefix::offers(&b, &a, &s);
    let chamfers: Vec<_> = offers
        .iter()
        .filter(|o| o.action == Action::Chamfer)
        .collect();
    assert_eq!(chamfers.len(), 2, "{offers:?}");
    assert!(chamfers.iter().all(|o| o.ok), "{offers:?}");
    assert!(
        chamfers
            .iter()
            .any(|o| o.text.contains("R3.17 round made a 45 deg chamfer")),
        "{offers:?}"
    );
}

#[test]
fn a_deep_groove_is_widened_to_a_common_cutter_and_its_finding_is_gone_after_rate_again() {
    let s = Settings::default();
    let (b, before) = rated("fixes/deep_groove.brep.json", &s);
    let n = number(&before, DEEP_NARROW, "mm deep and 3.0 mm wide");
    let e = holefix::plan(&b, &before, &Mesh::from_brep(&b), n, Action::Widen, &s)
        .unwrap_or_else(|e| panic!("{e}"));
    let delta = (4.7625 - 3.0) / 2.0;
    assert_eq!(e.commands[0]["command"], "solid.offset_face");
    let p = &e.commands[0]["params"];
    assert!(
        (p["distance"].as_f64().unwrap_or(0.0) + delta).abs() < 1e-9,
        "{p}"
    );
    assert_eq!(p["faces"].as_array().map(Vec::len), Some(2), "{p}");
    let expected = 2.0 * 18.0 * 40.0 * delta;
    assert!(
        (e.volume_change + expected).abs() < 1e-6,
        "{}",
        e.volume_change
    );
    assert!(
        e.text.contains("made 4.76 mm wide for a 3/16 in end mill"),
        "{}",
        e.text
    );

    let (_, after) = rated("fixes/deep_groove_widened.brep.json", &s);
    assert!(
        numbers(&after, DEEP_NARROW).is_empty(),
        "{:#?}",
        after.report.findings
    );
    let grown = after.volume - before.volume;
    let o = holefix::accept(&e, &before, &after, grown, 0.5).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(o.rule, DEEP_NARROW);
    assert!(o.gone.iter().any(|l| l.rule_id == DEEP_NARROW), "{o:?}");
    let why = holefix::accept(&e, &before, &before, 0.0, 0.5)
        .err()
        .unwrap_or_default();
    assert!(why.contains("still finds MACH-DEEP-NARROW"), "{why}");
}

#[test]
fn a_slot_with_round_ends_grows_its_ends_too() {
    let s = Settings::default();
    let (b, a) = rated("solidcraft/deep_slot.brep.json", &s);
    let n = numbers(&a, DEEP_NARROW)[0];
    let e = holefix::plan(&b, &a, &Mesh::from_brep(&b), n, Action::Widen, &s)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(e.text.contains("for a D6 end mill"), "{}", e.text);
    // 24 x 3 slot, R1.45 ends, 20 deep, every wall moved back 1.5 mm: the perimeter times the
    // offset, and the four quarter arcs together pi d^2 more, all times the depth.
    let (r, d, h) = (1.45, 1.5, 20.0);
    let perimeter = 2.0 * (24.0 - 2.0 * r) + 2.0 * (3.0 - 2.0 * r) + 2.0 * PI * r;
    let expected = h * (perimeter * d + PI * d * d);
    assert!(
        (e.volume_change + expected).abs() < 0.01 * expected,
        "{} vs {expected}",
        e.volume_change
    );
}

#[test]
fn a_groove_near_the_side_has_no_room_and_says_why() {
    let s = Settings::default();
    let (b, a) = rated("fixes/deep_groove_edge.brep.json", &s);
    let n = numbers(&a, DEEP_NARROW)[0];
    let why = holefix::plan(&b, &a, &Mesh::from_brep(&b), n, Action::Widen, &s)
        .err()
        .unwrap_or_default();
    assert!(why.contains("no room to widen"), "{why}");
    assert!(why.contains("is 1.50 mm thick"), "{why}");
    let offers = holefix::offers(&b, &a, &s);
    let widen = offers
        .iter()
        .find(|o| o.action == Action::Widen)
        .expect("offer");
    assert!(
        !widen.ok && widen.text.contains("no room to widen"),
        "{widen:?}"
    );
    // Another rule's row is refused with the rule named.
    let other = a
        .report
        .findings
        .iter()
        .position(|f| f.rule_id != DEEP_NARROW)
        .map(|i| i + 1);
    if let Some(m) = other {
        let why = holefix::plan(&b, &a, &Mesh::from_brep(&b), m, Action::Widen, &s)
            .err()
            .unwrap_or_default();
        assert!(
            why.contains("this fix is for MACH-DEEP-NARROW only"),
            "{why}"
        );
    }
}

/// The face ids of the part's convex rounds, for a test that bends them.
fn round_faces(b: &Brep) -> Vec<usize> {
    machinability::edgegeo::rounds(b)
        .iter()
        .map(|r| r.face)
        .collect()
}

#[test]
fn a_chamfer_is_refused_on_a_round_whose_faces_are_not_square_and_says_the_angle() {
    let s = Settings::default();
    let (mut b, a) = rated("parts/edge_round.brep.json", &s);
    let n = number(&a, EDGE_ROUND, "R7.00 mm round");
    // Squash the round to 0.8 of its arc: its faces now meet at 108 degrees, not 90.
    let ids = round_faces(&b);
    for f in b.faces.iter_mut().filter(|f| ids.contains(&f.id)) {
        f.area *= 0.8;
    }
    let why = chamferfix::bevel(&b, &a, n, &s).err().unwrap_or_default();
    assert!(why.contains("its faces meet at 108"), "{why}");
    assert!(why.contains("not 90"), "{why}");
    assert!(why.contains("fits a square edge only"), "{why}");
}

#[test]
fn a_chamfer_is_refused_on_a_round_that_turns_a_corner_and_says_why() {
    let s = Settings::default();
    let (mut b, a) = rated("parts/edge_round.brep.json", &s);
    let n = number(&a, EDGE_ROUND, "R7.00 mm round");
    // The same face as a torus: its radius is only estimated from the mesh, it has no axis. The
    // test part's own mesh is too coarse to estimate from, so give the face a fine mesh of the
    // same R7 quarter round (6 steps across, 4 along 40 mm, outward normals).
    let (r, nu, nv) = (7.0_f64, 6_usize, 4_usize);
    let mut vertices = Vec::new();
    for j in 0..=nv {
        for i in 0..=nu {
            let t = FRAC_PI_2 * i as f64 / nu as f64;
            vertices.push([40.0 * j as f64 / nv as f64, r * t.cos(), r * t.sin()]);
        }
    }
    let at = |i: usize, j: usize| j * (nu + 1) + i;
    let mut triangles = Vec::new();
    for j in 0..nv {
        for i in 0..nu {
            triangles.push([at(i, j), at(i + 1, j), at(i, j + 1)]);
            triangles.push([at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)]);
        }
    }
    let ids = round_faces(&b);
    for f in b.faces.iter_mut().filter(|f| ids.contains(&f.id)) {
        f.kind = "torus".into();
        f.axis = None;
        f.radius = None;
        f.vertices = vertices.clone();
        f.triangles = triangles.clone();
    }
    let why = chamferfix::bevel(&b, &a, n, &s).err().unwrap_or_default();
    assert!(why.contains("a torus or sphere face"), "{why}");
    assert!(
        why.contains("only a straight round edge is made a chamfer here"),
        "{why}"
    );
}

#[test]
fn a_chamfer_is_refused_when_no_tool_direction_meets_it_and_says_why() {
    let s = Settings::default();
    let (b, a) = rated("parts/edge_round.brep.json", &s);
    let n = number(&a, EDGE_ROUND, "R7.00 mm round");
    let none = Settings {
        directions: Vec::new(),
        ..Settings::default()
    };
    let why = chamferfix::bevel(&b, &a, n, &none)
        .err()
        .unwrap_or_default();
    assert!(
        why.contains("no tool direction meets the chamfer at a stock chamfer-tool angle"),
        "{why}"
    );
}
