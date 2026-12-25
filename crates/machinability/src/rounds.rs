//! How a tool gets at an inside round (CamCraftLabs#1287): an upright corner, whose length is its
//! depth, or a floor edge (the round lies along a floor, at the foot of a wall), whose depth is the
//! height of the wall over it. Provenance: our own geometry, by rays on the mesh.

use crate::access::Access;
use crate::cyl::CylGroup;
use crate::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use crate::settings::Settings;

/// A round is upright for a direction that runs along its axis within 45 degrees; one that lies
/// flatter runs along a floor, level or sloped.
const UPRIGHT: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Above this the axis is the tool direction, and the length needs no correction.
const ALONG: f64 = 0.9999;
/// Share of a round that a direction must reach.
const REACHED: f64 = 0.5;
/// An arc over about 120 degrees is the bottom of a groove: it opens along its middle, not along
/// the floor and the wall at its two ends.
const GROOVE: f64 = 2.1;
/// The places along a round where its wall is measured, as shares of its length.
const PLACES: [f64; 5] = [0.1, 0.3, 0.5, 0.7, 0.9];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The tool runs along the round: its side cuts it.
    Upright,
    /// The tool stands across the round: its corner or its ball cuts it.
    FloorEdge,
}

/// How a tool reaches a round from one direction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fit {
    pub kind: Kind,
    /// How deep the tool goes, mm.
    pub depth: f64,
    /// The diameter of the tool, mm.
    pub tool: f64,
    /// False when no tool direction of the settings reaches the round.
    pub reached: bool,
}

impl Fit {
    pub fn ratio(&self) -> f64 {
        self.depth / self.tool
    }
}

/// The best fit: an upright corner within the depth limit, else a floor edge within it, else the
/// least depth for its tool. Over the directions of the setups `set`, else over
/// all directions. For a round that none of them reaches, over the directions that it opens to:
/// the part has to be turned for it. None when it opens to no direction.
pub fn fit(mesh: &Mesh, acc: &Access, set: &[usize], s: &Settings, g: &CylGroup) -> Option<Fit> {
    let share = reach(acc, g, s.directions.len());
    let of = |k: usize| -> Option<Fit> {
        let d = *s.directions.get(k)?;
        // The smallest tool may have no room beside an upright corner; the corner is still open.
        let open = dot(g.axis, d).abs() > UPRIGHT && !mesh.blocked(g.centre, d);
        (open || share.get(k).is_some_and(|r| *r >= REACHED)).then(|| from(mesh, s, g, d))
    };
    let all = 0..s.directions.len();
    least(s, set.iter().filter_map(|&k| of(k)))
        .or_else(|| least(s, all.filter_map(of)))
        .or_else(|| {
            let open = openings(mesh, g).into_iter();
            let open = open.filter(|d| !mesh.blocked(g.centre, *d));
            least(s, open.map(|d| from(mesh, s, g, d))).map(|f| Fit {
                reached: false,
                ..f
            })
        })
}

fn least(s: &Settings, fits: impl Iterator<Item = Fit>) -> Option<Fit> {
    let deep = |f: &Fit| f.ratio() > s.max_depth_ratio;
    let floor = |f: &Fit| !deep(f) && f.kind == Kind::FloorEdge;
    fits.min_by(|a, b| {
        (deep(a), floor(a))
            .cmp(&(deep(b), floor(b)))
            .then(a.ratio().total_cmp(&b.ratio()))
    })
}

/// The share of the round's area that each direction reaches.
fn reach(acc: &Access, g: &CylGroup, n: usize) -> Vec<f64> {
    let (mut total, mut got) = (0.0, vec![0.0; n]);
    for (sm, m) in acc.samples.iter().zip(&acc.mask) {
        if g.faces.contains(&sm.face) {
            total += sm.w;
            for (k, r) in got.iter_mut().enumerate() {
                if m >> k & 1 == 1 {
                    *r += sm.w;
                }
            }
        }
    }
    got.iter()
        .map(|r| if total > 0.0 { r / total } else { 0.0 })
        .collect()
}

