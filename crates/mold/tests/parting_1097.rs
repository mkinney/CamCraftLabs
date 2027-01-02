//! CamCraftLabs#1097: a bottom that is flat within its file's own tolerance is no undercut, and the
//! limit of a lower rounding made of flat facets. The cut rounding is in parting_split_1071.rs.
//! Provenance: our own geometry, meshed in support/rounded_block.rs; the cases are from the issue.

#[path = "support/rounded_block.rs"]
mod rounded_block;

use machinability::brep::Brep;
use machinability::geom::{V, cross, sub, unit};
use mold::{Check, Settings, check};
use rounded_block::{STEPS, block, cut_block};

fn run(b: &Brep, parting: Option<f64>) -> Check {
    let s = Settings {
        parting,
        material: "pp".to_string(),
        ..Settings::default()
    };
    check("part", b, &s).expect("check")
}

/// The faces with a finding of an undercut or a strip.
fn held(c: &Check) -> Vec<usize> {
    let mut ids: Vec<usize> = c
        .marks
        .iter()
        .filter(|m| m.rule_id == "MOLD-UNDERCUT" || m.rule_id == "MOLD-STRIP")
        .flat_map(|m| m.faces.clone())
        .collect();
    ids.sort_unstable();
    ids
}

/// The steep upper facets of a rounding made of flat ones read as drafted walls that lean outward,
/// and the plane goes to their top (CamCraftLabs#1670), as the one given by hand.
#[test]
fn a_rounding_of_flat_facets_raises_the_plane() {
    let cuts: Vec<usize> = (1..STEPS).collect();
    let b = cut_block(2.0, &[[5.0, 0.0], [4.0, 0.25], [4.0, 20.0]], "plane", &cuts);
    let c = run(&b, None);
    assert!((c.parting - 2.0).abs() < 1e-6, "{}", c.parting);
    assert!(held(&c).is_empty());
    assert!(held(&run(&b, Some(2.0))).is_empty());
}

/// The sharp-edged block with its bottom leaning up by `rise` mm toward +X, in a file whose faces
/// have the tolerance `tolerance`.
fn uneven(rise: f64, tolerance: f64) -> Brep {
    // The rounding is moved out into the plane of the walls. Its first row is 0.058 mm high, more
    // than any `rise` here, so no face folds over.
    let mut b = block(3.0, &[]);
    let lift = |p: V| -> V {
        let out = |x: f64| {
            if x.abs() > 16.9 { 20.0 * x.signum() } else { x }
        };
        let up = if p[2] < 1e-9 {
            rise * (out(p[0]) + 20.0) / 40.0
        } else {
            p[2]
        };
        [out(p[0]), out(p[1]), up]
    };
    for f in &mut b.faces {
        f.tolerance = tolerance;
        f.vertices = f.vertices.iter().map(|v| lift(*v)).collect();
        let sum = f.triangles.iter().fold([0.0; 3], |s, t| {
            let [p, q, r] = t.map(|i| f.vertices[i]);
            let n = cross(sub(q, p), sub(r, p));
            [s[0] + n[0], s[1] + n[1], s[2] + n[2]]
        });
        (f.kind, f.normal) = ("plane".to_string(), unit(sum));
    }
    for e in &mut b.edges {
        (e.a, e.b, e.mid) = (lift(e.a), lift(e.b), lift(e.mid));
    }
    b
}

/// Item 2: the file says that the bottom is flat within its tolerance, so it is flush with a plane
/// at the lowest point; a bottom that leans by more than that is an undercut, as before.
#[test]
fn a_bottom_flat_within_its_own_tolerance_is_no_undercut() {
    for (rise, tolerance, found) in [
        (0.0, 1e-7, false),
        (0.0005, 0.001, false),
        (0.0005, 0.01, false),
        (0.005, 0.005, false),
        (0.005, 0.01, false),
        (0.03, 0.1, false),
        (0.0005, 1e-7, true),
        (0.005, 1e-7, true),
        (0.005, 0.001, true),
        // It leans by more than 1 in 1000: not flat, whatever the tolerance.
        (0.05, 1.0, true),
    ] {
        let c = run(&uneven(rise, tolerance), Some(0.0));
        let name = format!("uneven by {rise}, tolerance {tolerance}");
        assert_eq!(!held(&c).is_empty(), found, "{name}: {:?}", held(&c));
        let flat = c
            .marks
            .iter()
            .any(|m| m.rule_id == "MOLD-DRAFT" && m.faces.contains(&8));
        assert!(!flat, "{name}: the bottom has a draft finding");
    }
}

/// A shallow recess in the bottom that widens upward has its floor within a coarse tolerance of the
/// plane, but does not touch it: at the plane the user gave it is a hook, whatever the tolerance.
#[test]
fn a_ledge_within_a_coarse_tolerance_of_the_plane_stays_found() {
    for tolerance in [1e-7, 0.01, 1.0] {
        let mut b = block(2.0, &[[8.0, 0.0], [9.0, 0.5], [0.0, 0.5]]);
        for f in &mut b.faces {
            f.tolerance = tolerance;
        }
        // Faces 12 to 15 are the floor of the recess.
        let held = held(&run(&b, Some(0.0)));
        assert!(
            held.iter().any(|f| (12..16).contains(f)),
            "{tolerance}: {held:?}"
        );
    }
}
