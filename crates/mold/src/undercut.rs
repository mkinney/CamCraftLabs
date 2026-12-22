//! Undercuts along the pull: which samples the mold cannot release ([`held`], [`held_at`]). A
//! sample above the parting plane must leave along the pull, one below it against the pull; a
//! sample that a ray from it meets the part again is held. A sample that lies on the parting
//! plane, within the model's tolerance of its face, is not held: the plane is flush with the
//! steel of both halves, so neither half hooks it (CamCraftLabs#971). The facing test asks both
//! the mesh triangle's normal and the face's own normal, the ray reads the mesh triangle's, and
//! own-face hits are judged against the sampling resolution (#971). The findings are in
//! [`undercut_find`](crate::undercut_find).
//! Provenance: our own ray casting (as MACH-UNDERCUT).

use crate::sample::Field;
pub use crate::undercut_find::check;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, add, dot, len, scale, unit};

/// How far against the way out a normal must lean for the sample to be held at once (about 1
/// degree; closer to the way out, a ray decides). Both the mesh triangle's normal and the face's
/// own normal from the model must lean against it: a chord normal of a coarse mesh can lean the
/// wrong way while the true surface is drafted (the keychain's letter walls, #971), and a face
/// normal of a big round can lean against the pull while the surface at the sample does not.
const FACING: f64 = 0.02;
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
/// running along it (about 0.06 degree).
const ALONG: f64 = 1e-3;
/// The most hits on a sample's own face a ray steps past before it gives up: held.
const OWN_HITS: usize = 16;

/// True when face `f` is a plane or a cylinder that runs along `out` (a plane with `out` in it,
/// a cylinder whose axis is `out`): a line along `out` through any of its points stays on it,
/// so the true face can never hold its own points, and its normal is square to `out`. A ray
/// from one of its samples can still meet the face's own triangles where a coarse mesh twists
/// between its edges (a small hole cut into few, skewed triangles), or lie flat across its rim
/// (three points of one boundary circle) and face against the way out; that is the mesh, not
/// the part.
pub(crate) fn runs_along(f: &machinability::brep::Face, out: V) -> bool {
    match f.kind.as_str() {
        "plane" => dot(f.normal, out).abs() < ALONG,
        "cylinder" => f
            .axis
            .filter(|a| len(*a) > 1e-9)
            .is_some_and(|a| dot(unit(a), out).abs() > 1.0 - ALONG),
        _ => false,
    }
}

/// True when the ray from `o` along `out` meets the part, not counting the mesh and not the
/// part: a face that runs along the way out (`along`) is only ever met by a coarse mesh, at any
/// distance; on any other face an own-face hit is the mesh while closer than the sampling
/// resolution (`spacing`) and the part's own hook when further out (#971). A hit on another face
/// blocks only when the ray meets the side facing against the way out: a face facing the way out
/// cannot block, and meeting it from behind is the ray inside a mesh chord (#971). After
/// [`OWN_HITS`] stepped-past hits the ray gives up: held.
fn blocked_by_other(mesh: &Mesh, o: V, out: V, face: usize, along: bool, spacing: f64) -> bool {
    let (mut from, mut walked) = (o, 0.0);
    for _ in 0..OWN_HITS {
        let Some((t, i)) = mesh.hit(from, out) else {
            return false;
        };
        let Some(tri) = mesh.tris.get(i) else {
            return false;
        };
        let own = tri.face == face;
        if own && !(along || walked + t < spacing) {
            return true;
        }
        if !own && dot(tri.n, out) < 0.0 {
            return true;
        }
        walked += t + 1e-6;
        from = add(from, scale(out, t + 1e-6));
    }
    true
}

/// True when the mold cannot leave the sample at `p` along `out`. `n` is the sample's mesh
/// triangle normal and `face_n` the face's own normal from the model: the sample is held at once
/// when both lean against the way out (FACING), and the ray reads the mesh triangle's. `face` is
/// the sample's face, `along` ([`runs_along`]) and `spacing` the sampling resolution the ray's
/// own-face hits are measured against (#971).
#[allow(clippy::too_many_arguments)]
pub(crate) fn held_at(
    mesh: &Mesh,
    p: V,
    n: V,
    face_n: V,
    out: V,
    face: usize,
    along: bool,
    spacing: f64,
) -> bool {
    (dot(n, out) < -FACING && dot(face_n, out) < -FACING)
        || blocked_by_other(mesh, add(p, scale(n, 1e-3)), out, face, along, spacing)
}

/// Within this of the plane a sample whose face has no tolerance of its own counts as on it
/// (mm; the same scale as [`way_out`]'s own step).
const PLANE_EPS: f64 = 1e-6;

/// True when sample `p` lies on the parting plane within the model's tolerance of its face: the
/// plane is flush with the steel of both halves, so neither half hooks it (CamCraftLabs#971).
fn on_plane(p: V, pull: V, parting: f64, tolerance: f64) -> bool {
    (dot(p, pull) - parting).abs() <= tolerance.max(PLANE_EPS)
}