/// The middle of the round's normals: from the material into the open, square to the axis.
fn middle(mesh: &Mesh, g: &CylGroup) -> V {
    let sum = mesh
        .tris
        .iter()
        .filter(|t| g.faces.contains(&t.face))
        .fold([0.0; 3], |a, t| add(a, scale(t.n, t.area)));
    unit(sub(sum, scale(g.axis, dot(sum, g.axis))))
}

/// The directions that a round opens to: both ways along its axis, and the middle of a groove, or
/// the normals of the floor and the wall that a corner joins.
fn openings(mesh: &Mesh, g: &CylGroup) -> Vec<V> {
    let mut out = vec![g.axis, scale(g.axis, -1.0)];
    let m = middle(mesh, g);
    if g.angle > GROOVE {
        out.push(m);
    } else {
        let side = cross(g.axis, m);
        let (sin, cos) = (g.angle / 2.0).sin_cos();
        out.extend([sin, -sin].map(|k| add(scale(m, cos), scale(side, k))));
    }
    out
}

fn from(mesh: &Mesh, s: &Settings, g: &CylGroup, d: V) -> Fit {
    let along = dot(g.axis, d).abs();
    if along > UPRIGHT {
        return Fit {
            kind: Kind::Upright,
            depth: if along > ALONG {
                g.depth
            } else {
                g.depth * along
            },
            tool: 2.0 * g.radius,
            reached: true,
        };
    }
    let (depth, room) = foot(mesh, g, d);
    // The corner of a bull-nose end mill makes the round, so the tool may be as thick as the room
    // allows. A round under the smallest tool in use is taken as cut by a ball of its own radius.
    let own = 2.0 * g.radius;
    Fit {
        kind: Kind::FloorEdge,
        depth,
        tool: if g.radius < s.tool_min_radius - 1e-6 {
            own
        } else {
            own.max(room)
        },
        reached: true,
    }
}

/// The height of the wall over a floor edge, from the bottom of the round, and the room for a tool
/// between that wall, the wall across from it and the walls at the two ends (infinite when open).
fn foot(mesh: &Mesh, g: &CylGroup, d: V) -> (f64, f64) {
    let up = unit(sub(d, scale(g.axis, dot(g.axis, d))));
    let side = cross(g.axis, up);
    let lean = dot(middle(mesh, g), side);
    // The normals look away from the wall; in the bottom of a groove there is a wall on each side.
    let walls = if lean.abs() < 0.2 {
        vec![side, scale(side, -1.0)]
    } else {
        vec![scale(side, -lean.signum())]
    };
    // Just over the round, where the wall itself begins.
    let lift = 0.1 * g.radius + 0.05;
    let bottom = g.radius * dot(up, d);
    let (mut depth, mut room) = (bottom, f64::INFINITY);
    let far = |o: V, a: V| mesh.hit(o, a).map_or(f64::INFINITY, |h| h.0);
    for t in PLACES {
        let on_axis = add(g.centre, scale(g.axis, (t - 0.5) * g.depth));
        let o = add(on_axis, scale(d, lift));
        room = room.min(far(o, side) + far(o, scale(side, -1.0)));
        room = room.min(far(o, g.axis) + far(o, scale(g.axis, -1.0)));
        for w in &walls {
            let high = height(mesh, o, *w, d, 1.5 * g.radius + 0.1);
            depth = depth.max(high.map_or(0.0, |h| bottom + lift + h));
        }
    }
    (depth, room)
}

/// How far the wall beside `o` goes on along `d`: up along the wall itself, just under its
/// surface, so a drafted wall is followed. None when no wall is within `near`.
fn height(mesh: &Mesh, o: V, w: V, d: V, near: f64) -> Option<f64> {
    let (t, tri) = mesh.hit(o, w)?;
    let n = mesh.tris.get(tri).filter(|_| t <= near)?.n;
    let along = sub(d, scale(n, dot(n, d)));
    if len(along) < 1e-6 {
        return None;
    }
    let along = unit(along);
    let inside = sub(add(o, scale(w, t)), scale(n, 0.01));
    mesh.hit(inside, along).map(|(h, _)| h * dot(along, d))
}
