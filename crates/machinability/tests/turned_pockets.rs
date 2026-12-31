//! A pocket or slot turned in its plate keeps its width, its depth and its findings
//! (CamCraftLabs#1253): the directions across a pocket floor come from the walls of the pocket
//! itself, not from the axes of the file, so a pocket turned against them is measured square to
//! its own walls and not along a slanted line. Provenance: our own geometry over the crate's own
//! analysis; the disc case is the one the review of CamCraftLabs#1217 measured.

#[path = "common/turned_parts.rs"]
mod parts;

use machinability::access;
use machinability::brep::Brep;
use machinability::geom::{Mesh, cross, dot, sub, unit};
use machinability::walls::{self, Floor};
use machinability::{Analysis, Settings, analyze};
use parts::{disc_with_flat_and_slot, plate_with_pocket};
use std::collections::BTreeMap;

/// The findings of one part: the rule, the severity, the sentence and the measure, with a count.
type Signature = Vec<(String, String, String, String)>;

/// The findings that do not name a place: the rule, the severity, the sentence and the measure.
/// MACH-ODD-ANGLE is left out on purpose: it reports the turn of a wall against the axes of the
/// file (CamCraftLabs#33), so a pocket turned 20 degrees in its plate rightly earns those notes
/// and a pocket turned 30 or 45 degrees does not (a standard cutter angle). They say nothing of
/// the width this issue measures.
fn signature(a: &Analysis) -> Signature {
    let mut m: BTreeMap<(String, String, String, String), usize> = BTreeMap::new();
    for f in &a.report.findings {
        if f.rule_id == "MACH-ODD-ANGLE" {
            continue;
        }
        *m.entry((
            f.rule_id.clone(),
            format!("{:?}", f.severity),
            f.what.clone(),
            f.why.measured.clone().unwrap_or_default(),
        ))
        .or_default() += 1;
    }
    m.into_iter()
        .map(|(k, n)| (k.0, k.1, k.2, format!("{} x{n}", k.3)))
        .collect()
}

/// The pocket floors of a part, with the default settings.
fn floors(b: &Brep) -> Vec<Floor> {
    let s = Settings::default();
    let mesh = Mesh::from_brep(b);
    let acc = access::compute(b, &mesh, &s);
    walls::pocket_floors(b, &mesh, &acc, &s)
}

/// CamCraftLabs#1253: a square pocket 22 x 22 x 9 turned 0, 20, 30 and 45 degrees in its plate
/// gives the same width, the same depth and the same findings at every turn. Before the fix the
/// width followed the turn (the review of CamCraftLabs#1217 measured 23.4 at 20 degrees, 25.4 at
/// 30 and 31.1 at 45 along the middle of the floor), because the directions across the floor were
/// the axes of the file.
#[test]
fn a_turned_square_pocket_keeps_its_width_depth_and_findings() {
    let mut base: Option<(f64, f64, Signature)> = None;
    for turn in [0.0, 20.0, 30.0, 45.0] {
        let b = plate_with_pocket(turn, 22.0, 22.0, 9.0, 20.0);
        let fl = floors(&b);
        assert_eq!(fl.len(), 1, "turn {turn}: {} floors", fl.len());
        let f = &fl[0];
        assert!(
            (f.width - 22.0).abs() < 0.05,
            "turn {turn}: width {}, expected 22.0",
            f.width
        );
        assert!(
            (f.depth - 9.0).abs() < 0.05,
            "turn {turn}: depth {}, expected 9.0",
            f.depth
        );
        let a = analyze("pocket", &b, &Settings::default()).expect("analysis");
        let sig = signature(&a);
        match &base {
            None => base = Some((f.width, f.depth, sig)),
            Some((w0, d0, sig0)) => {
                assert!(
                    (f.width - *w0).abs() < 1e-9 && (f.depth - *d0).abs() < 1e-9,
                    "turn {turn}: width {w} depth {d}, expected {w0} and {d0}",
                    w = f.width,
                    d = f.depth
                );
                assert_eq!(
                    &sig, sig0,
                    "turn {turn}: the findings differ from the turn of 0 degrees"
                );
            }
        }
    }
}

