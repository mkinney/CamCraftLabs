//! The pieces of one cone that are found as chamfers are one finding (CamCraftLabs#1651): the
//! countersink of these tests, split by circles, by straight lines or by both, says what it says in
//! one face, in whatever order the file lists its faces. Narrow rings of other parts can be missed
//! (CamCraftLabs#1735).
//! Provenance: our own part, a D40 block 12 mm high with the D10 hole of the issue and its 77 degree
//! countersink to D16: 3 / sin(38.5) = 4.8 mm wide, and pi (5 + 8) = 40.8 mm long.

#[path = "chamfer_parts/solid.rs"]
mod solid;
#[allow(dead_code)]
mod stepgen;

use machinability::brep::Face;
use machinability::chamfers::{self, RULE};
use machinability::geom::Mesh;
use machinability::{Analysis, Settings, access, analyze, rules};
use machinability_web::step;
use solid::{Sector, solid};
use stepgen::halves::turned_in_halves;
use stepgen::turned::turned;

const WHOLE: &[Sector] = &[(0, 4)];
const HALVES: &[Sector] = &[(0, 2), (2, 2)];
/// Halves whose seams lie 90 degrees from those of [`HALVES`].
const TURNED: &[Sector] = &[(1, 2), (3, 2)];

/// The height of a cone of `angle` degrees between two radii.
fn deep(angle: f64, from: f64, to: f64) -> f64 {
    (from - to) / (angle / 2.0).to_radians().tan()
}

/// The block with a countersink of `angle` degrees from the radius `wide` down to the D10 hole, in
/// one ring for each of `rings`: the radius at its lower end and its sectors.
fn block(
    angle: f64,
    wide: f64,
    rings: &[(f64, &[Sector])],
    quarters: usize,
    reversed: bool,
) -> Analysis {
    let tall = 12.0;
    let mut line = vec![(20.0, 0.0), (20.0, tall), (wide, tall)];
    line.extend(
        rings
            .iter()
            .map(|(r, _)| (*r, tall - deep(angle, wide, *r))),
    );
    line.push((5.0, 0.0));
    let sectors = |i: usize| match i.checked_sub(2).and_then(|k| rings.get(k)) {
        Some((_, s)) => s.to_vec(),
        None => vec![(0, quarters)],
    };
    read(&solid(&line, quarters, &sectors, reversed))
}

fn read(text: &str) -> Analysis {
    let b = step::read(text).expect("the part");
    assert!(b.volume > 0.0);
    analyze("chamfer_parts", &b, &Settings::default()).expect("the analysis")
}

/// What the one countersink finding says and how many faces it marks.
fn one(a: &Analysis) -> (String, usize) {
    let all = a.report.findings.iter().zip(&a.marks);
    let mut mine = all.filter(|(f, _)| f.rule_id == RULE);
    let (f, m) = mine.next().expect("a finding");
    assert!(mine.next().is_none(), "one finding");
    (f.what.clone(), m.faces.len())
}

/// The 77 degree countersink of the issue in `rings`.
fn issue(rings: &[(f64, &[Sector])], reversed: bool) -> (String, usize) {
    one(&block(77.0, 8.0, rings, 4, reversed))
}

/// The countersink in one face, as on `main`.
fn in_one_face() -> String {
    let (what, faces) = issue(&[(5.0, WHOLE)], false);
    assert!(what.contains("4.8 mm wide"), "{what}");
    assert!(what.contains("40.8 mm long"), "{what}");
    assert_eq!(faces, 1);
    what
}

#[test]
fn one_face_keeps_its_size() {
    in_one_face();
}

#[test]
fn a_circular_seam_halfway_changes_nothing() {
    let found = issue(&[(6.5, WHOLE), (5.0, WHOLE)], false);
    assert_eq!(found, (in_one_face(), 2));
}

#[test]
fn a_ring_in_one_arc_or_two_changes_nothing() {
    // The writers of the other tests: each circle in one edge, and each round face in halves.
    let z = |r: f64| 12.0 - deep(77.0, 8.0, r);
    let line = [
        (20.0, 0.0),
        (20.0, 12.0),
        (8.0, 12.0),
        (6.5, z(6.5)),
        (5.0, z(5.0)),
        (5.0, 0.0),
    ];
    assert_eq!(one(&read(&turned(&line))), (in_one_face(), 2));
    assert_eq!(one(&read(&turned_in_halves(&line))), (in_one_face(), 4));
}

