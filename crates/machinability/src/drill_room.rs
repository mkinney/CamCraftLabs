//! Room for a drill in its own hole (CamCraftLabs#1617): the wall of a round hole that is smaller
//! than the smallest tool of the settings is cut by a drill that comes down the hole's axis, not by
//! the side of that tool. The drill needs its whole circle free, not only some points of it.
//! Provenance: our own geometry (the shadow of the mesh on the circle of the drill); no published rule.

use crate::brep::{Brep, Edge, Face};
use crate::clear;
use crate::cyl::{self, CylGroup};
use crate::disc::{self, Solid};
use crate::drill_proof::{Known, Look, OFF, rise};
use crate::exact_round;
use crate::false_folds::Balls;
use crate::geom::{Mesh, Sample, V, add, cross, dot, len, scale, sub, unit};
use crate::hole_cross::has_full_ring;
use crate::outlines::{Outline, Seen3, bulges, on_line, outlines};
use crate::raygrid::RayGrid;
use crate::rim::{self, Flats};
use crate::rounds_over::{Shadows, Wall, turned};
use std::collections::{HashMap, HashSet};

/// A direction runs along a hole when it lies within about 1 degree of the axis: the same angle at
/// which `access` takes a facet for a wall.
const ALONG: f64 = 0.9998;
/// Two lengths closer than this are equal: in mm, or as a share of a radius above 1 mm.
const SAME: f64 = 1e-3;
/// Flats that come nearer to the axis than this share of the radius (one step of the mesh spans
/// more than a third of the turn) say nothing about the way of a drill: our own bound.
const COARSE: f64 = 0.5;
/// How far outside the circle a line of the mesh still counts, in mm: the true edge lies up to 0.1 mm
/// off it (the deflection of the readers).
const BESIDE: f64 = 0.15;
/// What covers this circle covers the axis, in mm.
const AXIS: f64 = 1e-6;

/// A hole and the round walls that its drill goes down in: its own, and those of wider steps.
struct Hole {
    group: CylGroup,
    walls: Vec<usize>,
    /// The faces that have an edge with its own walls.
    beside: HashSet<usize>,
    /// The cones, balls and rounds about its axis that are outside its circle, and the lines of their edges.
    clear: Vec<usize>,
    edges: Vec<[V; 2]>,
}

/// The round holes that are smaller than the smallest tool, by the faces of their walls.
pub struct Drilled<'a> {
    holes: Vec<Hole>,
    of: HashMap<usize, usize>,
    facts: Facts<'a>,
}

/// What the part says about its faces, whatever the mesh is.
struct Facts<'a> {
    brep: &'a Brep,
    /// By the number of a face: it is flat.
    flat: Vec<bool>,
    /// It is neither flat nor a cylinder: its round edges are known from the mesh only.
    curved: Vec<bool>,
    /// The cylinders, by the number of their face.
    round: Vec<Option<Wall>>,
    balls: Balls,
}

impl<'a> Facts<'a> {
    fn new(brep: &'a Brep) -> Facts<'a> {
        let faces = || brep.faces.iter();
        let known = |f: &Face| matches!(&*f.kind, "plane" | "cylinder");
        Facts {
            brep,
            flat: faces().map(|f| f.kind == "plane").collect(),
            curved: faces().map(|f| !known(f)).collect(),
            round: faces().map(Wall::new).collect(),
            balls: Balls::new(brep),
        }
    }

    /// What is known of the true surface of the face `face` (drill_proof.rs).
    fn known(&self, face: usize) -> Known {
        if self.flat.get(face) == Some(&true) {
            return Known::Plane;
        }
        if let Some(Some(wall)) = self.round.get(face) {
            return Known::Cylinder(*wall);
        }
        if let Some((middle, r)) = self.balls.of(face) {
            return Known::Ball(middle, r);
        }
        let f = self.brep.faces.get(face);
        let r = f.and_then(|f| exact_round::radius(self.brep, f));
        Known::Mesh(r.map_or(OFF, |r| rise(r.abs())))
    }

    /// The straight edges of the face `face`.
    fn straight(&self, face: usize) -> impl Iterator<Item = [V; 2]> {
        // A short arc has two points in the mesh too, but its middle lies beside the line.
        let straight = |e: &&Edge| e.line && len(sub(e.mid, scale(add(e.a, e.b), 0.5))) < 1e-6;
        let edges = self.brep.edges.iter();
        let own = edges.filter(move |e| e.faces.contains(&face));
        own.filter(straight).map(|e| [e.a, e.b])
    }
}

/// The way of a drill to a sample of the wall of its hole.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Way {
    Free,
    Blocked,
    /// A line of the mesh is in the way or next to it, and nothing tells whether it is metal.
    Unknown,
}

/// The levels of the highest things in the way of a drill, along a direction from the middle of its
/// hole.
#[derive(Debug, Clone, Copy)]
pub struct Top {
    metal: f64,
    /// What is not proven to leave the drill its way (drill_proof.rs).
    doubt: f64,
}

/// What is known already for one direction, by hole.
pub type Seen = HashMap<usize, Top>;

