//! The silicone core of a part at the parting plane, and the flat base the one-piece open mold
//! opens at (CamCraftLabs#966). The silicone that fills a part's own cavity becomes a core when
//! the parting plane crosses that cavity: a split at the plane cuts the core's silicone off from
//! the mold, and it stands loose on the lower half. This module finds such a cavity, so `make`
//! can refuse with a reason, and it finds the part's flat face at a plane, which the open mold
//! opens at. Provenance: our own code; the reasoning is in docs/decisions/966-open-silicone-mold.md.

use crate::make::r4;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, dot};

/// The grid step over the part's footprint, mm, and two offsets that keep the grid off the
/// part's faces and edges, which lie on round numbers (our own choice, as the void test's).
const STEP: f64 = 2.0;
const OFF: [f64; 2] = [0.371, 0.613];
/// How far off the parting plane the grid stands, mm: close enough to read the cavity at the
/// plane, far enough to be off the plane's own faces. Our own choice.
const EPS: f64 = 0.01;
/// The pull, slightly tilted off Z so a ray misses edges that line up with the axes (our own
/// choice, as `make_checks::inside`).
const UP: V = [0.000_123_7, 0.000_271_3, 1.0];
/// The four sideways directions across the pull.
const SIDE: [V; 4] = [
    [1.0, 0.0, 0.0],
    [-1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, -1.0, 0.0],
];

/// True when `q` lies inside the closed mesh: the first hit along the pull is an exit, so its
/// outward normal faces the pull (CamCraftLabs#315's ray index keeps this fast).
fn inside(mesh: &Mesh, q: V) -> bool {
    mesh.hit(q, UP)
        .is_some_and(|(_, i)| dot(mesh.tris[i].n, UP) > 0.0)
}

/// The grid coordinates across `[lo, hi]` at `STEP`, from `lo + off`.
fn grid(lo: f64, hi: f64, off: f64) -> Vec<f64> {
    let mut out = Vec::new();
    let mut x = lo + off;
    while x <= hi {
        out.push(x);
        x += STEP;
    }
    out
}

/// A point of the part's cavity at the parting plane `p`, if the part has one: there the split
/// would cut the cavity's silicone off from the mold, and the core would stand loose on the
/// lower half (CamCraftLabs#966). The grid stands `EPS` off the plane on both sides; a point
/// counts when the part encloses it sideways (all four sideways rays blocked: it is not open air)
/// and the part stands above or below it along the pull (the cavity has a floor or a ceiling, so
/// the cavity's silicone is cut off from the half it would join). A cavity open sideways through
/// the part (a through-hole, an arch) is not found: its silicone is joined through the opening.
/// The test is conservative: a cavity that opens sideways above the plane still reads as loose,
/// and refusing such a part is safe.
pub fn cavity_at_parting(brep: &Brep, p: f64) -> Option<V> {
    let mesh = Mesh::from_brep(brep);
    let (lo, hi) = brep.bbox();
    for z in [p + EPS, p - EPS] {
        if z < lo[2] || z > hi[2] {
            continue;
        }
        let xs = grid(lo[0], hi[0], OFF[0]);
        let ys = grid(lo[1], hi[1], OFF[1]);
        for x in &xs {
            for y in &ys {
                let q = [*x, *y, z];
                if inside(&mesh, q) || SIDE.iter().any(|d| !mesh.blocked(q, *d)) {
                    continue;
                }
                if mesh.blocked(q, UP) || mesh.blocked(q, [-UP[0], -UP[1], -UP[2]]) {
                    return Some(q);
                }
            }
        }
    }
    None
}

/// True when the part has a flat face on the plane `p`: a planar face whose normal is along the
/// pull and whose vertices all lie on the plane. The one-piece open mold opens at such a face
/// (CamCraftLabs#966: a part that can be cast through its flat base).
pub fn flat_base(brep: &Brep, p: f64) -> bool {
    brep.faces.iter().any(|f| {
        f.kind == "plane"
            && f.normal[2].abs() > 0.999
            && !f.vertices.is_empty()
            && f.vertices.iter().all(|v| (v[2] - p).abs() < 1e-3)
    })
}

/// The radius of the open mold's cylindrical block, mm: the part's largest radius about the
/// origin's axis over the part's own triangles (so a curved face counts between its vertices),
/// scaled, plus the RESIN-BOX wall (CamCraftLabs#966). Our own choice for the shape (a cylinder
/// round the part); the wall is RESIN-BOX.
pub fn block_radius(brep: &Brep, origin: V, factor: f64, wall: f64) -> f64 {
    let r = crate::make_checks::tris(brep)
        .iter()
        .flatten()
        .map(|v| {
            let (dx, dy) = (v[0] - origin[0], v[1] - origin[1]);
            (dx * dx + dy * dy).sqrt()
        })
        .fold(0.0, f64::max);
    r4(factor * r + wall)
}
