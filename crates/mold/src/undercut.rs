//! Undercuts along the pull: which samples the mold cannot release ([`held`]). A sample above
//! the parting plane must leave along the pull, one below it against the pull; a sample that
//! faces against its way out, or whose ray along it meets the part again, is held (`release`).
//! A sample that lies on the parting plane, within the model's tolerance of its face, is not
//! held: the plane is flush with the steel of both halves, so neither half hooks it
//! (CamCraftLabs#971). The findings are in [`undercut_find`](crate::undercut_find).
//! Provenance: our own ray casting (as MACH-UNDERCUT).

use crate::release::Release;
use crate::sample::Field;
pub use crate::undercut_find::check;
use machinability::brep::{Brep, Face};
use machinability::geom::{Mesh, Sample, V, cross, dot, len, scale, unit};

/// A face counts as held when more than this share of it is held.
const HELD_SHARE: f64 = 0.02;

/// The way out of sample `p`: along the pull above the parting plane, against it below.
pub fn way_out(p: V, pull: V, parting: f64) -> V {
    if dot(p, pull) > parting + 1e-6 {
        pull
    } else {
        scale(pull, -1.0)
    }
}

/// How far from parallel to the way out a plane or a cylinder axis may be and still count as
/// running along it (the sine of the angle, about 0.06 degree).
pub(crate) const ALONG: f64 = 1e-3;

/// True when face `f` is a plane or a cylinder that runs along `out` (a plane with `out` in it,
/// a cylinder whose axis is `out`): a line along `out` through any of its points stays on it,
/// so the true face can never hold its own points, and its normal is square to `out`. A ray
/// from one of its samples can still meet the face's own triangles where a coarse mesh twists
/// between its edges (a small hole cut into few, skewed triangles), or lie flat across its rim
/// (three points of one boundary circle) and face against the way out; that is the mesh, not
/// the part.
pub(crate) fn runs_along(f: &Face, out: V) -> bool {
    match f.kind.as_str() {
        "plane" => dot(f.normal, out).abs() < ALONG,
        "cylinder" => f
            .axis
            .filter(|a| len(*a) > 1e-9)
            .is_some_and(|a| len(cross(unit(a), out)) < ALONG),
        _ => false,
    }
}

/// Within this of the plane a sample whose face has no tolerance of its own counts as on it
/// (mm; the same scale as [`way_out`]'s own step).
const PLANE_EPS: f64 = 1e-6;

/// The most of a face's own tolerance that counts, in mm (our own bound, CamCraftLabs#1071): a
/// file may give a tolerance of 0.1 mm or more, and a hook that high is a hook. At this bound a
/// small rounding at the plane reads the same per cent as with an exact face. Only a
/// [`flat_bottom`] counts with its whole tolerance.
const PLANE_MOST: f64 = 1e-4;

/// True when sample `p` lies on the parting plane within the model's tolerance of its face, up to
/// [`PLANE_MOST`]: the plane is flush with the steel of both halves, so neither half hooks it
/// (CamCraftLabs#971).
fn on_plane(p: V, pull: V, parting: f64, tolerance: f64) -> bool {
    (dot(p, pull) - parting).abs() <= tolerance.clamp(PLANE_EPS, PLANE_MOST)
}

/// True when face `f` is a flat bottom on the parting plane: horizontal, facing down, with its
/// lowest point on the plane ([`on_plane`]) and no point further over it than the face's own
/// tolerance. The file says no more than that such a face is flat, so all of it is flush with the
/// plane (CamCraftLabs#1097). A ledge that lies whole over the plane does not touch it, and hooks.
fn flat_bottom(f: &Face, pull: V, parting: f64) -> bool {
    if f.kind != "plane" || dot(f.normal, pull) >= 0.0 || len(cross(f.normal, pull)) >= ALONG {
        return false;
    }
    let (lo, hi) = f
        .vertices
        .iter()
        .map(|v| dot(*v, pull) - parting)
        .fold((f64::MAX, f64::MIN), |(lo, hi), d| (lo.min(d), hi.max(d)));
    lo.abs() <= f.tolerance.clamp(PLANE_EPS, PLANE_MOST) && hi <= f.tolerance + PLANE_EPS
}