/// CamCraftLabs#1253, the fault itself: a slot 30 x 3 x 14 turned in its plate. Its depth over
/// width is 4.7, over the limit of 4, so MACH-DEEP-NARROW belongs to it at every turn, and the
/// 3 mm width is under the 6 mm tool, so MACH-SMALL-FEATURE belongs to it too. Before the fix a
/// slot turned 45 degrees was measured along a slanted line, 4.24 mm wide (the review of
/// CamCraftLabs#1217 measured this on a disc whose frame turned with its flat): the ratio fell to
/// 3.3, under the limit, and MACH-DEEP-NARROW was lost. A narrow turned pocket, missed.
#[test]
fn a_turned_slot_is_not_missed() {
    let mut base: Option<Vec<(String, String, String, String)>> = None;
    for turn in [0.0, 20.0, 30.0, 45.0] {
        let b = plate_with_pocket(turn, 30.0, 3.0, 14.0, 20.0);
        let fl = floors(&b);
        assert_eq!(fl.len(), 1, "turn {turn}: {} floors", fl.len());
        let f = &fl[0];
        assert!(
            (f.width - 3.0).abs() < 0.05,
            "turn {turn}: width {}, expected 3.0",
            f.width
        );
        assert!(
            (f.depth - 14.0).abs() < 0.05,
            "turn {turn}: depth {}, expected 14.0",
            f.depth
        );
        let a = analyze("slot", &b, &Settings::default()).expect("analysis");
        for rule in ["MACH-DEEP-NARROW", "MACH-SMALL-FEATURE"] {
            let n = a
                .report
                .findings
                .iter()
                .filter(|f| f.rule_id == rule)
                .count();
            assert_eq!(n, 1, "turn {turn}: {rule} lost");
        }
        let sig = signature(&a);
        match &base {
            None => base = Some(sig),
            Some(sig0) => assert_eq!(
                &sig, sig0,
                "turn {turn}: the findings differ from the turn of 0 degrees"
            ),
        }
    }
}

/// CamCraftLabs#1253, the case of the review of CamCraftLabs#1217: a disc 80 x 20 with one flat
/// (14 degrees of the rim) and a slot 30 x 3 x 14 along X. The slot is 3.0 mm wide and keeps its
/// MACH-DEEP-NARROW however the flat lies (0, 30, 45 and 60 degrees). A frame that turns with the
/// flat measures the slot along a slanted line otherwise: 4.24 mm at 45 degrees, and the
/// MACH-DEEP-NARROW is lost.
#[test]
fn a_slot_in_a_disc_keeps_its_width_and_deep_narrow_however_the_flat_lies() {
    for flat in [0.0, 30.0, 45.0, 60.0] {
        let b = disc_with_flat_and_slot(flat);
        let fl = floors(&b);
        assert_eq!(fl.len(), 1, "flat {flat}: {} floors", fl.len());
        let f = &fl[0];
        assert!(
            (f.width - 3.0).abs() < 0.01,
            "flat {flat}: width {}, expected 3.0",
            f.width
        );
        assert!(
            (f.depth - 14.0).abs() < 0.05,
            "flat {flat}: depth {}, expected 14.0",
            f.depth
        );
        let a = analyze("disc", &b, &Settings::default()).expect("analysis");
        let deep_narrow: Vec<_> = a
            .report
            .findings
            .iter()
            .filter(|f| f.rule_id == "MACH-DEEP-NARROW")
            .collect();
        assert_eq!(deep_narrow.len(), 1, "flat {flat}: MACH-DEEP-NARROW lost");
        assert!(
            deep_narrow[0].what.contains("3.0 mm wide"),
            "flat {flat}: the finding says {}",
            deep_narrow[0].what
        );
    }
}

/// The builders turn as they say: at 0 degrees the slot lies along X, and every plane face, the
/// flat of the disc too, has the normal of its own triangles.
#[test]
fn the_parts_of_these_tests_are_built_as_they_say() {
    let slot = plate_with_pocket(0.0, 30.0, 3.0, 14.0, 20.0);
    let floor = &slot.faces[6];
    assert!((slot.extent(floor, [1.0, 0.0, 0.0]) - 30.0).abs() < 1e-9);
    let turned = [0.0, 20.0, 30.0, 45.0].map(|t| plate_with_pocket(t, 30.0, 3.0, 14.0, 20.0));
    let discs = [0.0, 30.0, 45.0, 60.0].map(disc_with_flat_and_slot);
    for b in turned.iter().chain(&discs) {
        for f in b.faces.iter().filter(|f| f.kind == "plane") {
            let [p, q, r] = f.triangles[0].map(|i| f.vertices[i]);
            let n = unit(cross(sub(q, p), sub(r, p)));
            assert!(dot(n, f.normal) > 0.9999, "face {}: {n:?}", f.id);
        }
    }
}