#[test]
fn two_circular_seams_change_nothing() {
    let found = issue(&[(7.0, WHOLE), (6.0, WHOLE), (5.0, WHOLE)], false);
    assert_eq!(found, (in_one_face(), 3));
}

#[test]
fn a_circular_seam_and_two_halves_change_nothing() {
    let found = issue(&[(6.5, HALVES), (5.0, HALVES)], false);
    assert_eq!(found, (in_one_face(), 4));
}

#[test]
fn seams_that_do_not_meet_change_nothing() {
    let found = issue(&[(7.5, HALVES), (5.0, TURNED)], false);
    assert_eq!(found, (in_one_face(), 4));
    let found = issue(&[(7.5, WHOLE), (5.0, HALVES)], false);
    assert_eq!(found, (in_one_face(), 3));
}

#[test]
fn the_order_of_the_faces_changes_nothing() {
    for rings in [
        &[(7.5, WHOLE), (5.0, WHOLE)][..],
        &[(6.5, HALVES), (5.0, TURNED)],
    ] {
        let (what, faces) = issue(rings, true);
        assert_eq!(what, in_one_face());
        assert_eq!(faces, rings.iter().map(|r| r.1.len()).sum::<usize>());
    }
}

#[test]
fn a_cone_with_a_quarter_missing_is_three_quarters_as_long() {
    let whole: &[Sector] = &[(0, 3)];
    let split: &[Sector] = &[(0, 1), (1, 2)];
    let at = |rings: &[(f64, &[Sector])]| one(&block(77.0, 8.0, rings, 3, false));
    let (what, _) = at(&[(5.0, whole)]);
    assert!(what.contains("4.8 mm wide"), "{what}");
    assert!(what.contains("30.6 mm long"), "{what}");
    assert_eq!(at(&[(5.0, split)]), (what.clone(), 2));
    assert_eq!(at(&[(6.5, whole), (5.0, whole)]), (what.clone(), 2));
    assert_eq!(at(&[(7.0, split), (5.0, split)]), (what, 4));
}

#[test]
fn a_stock_countersink_in_rings_is_one_tool_line_of_the_whole_size() {
    let tool = |rings: &[(f64, &[Sector])]| {
        let a = block(90.0, 8.0, rings, 4, false);
        let mut mine = a.tools.into_iter().filter(|t| t.rule_id == RULE);
        let t = mine.next().expect("a tool line");
        assert!(mine.next().is_none(), "one tool line");
        t
    };
    for rings in [
        &[(5.0, WHOLE)][..],
        &[(6.5, WHOLE), (5.0, WHOLE)],
        &[(7.0, HALVES), (5.0, TURNED)],
    ] {
        let t = tool(rings);
        assert!(t.text.contains("4.2 mm wide"), "{}", t.text);
        assert!(t.text.contains("40.8 mm long"), "{}", t.text);
        assert_eq!(
            t.faces.len(),
            rings.iter().map(|r| r.1.len()).sum::<usize>()
        );
    }
}

/// How many findings and tool lines of the rule there are.
fn count(a: &Analysis) -> usize {
    let hits = a.report.findings.iter().filter(|f| f.rule_id == RULE);
    hits.count() + a.tools.iter().filter(|t| t.rule_id == RULE).count()
}

#[test]
fn rings_too_wide_together_for_a_chamfer_tool_are_judged_each_for_itself() {
    // 10 / sin(50) = 13.05 mm wide, more than the widest tool (12.7); each ring alone is less. No one
    // finding can stand for the two, so each keeps its own, as on `main`.
    let tools = |rings: &[(f64, &[Sector])]| count(&block(100.0, 15.0, rings, 4, false));
    assert_eq!(tools(&[(5.0, WHOLE)]), 0);
    assert_eq!(tools(&[(10.0, WHOLE), (5.0, WHOLE)]), 2);
    assert_eq!(tools(&[(11.0, WHOLE), (8.0, WHOLE), (5.0, WHOLE)]), 3);
}