impl<'a> Drilled<'a> {
    /// The holes of `brep` with a radius under `tool` (mm), also those that are open on one side
    /// over a part of their depth. `mesh` is the surface of `brep`.
    pub fn new(brep: &'a Brep, mesh: &Mesh, tool: f64) -> Drilled<'a> {
        let (mut holes, mut of) = (Vec::new(), HashMap::new());
        let of_kind = |kinds: &[&str]| -> Vec<&Face> {
            let faces = brep.faces.iter();
            faces.filter(|f| kinds.contains(&&*f.kind)).collect()
        };
        let (cylinders, rims) = (
            of_kind(&["cylinder"]),
            of_kind(&["cone", "torus", "sphere"]),
        );
        for g in cyl::groups(brep) {
            if g.radius >= tool - 1e-6 || !(g.is_hole() || has_full_ring(brep, mesh, &g)) {
                continue;
            }
            of.extend(g.faces.iter().map(|f| (*f, holes.len())));
            let walls = walls(&cylinders, &g);
            let (clear, edges) = clear::outside(brep, &rims, &g, SAME * g.radius.max(1.0));
            let own = |e: &&Edge| e.faces.iter().any(|f| g.faces.contains(f));
            let edges_of = brep.edges.iter().filter(own);
            let beside = edges_of.flat_map(|e| &e.faces).copied().collect();
            holes.push(Hole {
                group: g,
                walls,
                beside,
                clear,
                edges,
            });
        }
        let facts = Facts::new(brep);
        Drilled { holes, of, facts }
    }

    /// Whether a drill as wide as the hole comes from `d` down to the sample `sm` of its wall:
    /// nothing above the sample reaches into the circle of the drill. None when `sm` is not on the
    /// wall of such a hole along `d`. `grid` holds `mesh` as seen along `d`, and `seen` the answers
    /// for `d` so far.
    pub fn reaches(
        &self,
        sm: &Sample,
        d: V,
        (mesh, grid): (&Mesh, &RayGrid),
        seen: &mut Seen,
    ) -> Option<Way> {
        let k = *self.of.get(&sm.face)?;
        let hole = self.holes.get(k)?;
        if dot(hole.group.axis, d).abs() < ALONG {
            return None;
        }
        let top = *seen
            .entry(k)
            .or_insert_with(|| hole.top(d, (mesh, grid), &self.facts));
        let level = dot(sub(sm.p, hole.group.centre), d) + SAME;
        Some(if top.metal > level {
            Way::Blocked
        } else if top.doubt > level {
            Way::Unknown
        } else {
            Way::Free
        })
    }
}

/// The hollow ones of `cylinders` along the hole `g` whose circle holds that of its drill.
fn walls(cylinders: &[&Face], g: &CylGroup) -> Vec<usize> {
    let same = SAME * g.radius.max(1.0);
    let holds = |f: &Face| {
        let (Some(o), Some(a), Some(r), Some(true)) = (f.origin, f.axis, f.radius, f.concave)
        else {
            return false;
        };
        let w = sub(o, g.centre);
        let off = len(sub(w, scale(g.axis, dot(w, g.axis))));
        dot(unit(a), g.axis).abs() > 1.0 - 1e-8 && off + g.radius <= r + same
    };
    let wider = cylinders.iter().filter(|f| holds(f)).map(|f| f.id);
    let mut all: Vec<usize> = g.faces.iter().copied().chain(wider).collect();
    all.sort_unstable();
    all.dedup();
    all
}

impl Hole {
    /// The highest things in the circle of the drill along `d`.
    fn top(&self, d: V, (mesh, grid): (&Mesh, &RayGrid), facts: &Facts) -> Top {
        let g = &self.group;
        let same = SAME * g.radius.max(1.0);
        let circle = g.radius - same;
        // Two axes square to the direction.
        let across = if d[2].abs() < 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let u = unit(cross(d, across));
        let v = cross(d, u);
        let seen = |p: V| {
            let w = sub(p, g.centre);
            Solid {
                at: [dot(w, u), dot(w, v)],
                level: dot(w, d),
            }
        };
        let look = |r: f64| -> (Vec<Seen3>, Vec<Seen3>) {
            let near = grid.near(g.centre, r).into_iter();
            near.filter_map(|i| mesh.tris.get(i))
                .filter(|t| !self.clear.contains(&t.face))
                .map(|t| (t, [seen(t.a), seen(t.b), seen(t.c)]))
                .filter(|(_, c)| disc::touches(c, r))
                .partition(|(t, _)| self.walls.contains(&t.face))
        };
        let (own, near) = look(g.radius + BESIDE);
        // Quick: something covers the axis over the whole hole.
        let on_axis = |r: f64| {
            let levels = near.iter().filter_map(|(_, c)| disc::level_in(c, r));
            levels.fold(f64::MIN, f64::max)
        };
        let axis = on_axis(AXIS);
        if axis > g.depth {
            return Top {
                metal: axis,
                doubt: f64::MIN,
            };
        }
        let inside = |e: &[Solid; 2]| disc::gap(e[0].at, e[1].at) < circle;
        // A fold that only the mesh of a ball has is nothing of the part.
        let all_ends = outlines(&near, &facts.curved);
        let (none, mut ends): (Vec<Outline>, Vec<Outline>) =
            all_ends.iter().partition(|o| facts.balls.has_no(o, &seen));
        // The flats: lines of the mesh inside the circle where the true edge is on it or outside.
        let sides = |(_, c): &Seen3| [[c[0], c[1]], [c[1], c[2]], [c[2], c[0]]];
        let own = own.iter().flat_map(sides);
        let on_sure: Vec<[Solid; 2]> = own.chain(self.edges.iter().map(|e| e.map(seen))).collect();
        let walls = on_sure.iter().copied().filter(inside);
        let rings = rim::rings(&near, &ends, &facts.curved, (circle, same));
        let flats = Flats::new(walls.collect(), rings);
        // First what is metal for sure. The true surface of a plane or a cylinder is known, and that
        // of the faces in `clear`, which are not looked at. Of any other face only the corners of its
        // outlines are true points (the mesh puts more on a straight line between two of them).
        // Where one of them lies in the circle, metal is in the way. Where none does, a line between
        // them decides nothing; nor does one across a face that goes round the mouth of this hole,
        // which may be narrower than the line is off. A flat of a rim tells nothing of its face.
        let corner = |o: &&Outline| o.ends.iter().any(|p| p.at[0].hypot(p.at[1]) < circle);
        let sure_faces: HashSet<usize> = ends
            .iter()
            .filter(|o| corner(o) && !flats.hold(o, same))
            .map(|o| o.face)
            .collect();
        let curved = |face: usize| facts.curved.get(face) == Some(&true);
        let open_face = |face: usize| {
            (curved(face) || self.beside.contains(&face)) && !sure_faces.contains(&face)
        };
        // A fold is no edge of the part: the true surface may reach further in, by the rise of an arc
        // over one step of the mesh. That of a hollow round does not.
        let off = |face: usize| {
            let f = facts.brep.faces.get(face);
            let r = f.and_then(|f| exact_round::radius(facts.brep, f));
            r.map_or(OFF, rise)
        };
        let folds = ends.iter().filter(|o| {
            let close = o.fold && curved(o.face) && open_face(o.face);
            close && disc::gap(o.ends[0].at, o.ends[1].at) < circle + off(o.face)
        });
        // The lines that may be no metal: inside them no cover is looked for.
        let mut unsure: Vec<Outline> = folds.copied().collect();
        let way = |a: V| turned(a, [u, v, d]);
        let over = Shadows::new(&ends, &facts.round, &seen, &way);
        ends.retain(|o| {
            let [a, b] = o.ends.map(|p| p.at);
            disc::gap(a, b) < circle + BESIDE && !over.hold(o, same)
        });
        let deepest = flats.deepest().min(g.radius);
        if deepest < COARSE * g.radius {
            return Top {
                metal: f64::MIN,
                doubt: f64::MAX,
            };
        }
        // Another line is metal when the part says so: one of its corners lies in the circle, or the
        // true edge is the line itself. A flat face seen edge-on is one line with all its edges.
        let sure = |o: &Outline| {
            let on = |l: [V; 2]| {
                let line = l.map(seen);
                o.ends.iter().all(|p| on_line(*p, line, same))
            };
            corner(&o)
                || (o.edge_on && facts.flat.get(o.face) == Some(&true))
                || facts.straight(o.face).any(on)
        };
        let rest = ends.into_iter().filter(|o| !flats.hold(o, same));
        let (mut metal, open): (Vec<Outline>, Vec<Outline>) = rest.partition(sure);
        metal.extend(over.metal.iter().copied());
        // The others are round edges of which the mesh is all that is known.
        if !open.is_empty() {
            // Their neighbours may lie further out.
            let long = open.iter().map(Outline::long).fold(0.0, f64::max);
            let all = outlines(&look(g.radius + BESIDE + 2.0 * long).1, &facts.curved);
            for o in open {
                if !inside(&o.ends) {
                    continue;
                }
                if bulges(&o, &all) && !open_face(o.face) {
                    metal.push(o);
                } else {
                    unsure.push(o);
                }
            }
        }
        // Inside all these lines a surface is in the way for sure. Between them and the circle it is
        // so only when it has an outline there: one that covers all of it is found by the first look.
        let gaps = unsure
            .iter()
            .chain(&none)
            .map(|o| disc::gap(o.ends[0].at, o.ends[1].at));
        let least = deepest.min(over.deepest());
        let cover = on_axis((gaps.fold(least, f64::min) - same).max(AXIS));
        let inner = |o: &Outline| disc::level_on(o.ends[0], o.ends[1], circle);
        // The one place that says "nothing": where neither metal was found nor the proof is open.
        let look = Look {
            near: &near,
            ends: &all_ends,
            sure: &on_sure,
            over: &over,
            circle,
            same,
            seen: &seen,
            way: &way,
        };
        Top {
            metal: metal.iter().filter_map(inner).fold(cover, f64::max),
            doubt: look.open(&|f| facts.known(f), &|f| facts.straight(f).collect()),
        }
    }
}