/// True when sample `sm` counts as on the parting plane: it lies there ([`on_plane`]), or it is on
/// a flat bottom that does ([`flat_bottom`]).
pub(crate) fn flush(brep: &Brep, sm: &Sample, pull: V, parting: f64) -> bool {
    let Some(f) = brep.faces.get(sm.face) else {
        return on_plane(sm.p, pull, parting, 0.0);
    };
    let over = dot(sm.p, pull) - parting;
    on_plane(sm.p, pull, parting, f.tolerance)
        || over > 0.0 && over <= f.tolerance + PLANE_EPS && flat_bottom(f, pull, parting)
}

/// The way out of a sample as its draft is measured: [`way_out`], but a sample on the parting
/// plane ([`flush`]) leaves to the side it faces. A face flush with the plane is shaped by the
/// half in front of it, so it is not a wall that leans 90 degrees against the other half's way.
pub(crate) fn draft_way(brep: &Brep, sm: &Sample, pull: V, parting: f64) -> V {
    if !flush(brep, sm, pull, parting) {
        way_out(sm.p, pull, parting)
    } else if dot(sm.n, pull) > 0.0 {
        pull
    } else {
        scale(pull, -1.0)
    }
}

/// For each sample: true when the mold cannot leave it along its way out ([`Release::holds`]).
pub fn held(brep: &Brep, mesh: &Mesh, field: &Field, pull: V, parting: f64) -> Vec<bool> {
    let release = Release::new(brep, mesh, field.spacing);
    field
        .samples
        .iter()
        .map(|sm| {
            !flush(brep, sm, pull, parting)
                && release.holds(sm.p, sm.n, sm.face, way_out(sm.p, pull, parting))
        })
        .collect()
}

/// The faces that are held over more than HELD_SHARE of their samples.
pub fn held_faces(brep: &Brep, field: &Field, held: &[bool]) -> Vec<usize> {
    let n = brep.faces.len();
    let (mut all, mut bad) = (vec![0usize; n], vec![0usize; n]);
    for (sm, h) in field.samples.iter().zip(held) {
        if sm.face < n {
            all[sm.face] += 1;
            if *h {
                bad[sm.face] += 1;
            }
        }
    }
    (0..n)
        .filter(|&f| all[f] > 0 && bad[f] as f64 > HELD_SHARE * all[f] as f64)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sample_on_the_parting_plane_is_not_held() {
        const UP: V = [0.0, 0.0, 1.0];
        assert!(on_plane([0.0, 0.0, 0.0], UP, 0.0, 1e-7));
        assert!(on_plane([0.0, 0.0, 1e-6], UP, 0.0, 0.0));
        assert!(!on_plane([0.0, 0.0, 2e-6], UP, 0.0, 0.0));
        // A coarse face tolerance counts up to 0.0001 mm.
        for tolerance in [1e-4, 0.01, 1.0, f64::INFINITY] {
            assert!(on_plane([0.0, 0.0, 0.9e-4], UP, 0.0, tolerance));
            assert!(!on_plane([0.0, 0.0, 1.1e-4], UP, 0.0, tolerance));
        }
    }

    #[test]
    fn a_face_flush_with_the_plane_leaves_to_the_side_it_faces() {
        const UP: V = [0.0, 0.0, 1.0];
        const DOWN: V = [0.0, 0.0, -1.0];
        let brep = Brep {
            volume: 1.0,
            faces: vec![],
            edges: vec![],
        };
        let way = |z: f64, n: V| {
            let p = [0.0, 0.0, z];
            draft_way(
                &brep,
                &Sample {
                    p,
                    n,
                    face: 0,
                    w: 1.0,
                },
                UP,
                0.0,
            )
        };
        assert_eq!(way(0.0, UP), UP);
        assert_eq!(way(0.0, DOWN), scale(UP, -1.0));
        // Off the plane the side of the plane decides, not the normal.
        assert_eq!(way(1.0, DOWN), UP);
        assert_eq!(way(-1.0, UP), scale(UP, -1.0));
    }
}