#[test]
fn the_point_of_a_drill_is_no_chamfer_in_rings_either() {
    // A D10 blind hole with the 118 degree point of its drill, and with one of 77 degrees.
    for angle in [118.0, 77.0] {
        let z = |r: f64| 12.0 - 5.0 + deep(angle, r, 5.0);
        let (top, tip) = (z(5.0), z(0.0));
        let whole = [(20.0, -8.0), (20.0, 12.0), (5.0, 12.0), (5.0, top)];
        for rings in [&[(0.0, tip)][..], &[(2.5, z(2.5)), (0.0, tip)]] {
            let mut line = whole.to_vec();
            line.extend(rings);
            line.push((0.0, -8.0));
            let a = read(&solid(&line, 4, &|_| WHOLE.to_vec(), false));
            assert_eq!(count(&a), 0, "{angle} degrees in {} rings", rings.len());
            // No common drill has a point of 77 degrees: that is said of the whole end.
            let odd = a.report.findings.iter().zip(&a.marks);
            let mut odd = odd.filter(|(f, _)| f.rule_id == "MACH-HOLE-POINT");
            let marked = odd.next().map(|(_, m)| m.faces.len());
            assert_eq!(marked, (angle == 77.0).then_some(rings.len()));
            assert!(odd.next().is_none());
        }
    }
}

#[test]
fn the_step_of_a_larger_drill_is_no_countersink_in_rings_either() {
    // A D16 hole to 5 mm over the D10 hole, with the 118 degree point of its drill between them.
    let z = |r: f64| 7.0 - deep(118.0, 8.0, r);
    for middle in [&[][..], &[(6.5, z(6.5))]] {
        let mut line = vec![(20.0, 0.0), (20.0, 12.0), (8.0, 12.0), (8.0, 7.0)];
        line.extend(middle);
        line.extend([(5.0, z(5.0)), (5.0, 0.0)]);
        let a = read(&solid(&line, 4, &|_| WHOLE.to_vec(), false));
        assert_eq!(count(&a), 0, "{} seams", middle.len());
    }
}

#[test]
fn rings_with_a_covered_one_between_them_are_judged_each_for_itself() {
    // A flat ring 2 mm over the block hides the middle one of three rings from the tool: the other
    // two are no band together, and each is said as on `main`.
    let z = |r: f64| 12.0 - deep(77.0, 8.0, r);
    let line = [
        (20.0, 0.0),
        (20.0, 12.0),
        (8.0, 12.0),
        (7.0, z(7.0)),
        (6.0, z(6.0)),
        (5.0, z(5.0)),
        (5.0, 0.0),
    ];
    let mut b = step::read(&turned(&line)).expect("the part");
    let steps = 90;
    let around = (0..steps).flat_map(|i| {
        let t = (i as f64 * 4.0).to_radians();
        [5.99, 7.01].map(|r| [r * t.cos(), r * t.sin(), 14.0])
    });
    let triangles = (0..steps).flat_map(|i| {
        let (k, n) = (2 * i, 2 * ((i + 1) % steps));
        [[k, n + 1, k + 1], [k, n, n + 1]]
    });
    b.faces.push(Face {
        id: b.faces.len(),
        kind: "plane".into(),
        area: 40.0,
        normal: [0.0, 0.0, -1.0],
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        vertices: around.collect(),
        triangles: triangles.collect(),
    });
    let s = Settings::default();
    let acc = access::compute(&b, &Mesh::from_brep(&b), &s);
    let cones: Vec<usize> = b
        .faces
        .iter()
        .filter(|f| f.kind == "cone")
        .map(|f| f.id)
        .collect();
    let reached: Vec<bool> = cones.iter().map(|f| acc.face_reach(*f, 0) > 0.5).collect();
    assert_eq!(reached, [true, false, true]);
    let found = chamfers::check(&rules::rules().expect("the rules"), &b, &acc, &[0], &s);
    let said = found
        .hits
        .iter()
        .map(|h| (h.faces.clone(), &h.finding.what));
    let said: Vec<_> = said.collect();
    assert_eq!(said.len(), 2);
    // 1 / sin(38.5) = 1.6 mm wide; pi (8 + 7) and pi (6 + 5) long.
    for ((faces, what), (face, long)) in said.iter().zip([(cones[0], "47.1"), (cones[2], "34.6")]) {
        assert_eq!(faces, &[face]);
        assert!(what.contains("1.6 mm wide"), "{what}");
        assert!(what.contains(&format!("{long} mm long")), "{what}");
    }
}