/// For each sample: true when the mold cannot leave it along its way out ([`held_at`]).
pub fn held(brep: &Brep, mesh: &Mesh, field: &Field, pull: V, parting: f64) -> Vec<bool> {
    field
        .samples
        .iter()
        .map(|sm| {
            let Some(face) = brep.faces.get(sm.face) else {
                return false;
            };
            let tolerance = face.tolerance;
            if on_plane(sm.p, pull, parting, tolerance) {
                return false;
            }
            let out = way_out(sm.p, pull, parting);
            let along = runs_along(face, out);
            held_at(
                mesh,
                sm.p,
                sm.n,
                face.normal,
                out,
                sm.face,
                along,
                field.spacing,
            )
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
    use machinability::geom::Tri;

    /// A level triangle of face `face` at height `z` over the origin.
    fn cap(z: f64, face: usize) -> Tri {
        Tri {
            a: [-1.0, -1.0, z],
            b: [1.0, -1.0, z],
            c: [0.0, 1.0, z],
            n: [0.0, 0.0, 1.0],
            face,
            area: 2.0,
        }
    }

    /// The same triangle with its normal down, against an upward way out.
    fn cap_down(z: f64, face: usize) -> Tri {
        Tri {
            n: [0.0, 0.0, -1.0],
            ..cap(z, face)
        }
    }

    fn mesh(tris: Vec<Tri>) -> Mesh {
        Mesh {
            tris,
            lo: [-1.0, -1.0, 0.0],
            hi: [1.0, 1.0, 2.0],
            index: Default::default(),
        }
    }

    const UP: V = [0.0, 0.0, 1.0];

    const DOWN: V = [0.0, 0.0, -1.0];

    #[test]
    fn a_flat_rim_triangle_does_not_hold_a_wall_along_the_pull() {
        // The hole's own face laid flat across its rim: the chord normal faces against the way
        // out, but the face's own normal is up and the face runs along the pull.
        let m = mesh(vec![cap(0.0, 1)]);
        assert!(!held_at(&m, [0.0; 3], DOWN, UP, UP, 1, true, 1.0));
    }

    #[test]
    fn a_real_overhang_still_holds_a_wall_along_the_pull() {
        // The overhang faces against the way out: its underside blocks the ray.
        let m = mesh(vec![cap(0.0, 1), cap_down(1.0, 3)]);
        assert!(held_at(&m, [0.0; 3], DOWN, UP, UP, 1, true, 1.0));
    }

    #[test]
    fn another_face_just_above_the_sample_blocks_its_ray() {
        // No edge tolerance: a cap of another face, facing against the way out, 0.5 um above
        // the sample blocks its ray.
        let near = mesh(vec![cap_down(0.0005, 2)]);
        assert!(blocked_by_other(&near, [0.0; 3], UP, 1, false, 1.0));
    }

    #[test]
    fn a_face_facing_the_way_out_does_not_block() {
        // A face facing the way out cannot block: meeting it from behind is the ray inside a
        // mesh chord, as at the keychain's letter tops (CamCraftLabs#971).
        let m = mesh(vec![cap(0.5, 2)]);
        assert!(!blocked_by_other(&m, [0.0; 3], UP, 1, false, 1.0));
    }

    #[test]
    fn the_wall_s_own_triangles_do_not_hold_it() {
        let m = mesh(vec![cap(0.5, 1), cap(1.5, 1)]);
        assert!(!blocked_by_other(&m, [0.0; 3], UP, 1, true, 1.0));
    }

    #[test]
    fn an_own_face_hit_inside_the_sampling_spacing_is_the_mesh() {
        // An own-face hit closer than the sampling resolution is the mesh cutting the true
        // curve short, not the part (CamCraftLabs#971).
        let m = mesh(vec![cap(0.5, 1)]);
        assert!(!blocked_by_other(&m, [0.0; 3], UP, 1, false, 1.0));
    }

    #[test]
    fn an_own_face_hit_at_or_beyond_the_spacing_is_a_hook() {
        // The same hit at or beyond the sampling resolution is the part's own hook: the ray
        // steps past the first own-face hit and is held at the second.
        let m = mesh(vec![cap(0.5, 1), cap(1.5, 1)]);
        assert!(blocked_by_other(&m, [0.0; 3], UP, 1, false, 1.0));
    }

    #[test]
    fn the_facing_test_reads_the_face_normal_not_the_chord() {
        // A chord normal leaning against the pull while the face's own normal is drafted: the
        // face's own normal decides (CamCraftLabs#971).
        let m = mesh(vec![cap(2.0, 1)]);
        assert!(!held_at(&m, [0.0; 3], DOWN, UP, UP, 1, false, 3.0));
        assert!(held_at(&m, [0.0; 3], DOWN, DOWN, UP, 1, false, 3.0));
    }

    #[test]
    fn a_sample_on_the_parting_plane_is_not_held() {
        assert!(on_plane([0.0, 0.0, 0.0], UP, 0.0, 1e-7));
        assert!(on_plane([0.0, 0.0, 1e-6], UP, 0.0, 0.0));
        assert!(!on_plane([0.0, 0.0, 2e-6], UP, 0.0, 0.0));
    }
}
