//! CamCraftLabs#971: a real undercut on a curved face stays found when it is smaller than the
//! sampling spacing (1 mm by default), whatever point the face's one normal was taken at.
//! Provenance: our own geometry, a ball meshed here; the case is from the review of the pull
//! request.

use machinability::brep::{Brep, Face};
use std::f64::consts::PI;

/// A closed ball of radius `r` as one face of kind `kind` whose single normal is `normal`:
/// `around` triangles round it, `down` from pole to pole.
fn ball(r: f64, kind: &str, normal: [f64; 3], around: usize, down: usize) -> Brep {
    let mut vertices = Vec::new();
    for j in 0..=down {
        for i in 0..around {
            let (a, b) = (
                PI * j as f64 / down as f64,
                2.0 * PI * i as f64 / around as f64,
            );
            vertices.push([r * a.sin() * b.cos(), r * a.sin() * b.sin(), r * a.cos()]);
        }
    }
    let mut triangles = Vec::new();
    for j in 0..down {
        for i in 0..around {
            let next = (i + 1) % around;
            let (a, b) = (j * around + i, j * around + next);
            let (c, d) = ((j + 1) * around + i, (j + 1) * around + next);
            if j > 0 {
                triangles.push([a, c, b]);
            }
            if j + 1 < down {
                triangles.push([b, c, d]);
            }
        }
    }
    Brep {
        volume: 4.0 / 3.0 * PI * r.powi(3),
        faces: vec![Face {
            id: 0,
            kind: kind.into(),
            area: 4.0 * PI * r * r,
            normal,
            origin: Some([0.0; 3]),
            axis: None,
            radius: Some(r),
            concave: None,
            tolerance: 0.0,
            vertices,
            triangles,
        }],
        edges: vec![],
    }
}

fn undercuts(brep: &Brep, parting: f64) -> usize {
    let s = mold::Settings {
        parting: Some(parting),
        material: "pp".to_string(),
        ..mold::Settings::default()
    };
    let c = mold::check("ball", brep, &s).expect("check");
    c.report
        .findings
        .iter()
        .filter(|f| ["MOLD-UNDERCUT", "MOLD-STRIP"].contains(&f.rule_id.as_str()))
        .count()
}

/// With the parting plane under it, the lower half of a ball hooks. The spacing is 1 mm, so
/// every ball here lies inside one spacing.
#[test]
fn a_ball_smaller_than_the_spacing_still_hooks() {
    for r in [0.1, 0.2, 0.45] {
        for kind in ["sphere", "other"] {
            for normal in [[-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]] {
                for (around, down) in [(32, 16), (12, 8)] {
                    let b = ball(r, kind, normal, around, down);
                    assert_eq!(
                        undercuts(&b, -1.0),
                        1,
                        "radius {r}, {kind}, normal {normal:?}, {around} x {down}"
                    );
                }
            }
        }
    }
}

/// The same ball parted at its middle leaves both halves of the mold.
#[test]
fn a_ball_parted_at_its_middle_does_not_hook() {
    for normal in [[-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]] {
        assert_eq!(undercuts(&ball(0.2, "sphere", normal, 32, 16), 0.0), 0);
        assert_eq!(undercuts(&ball(5.0, "sphere", normal, 32, 16), 0.0), 0);
    }
}
