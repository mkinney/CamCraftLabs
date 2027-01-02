//! Which samples an injection mold holds, with the cores that reach through the parting plane
//! (CamCraftLabs#1670). A sample above the plane leaves along the pull and one below it against the
//! pull ([`way_out`]). But the steel in an opening that the part closes all round at the plane may
//! stand on the other half: the inside of a tray that parts at its rim is a core of the half above,
//! and a recess in a flat bottom is a core of the half below. So a sample that its own half would
//! hold leaves the other way when nothing holds it on that way and its opening is closed at the
//! plane, unless the wall across the opening needs the first half (a bore that leans from the pull).
//! An opening that is not closed there (a channel to the side) needs a stepped parting line, which is not
//! modelled, and stays held.
//! Provenance: our own geometry (the cut of `stretch_section`, the ray of `release`).

use crate::release::Release;
use crate::sample::Field;
use crate::stretch_section::{Piece, rings};
use crate::undercut::{draft_way, flush, held_faces, way_out};
use machinability::brep::Brep;
use machinability::geom::{Mesh, Sample, V, add, cross, dot, len, scale, sub, unit};

/// The opening is looked at this far from the parting plane, in mm, on the sample's side of it (our
/// own choice: over the noise of a mesh; a notch in the rim lower than this is no way to the side).
const BESIDE_PLANE: f64 = 0.01;

/// A face whose normal is less than this from the pull (the sine of the angle, our own choice) is a
/// floor of the opening: no wall is across from it.
const FLOOR: f64 = 0.1;

/// How the samples of a part leave the mold, in the order of the samples.
pub struct Ways {
    /// True when neither half can leave the sample.
    pub held: Vec<bool>,
    /// True when a core of the other half forms the sample, through the parting plane.
    pub crossed: Vec<bool>,
}

/// The outlines of the part just above and just below the parting plane, seen along the pull.
struct Openings {
    u: V,
    v: V,
    above: Vec<Piece>,
    below: Vec<Piece>,
}

impl Openings {
    fn new(mesh: &Mesh, pull: V, parting: f64) -> Openings {
        let k = (0..3)
            .min_by(|i, j| pull[*i].abs().total_cmp(&pull[*j].abs()))
            .unwrap_or(0);
        let mut e = [0.0; 3];
        e[k] = 1.0;
        let u = unit(cross(e, pull));
        let v = cross(pull, u);
        let flat = |p: V| [dot(p, u), dot(p, v), dot(p, pull)];
        let tris: Vec<[V; 3]> = mesh
            .tris
            .iter()
            .map(|t| [flat(t.a), flat(t.b), flat(t.c)])
            .collect();
        let all: Vec<usize> = (0..tris.len()).collect();
        Openings {
            u,
            v,
            above: rings(&tris, &all, parting + BESIDE_PLANE),
            below: rings(&tris, &all, parting - BESIDE_PLANE),
        }
    }

    /// True when the line along the pull through `p` meets the plane in an opening that the part
    /// closes all round: inside an outline, but not in the material between two of them, where a
    /// point right at the plane can lie.
    fn closed_round(&self, p: V, above: bool) -> bool {
        let at = [dot(p, self.u), dot(p, self.v)];
        let rings = if above { &self.above } else { &self.below };
        let round = rings.iter().filter(|r| r.holds(at)).count();
        round > 0 && round % 2 == 0
    }
}

/// The half of the square root of 2: a ray at 45 degrees.
const SLANT: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// True when a wall across the opening from sample `sm` needs the other half than the core that
/// leaves along `out`: it holds that core and is free the other way. A bore that leans from the
/// pull is such an opening: each half would have to form one side of it, along its whole length.
fn needs_both(mesh: &Mesh, release: &Release, sm: &Sample, pull: V, out: V) -> bool {
    let side = sub(sm.n, scale(pull, dot(sm.n, pull)));
    if len(side) < FLOOR {
        return false;
    }
    let (ahead, beside) = (unit(side), unit(cross(pull, side)));
    let from = add(sm.p, scale(sm.n, 1e-3));
    [(1.0, 0.0), (SLANT, SLANT), (SLANT, -SLANT)]
        .into_iter()
        .filter_map(|(a, b)| {
            let way = add(scale(ahead, a), scale(beside, b));
            let (t, i) = mesh.hit(from, way)?;
            Some((add(from, scale(way, t)), mesh.tris.get(i)?))
        })
        .any(|(at, tri)| {
            release.holds(at, tri.n, tri.face, out)
                && !release.holds(at, tri.n, tri.face, scale(out, -1.0))
        })
}

/// How each sample leaves the mold with the parting plane at `parting`. The cut at the plane is
/// made only for a part with a sample that could leave through it.
pub fn ways(brep: &Brep, mesh: &Mesh, field: &Field, pull: V, parting: f64) -> Ways {
    let release = Release::new(brep, mesh, field.spacing);
    let mut openings = None;
    let (held, crossed) = field
        .samples
        .iter()
        .map(|sm| {
            let way = way_out(sm.p, pull, parting);
            if flush(brep, sm, pull, parting) || !release.holds(sm.p, sm.n, sm.face, way) {
                return (false, false);
            }
            let out = scale(way, -1.0);
            let crosses = !release.holds(sm.p, sm.n, sm.face, out)
                && openings
                    .get_or_insert_with(|| Openings::new(mesh, pull, parting))
                    .closed_round(add(sm.p, scale(sm.n, 1e-3)), dot(way, pull) > 0.0)
                && !needs_both(mesh, &release, sm, pull, out);
            (!crosses, crosses)
        })
        .unzip();
    Ways { held, crossed }
}

impl Ways {
    /// The faces that a core through the parting plane forms.
    pub fn core_faces(&self, brep: &Brep, field: &Field) -> Vec<usize> {
        held_faces(brep, field, &self.crossed)
    }

    /// The way out of each sample as its draft is measured.
    pub(crate) fn draft_ways(&self, brep: &Brep, field: &Field, pull: V, parting: f64) -> Vec<V> {
        let way = |(sm, crossed): (&Sample, &bool)| match crossed {
            true => scale(way_out(sm.p, pull, parting), -1.0),
            false => draft_way(brep, sm, pull, parting),
        };
        field.samples.iter().zip(&self.crossed).map(way).collect()
    }
}
