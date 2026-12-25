//! A corner relief beside a hole (CamCraftLabs#1285): the wall that is left is measured over the
//! whole height of the pocket, so a hole is seen wherever it lies. The part is SolidCraft's own
//! (tools/solidcraft-parts/relief/cross_hole.json): a pocket 20 x 20 and 20 mm deep with its floor
//! at z 10, and a 4 mm hole along X behind the wall y = 10. The other places of the hole are the
//! same part with the points of the hole moved.
//! Provenance: our own code; the walls that are left follow from the plane geometry.

mod relief_parts;

use machinability::brep::Brep;
use machinability::geom::V;
use machinability::relief::{self, Options, Plan, Shape};
use machinability_plugin::relieve::{self, Start};
use relief_parts::{plan, start, step, targets};

/// The radius of the reliefs and of the hole, mm.
const R: f64 = 3.9;
const HOLE: f64 = 2.0;
/// The axis of the hole of the stored part.
const Y: f64 = 13.2;
const Z: f64 = 17.5;

/// How far a relief goes past the wall that it is cut into, mm.
fn past(shape: Shape) -> f64 {
    match shape {
        Shape::Diagonal => R - R / 2.0_f64.sqrt(),
        Shape::Side => R,
    }
}

/// The part with each point of its hole moved by `to`.
fn moved(p: &Start, to: impl Fn(V) -> V) -> Brep {
    let mut brep = p.brep.clone();
    let hole: Vec<_> = brep
        .faces
        .iter_mut()
        .filter(|f| f.kind == "cylinder")
        .collect();
    assert!(!hole.is_empty(), "the part has its hole");
    for f in hole {
        f.vertices.iter_mut().for_each(|v| *v = to(*v));
    }
    brep
}

fn plan_of(p: &Start, brep: &Brep, shape: Shape) -> Plan {
    relief::plan_targets(brep, &targets(p), &Options::new(shape), &p.s).expect("plan")
}

/// The corners at y = 10 are left with `why`, the two at y = -10 are relieved.
fn only_the_far_corners(got: &Plan, why: &[&str], what: &str) {
    assert_eq!((got.reliefs.len(), got.left.len()), (2, 2), "{what}");
    assert!(got.reliefs.iter().all(|r| r.at[1] < 0.0), "{what}");
    for l in &got.left {
        assert!(why.iter().any(|w| l.why.contains(w)), "{what}: {}", l.why);
    }
}

#[test]
fn the_corners_beside_a_cross_hole_are_left_and_the_others_relieved() {
    let p = start("cross_hole");
    for (shape, why) in [
        // 0.06 mm by geometry; the flats of the hole in the mesh lie up to 0.02 mm farther away.
        (Shape::Diagonal, "would leave 0.08 mm of wall"),
        (Shape::Side, "would open the pocket"),
    ] {
        let got = plan(&p, Options::new(shape));
        only_the_far_corners(&got, &[why], shape.id());
        // SolidCraft cut the two others, and the check takes the part.
        let after = step(&format!("cross_hole-{}", shape.id()));
        let o = relieve::check(&p, &got.reliefs, &after).expect("the check passes");
        assert_eq!((o.corners, o.new.len()), (2, 0), "{}", shape.id());
    }
}

/// From just over the floor to just under the top, by steps that meet no fixed set of heights.
#[test]
fn a_hole_is_seen_at_every_height() {
    let p = start("cross_hole");
    for shape in [Shape::Diagonal, Shape::Side] {
        for k in 0..=22 {
            let z = 12.1 + 0.717 * f64::from(k);
            for wall in [-0.5, 0.06, 0.3, 0.7, 1.5, 1.8] {
                let y = 10.0 + past(shape) + wall + HOLE;
                let brep = moved(&p, |v| [v[0], v[1] - Y + y, v[2] - Z + z]);
                let got = plan_of(&p, &brep, shape);
                let what = format!("{shape:?}, hole at z {z:.2}, wall {wall}");
                if wall > 1.7 {
                    // 20 mm deep and 12 times the wall at most: 1.67 mm is enough.
                    assert_eq!((got.reliefs.len(), got.left.len()), (4, 0), "{what}");
                } else if wall < 0.0 {
                    only_the_far_corners(&got, &["would open the pocket"], &what);
                } else {
                    only_the_far_corners(&got, &["of wall, below the thin-wall limits"], &what);
                }
            }
        }
    }
}

/// A hole that comes through the wall into the pocket, beside the corner at x = 10.
#[test]
fn a_hole_through_the_cut_wall_needs_its_room_beside_the_relief() {
    let p = start("cross_hole");
    // The end of the diagonal cut in the wall.
    let end = 10.0 - 2.0_f64.sqrt() * R;
    for z in [15.0, 17.5, 22.5, 26.3] {
        for (beside, want) in [
            (-3.0, Some("would open the pocket")),
            (0.3, Some("below the thin-wall limits")),
            (0.8, Some("below the thin-wall limits")),
            (1.2, None),
        ] {
            let x = end - beside - HOLE;
            // The hole turned to run along Y, from the wall to the outside.
            let brep = moved(&p, |v| {
                [x - (v[1] - Y), 10.0 + (v[0] + 30.0) / 4.0, v[2] - Z + z]
            });
            let got = plan_of(&p, &brep, Shape::Diagonal);
            let near: Vec<_> = got.left.iter().filter(|l| l.at[0] > 0.0).collect();
            let what = format!("hole at x {x:.2}, z {z}");
            match want {
                Some(why) => {
                    assert_eq!(near.len(), 1, "{what}");
                    assert!(near[0].at[1] > 0.0, "{what}");
                    assert!(near[0].why.contains(why), "{what}: {}", near[0].why);
                }
                None => assert!(near.is_empty(), "{what}: {near:?}"),
            }
        }
    }
}
