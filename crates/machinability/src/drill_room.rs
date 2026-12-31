//! Room for a drill in its own hole (CamCraftLabs#1617): the wall of a round hole that is smaller
//! than the smallest tool of the settings is cut by a drill that comes down the hole's axis, not by
//! the side of that tool.
//! Provenance: our own geometry (rays up the hole); no published rule.

use crate::brep::Brep;
use crate::cyl::{self, CylGroup};
use crate::geom::{Mesh, Sample, V, add, cross, dot, len, scale, sub, unit};
use crate::hole_cross::has_full_ring;
use crate::raygrid::RayGrid;
use std::collections::HashMap;

/// A direction runs along a hole when it lies within about 1 degree of the axis: the same angle at
/// which `access` takes a facet for a wall.
const ALONG: f64 = 0.9998;
/// Where the drill is probed, as shares of its radius: its middle, half way out and its edge. The
/// edge stands 3 % inside the hole, because the flats of a mesh lie up to 1.1 % inside the true
/// wall (a step of 0.3 radians, tools/step-reader and machinability-web's mesh.rs).
const RINGS: [(f64, usize); 3] = [(0.0, 1), (0.5, 8), (0.97, 16)];

/// The round holes that are smaller than the smallest tool, by the faces of their walls.
pub struct Drilled {
    holes: Vec<(CylGroup, V)>,
    of: HashMap<usize, usize>,
}

/// What is known already for one direction: hole and height along its axis (in 1e-6 mm).
pub type Seen = HashMap<(usize, i64), bool>;

impl Drilled {
    /// The holes of `brep` with a radius under `tool` (mm), also those that are open on one side
    /// over a part of their depth. `mesh` is the surface of `brep`.
    pub fn new(brep: &Brep, mesh: &Mesh, tool: f64) -> Drilled {
        let (mut holes, mut of) = (Vec::new(), HashMap::new());
        for g in cyl::groups(brep) {
            if g.radius >= tool - 1e-6 || !(g.is_hole() || has_full_ring(brep, mesh, &g)) {
                continue;
            }
            // The probes start from a corner of the wall, so they turn with the part.
            let corner = g
                .faces
                .first()
                .and_then(|f| brep.faces.get(*f)?.vertices.first());
            let Some(out) = corner.map(|v| across(&g, *v)).filter(|o| len(*o) > 1e-9) else {
                continue;
            };
            of.extend(g.faces.iter().map(|f| (*f, holes.len())));
            holes.push((g, unit(out)));
        }
        Drilled { holes, of }
    }

    /// Whether a drill as wide as the hole comes from `d` down to the sample `sm` of its wall: all
    /// of the hole is open from there on. None when `sm` is not on the wall of such a hole along
    /// `d`. `grid` holds the rays along `d`, and `seen` the answers for `d` so far.
    pub fn reaches(&self, sm: &Sample, d: V, grid: &RayGrid, seen: &mut Seen) -> Option<bool> {
        let k = *self.of.get(&sm.face)?;
        let (g, out) = self.holes.get(k)?;
        if dot(g.axis, d).abs() < ALONG {
            return None;
        }
        let up = dot(sub(sm.p, g.centre), g.axis);
        let key = (k, (up * 1e6).round() as i64);
        Some(*seen.entry(key).or_insert_with(|| {
            let middle = add(g.centre, scale(g.axis, up));
            let side = cross(g.axis, *out);
            RINGS.iter().all(|(share, n)| {
                (0..*n).all(|i| {
                    let (sin, cos) = (std::f64::consts::TAU * i as f64 / *n as f64).sin_cos();
                    let to = add(scale(*out, cos), scale(side, sin));
                    !grid.blocked(add(middle, scale(to, share * g.radius)))
                })
            })
        }))
    }
}

/// The way from the axis of the hole to `v`, square to the axis.
fn across(g: &CylGroup, v: V) -> V {
    let w = sub(v, g.centre);
    sub(w, scale(g.axis, dot(w, g.axis)))
}
