//! The least wall beside a hole, wherever it is along the hole and whatever shape the other side has
//! (MACH-HOLE-EDGE, CamCraftLabs#1618 and #1620): flat and leaning sides, cylinders, cones, the end of
//! a slot, another hole. `hole_side.rs` has the flat sides along the hole with the edge distance,
//! `hole_skin.rs` the round faces that the hole itself opens on.
//! Provenance: our own geometry (the thinnest piece first, one ray to see that only material is there).

use crate::brep::{Brep, Face};
use crate::geom::{Mesh, V, add, dot, len, scale, sub, unit};
use crate::hole_cone::outline;
use crate::hole_stack::{Next, Section, Stack};
use crate::hole_surface::Surface;
use crate::hole_wall_cell::{Cell, Look, WIDEST, Way};
use std::cell::OnceCell;

/// A face that leans more than this from the hole (sine, 75 degrees) is an end of it and no side.
const STEEP: f64 = 0.966;
/// The same for a face that the hole opens on: the place where it does is no wall (sine, just under
/// 45 degrees, as in hole_open.rs).
pub(crate) const OPENS: f64 = 0.70;
/// A face that leans less than this from the hole (sine) is measured across it.
const UPRIGHT: f64 = 0.01;
/// A wall of this or less (mm): the two meet, and there is no wall to measure. The end of a hole
/// that is open at one side lies a bit off the side in some files.
pub(crate) const MEET: f64 = 1e-3;
const MEET_OPEN: f64 = 1e-2;
/// A wall this much under the limit (mm) still counts as the limit: radii of a file in inches are
/// rounded.
pub(crate) const SLACK: f64 = 1e-3;
/// The mesh of a face that is measured on its mesh may be this far off (mm).
pub(crate) const MESH: f64 = 0.1;
/// The places that a ray goes from and to are this far inside their faces (mm).
const INSIDE: f64 = 5e-3;
/// A piece whose thinnest place is hidden is cut in four this many times.
const CUTS: u8 = 4;
/// The wall of a cut within this angle (cosine) of the flat wall that it goes over into.
const END: f64 = 0.9998;

/// A wall between a hole and a face.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Wall {
    pub web: f64,
    pub face: usize,
}

/// What the search of one hole found.
#[derive(Debug, Default)]
pub(crate) struct Found {
    pub least: Option<Wall>,
    /// Walls to faces that can be measured on the mesh only.
    pub rough: Vec<Wall>,
}

impl Found {
    pub fn add(&mut self, wall: Wall, exact: bool) {
        if !exact {
            self.rough.push(wall);
        } else if self.least.is_none_or(|w| wall.web < w.web) {
            self.least = Some(wall);
        }
    }

    fn join(&mut self, more: Found) {
        self.rough.extend(more.rough);
        more.least.into_iter().for_each(|w| self.add(w, true));
    }
}

/// The part with what the searches of its holes share.
pub(crate) struct Part<'a> {
    pub brep: &'a Brep,
    pub mesh: &'a Mesh,
    pub next: Next,
    boxes: Vec<[V; 2]>,
    surfaces: Vec<OnceCell<Option<Surface>>>,
    /// Walls from this on are thick enough.
    pub min_wall: f64,
}

impl<'a> Part<'a> {
    pub fn new(brep: &'a Brep, mesh: &'a Mesh, min_wall: f64) -> Part<'a> {
        Part {
            brep,
            mesh,
            next: Next::new(brep),
            boxes: brep.faces.iter().map(|f| bounds(&f.vertices)).collect(),
            surfaces: brep.faces.iter().map(|_| OnceCell::new()).collect(),
            min_wall,
        }
    }

    /// The cones of holes are about the axis of the hole, which is known better than a cone alone
    /// tells.
    pub fn learn(&mut self, holes: &[Stack]) {
        for (h, f) in holes
            .iter()
            .flat_map(|h| h.faces.iter().map(move |f| (h, *f)))
        {
            let Some(face) = self.brep.faces.get(f).filter(|f| f.kind == "cone") else {
                continue;
            };
            let line = outline(h.origin, h.axis, face);
            let ends = line.and_then(|l| Some((*l.first()?, *l.last()?)));
            if let (Some((a, b)), Some(known)) = (ends, self.surfaces.get_mut(f)) {
                let slope = (b[1] - a[1]) / (b[0] - a[0]);
                let turned = (h.origin, h.axis, a[1] - a[0] * slope, slope);
                *known = OnceCell::from(Some(Surface::round(face, turned)));
            }
        }
    }

    /// The exact surface of a face, `None` when the check cannot measure to it.
    pub fn surface(&self, f: &Face) -> Option<Surface> {
        let find = || Surface::of(self.brep, &self.next, f);
        self.surfaces.get(f.id).and_then(|s| *s.get_or_init(find))
    }

    pub fn box_of(&self, hole: &Stack) -> [V; 2] {
        let all = hole.faces.iter().filter_map(|f| self.boxes.get(*f));
        all.fold([[f64::MAX; 3], [f64::MIN; 3]], |b, x| {
            [
                [0, 1, 2].map(|k| b[0][k].min(x[0][k])),
                [0, 1, 2].map(|k| b[1][k].max(x[1][k])),
            ]
        })
    }

    /// The least wall between the hole and the faces that `counts` takes.
    pub fn beside(&self, hole: &Stack, counts: impl Fn(usize) -> bool) -> Found {
        let mine = self.box_of(hole);
        let mut found = Found::default();
        let mut looks = Vec::new();
        for f in &self.brep.faces {
            let Some(to) = self.boxes.get(f.id).map(|b| apart(&mine, b)) else {
                continue;
            };
            if to > WIDEST * self.min_wall + MESH
                || hole.faces.contains(&f.id)
                || hole.floors.contains(&f.id)
                || !counts(f.id)
                || (f.kind == "plane" && dot(f.normal, hole.axis).abs() >= STEEP)
            {
                continue;
            }
            let opens = hole.beside.contains(&f.id);
            let mut parts = Vec::new();
            if !opens {
                parts = self.square_parts(hole, f);
            }
            if to <= self.min_wall + MESH {
                if opens && self.crosses(hole, f) {
                    if !self.breaks_edge(hole, f) {
                        found.join(self.skin(hole, f));
                    }
                    continue;
                }
                let met = |s: &&Section| hole.met.get(s.wall).is_some_and(|m| m.contains(&f.id));
                let free = hole.sections.iter().filter(|s| !met(s));
                parts.extend(free.map(|s| (*s, Way::Near)));
            }
            if !parts.is_empty() && !self.breaks_edge(hole, f) {
                let steep = if opens { OPENS } else { STEEP };
                looks.push((self.look(hole, f, parts, steep), f));
            }
        }
        found.join(self.search(hole, looks, None).unwrap_or_default());
        found
    }

    /// The least wall between two holes, seen from each of them; `None` when they meet, and when
    /// they are parallel cylinders side by side, for which the distance of the axes is enough.
    pub fn between(&self, a: &Stack, b: &Stack) -> Option<Found> {
        let parallel = dot(a.axis, b.axis).abs() > 1.0 - 1e-6;
        if (parallel && side_by_side(a, b)) || b.faces.iter().any(|f| a.beside.contains(f)) {
            return None;
        }
        let one_way = |from: &Stack, to: &Stack| {
            let walls = to.faces.iter().filter_map(|f| self.brep.faces.get(*f));
            let looks = walls.map(|f| {
                let mut parts = self.square_parts(from, f);
                let near = from.sections.iter().chain(&from.ends);
                parts.extend(near.map(|s| (*s, Way::Near)));
                (self.look(from, f, parts, f64::MAX), f)
            });
            self.search(from, looks.collect(), Some(to))
        };
        let mut one = one_way(a, b)?;
        one.join(one_way(b, a)?);
        Some(one)
    }

    /// The parts of the hole to measure square to a leaning side: those that end at a flat face at
    /// which the side ends too. The wall is thinnest there, and the way square to the side is less
    /// than the way across.
    fn square_parts(&self, hole: &Stack, f: &Face) -> Vec<(Section, Way)> {
        let leans = match self.surface(f) {
            Some(Surface::Flat) => dot(f.normal, hole.axis).abs() > UPRIGHT,
            Some(Surface::Round {
                axis,
                slope,
                inside,
                ..
            }) => {
                // The rim of a countersink is measured across, as the rim that it is.
                let sunk = inside && slope != 0.0;
                !sunk && (slope.abs() > UPRIGHT || dot(axis, hole.axis).abs() < 1.0 - 1e-4)
            }
            None => false,
        };
        if !leans {
            return Vec::new();
        }
        let ends_there = |s: &&Section| {
            let met = hole.met.get(s.wall).into_iter().flatten();
            met.filter(|e| self.next.meet(**e, f.id))
                .filter_map(|e| self.brep.faces.get(*e))
                .any(|e| e.kind == "plane" && dot(e.normal, hole.axis).abs() > OPENS)
        };
        let all = hole.sections.iter().filter(ends_there);
        all.map(|s| (*s, Way::Square)).collect()
    }

    fn look<'b>(
        &self,
        hole: &'b Stack,
        f: &Face,
        parts: Vec<(Section, Way)>,
        steep: f64,
    ) -> Look<'b> {
        let surface = self.surface(f);
        Look {
            hole,
            parts,
            surface,
            face: f.id,
            limit: self.min_wall + if surface.is_some() { 0.0 } else { MESH },
            steep,
        }
    }

    /// The least wall from the hole to the faces, the piece with the thinnest one first. With
    /// `pair` they are the walls of that other hole, at any angle: `None` when the two meet.
    fn search(
        &self,
        hole: &Stack,
        faces: Vec<(Look, &Face)>,
        pair: Option<&Stack>,
    ) -> Option<Found> {
        let mut found = Found::default();
        let mut cells: Vec<Cell> = Vec::new();
        for (look, f) in &faces {
            add_cells(look, f, &mut cells);
        }
        let meet = if hole.cut { MEET_OPEN } else { MEET };
        while let Some(c) = take_least(&mut cells) {
            if pair.is_some() && c.web <= meet {
                return None;
            }
            let Some((look, f)) = faces.iter().find(|l| l.0.face == c.face) else {
                continue;
            };
            if c.web <= meet || told_by_the_flat(look, &c, f) {
                cells.retain(|x| x.face != c.face);
                continue;
            }
            let side = dot(c.normal(), hole.axis).abs() < look.steep;
            let there = |f: usize| f == c.face || pair.is_some_and(|h| h.floors.contains(&f));
            let seen = || {
                let [from, to] = look.line(&c, INSIDE);
                // Along the wall of another hole the ray can pass beside its triangles: a bit into
                // that hole it does not.
                let into = match look.surface {
                    Some(Surface::Round { r, .. }) if pair.is_some() => Some(0.02 * r),
                    _ => None,
                };
                let into = into.map(|by| add(to, scale(c.normal(), by)));
                [Some(to), into]
                    .into_iter()
                    .flatten()
                    .any(|to| self.passes(hole, [from, to], c.web, there))
            };
            if !(side && seen()) {
                if c.cuts < CUTS {
                    cells.extend(look.split(&c));
                }
                continue;
            }
            let wall = Wall {
                web: c.web,
                face: c.face,
            };
            if look.surface.is_some() {
                found.least = (c.web < self.min_wall - SLACK).then_some(wall);
                break;
            }
            found.rough.push(wall);
            cells.retain(|x| x.face != c.face);
        }
        Some(found)
    }

    /// On the way from the hole to a face comes the wall of the hole first and then a face that
    /// `is_it`, with the material between them.
    pub fn passes(
        &self,
        hole: &Stack,
        [from, to]: [V; 2],
        web: f64,
        is_it: impl Fn(usize) -> bool,
    ) -> bool {
        let (far, d) = (len(sub(to, from)), unit(sub(to, from)));
        let r = len(hole.across(from));
        // The flat triangles of a wall lie inside its circle, by about a hundredth of the radius.
        let back = (0.02 * r + MEET).min(r.max(2.0 * MEET) / 2.0);
        let start = far + back;
        let mut o = sub(from, scale(d, back));
        let (mut gone, mut wall, mut there) = (0.0, false, false);
        for _ in 0..8 {
            let Some((t, tri)) = self.mesh.hit(o, d) else {
                break;
            };
            let Some(tri) = self.mesh.tris.get(tri) else {
                break;
            };
            gone += t;
            // The triangles of the two can lie past each other when the wall is very thin.
            let thin = web < 3.0 * MESH;
            let own = hole.faces.contains(&tri.face) || hole.floors.contains(&tri.face);
            if own && (!there || thin) {
                wall = true;
            } else if is_it(tri.face) && (wall || thin) && dot(tri.n, d) > 0.0 {
                there = true;
            } else {
                break;
            }
            if wall && there {
                return (gone - start).abs() < 3.0 * MESH;
            }
            o = add(o, scale(d, t + 1e-7));
            gone += 1e-7;
        }
        false
    }
}

/// Two parallel holes, each of one plain bore, that share some depth.
fn side_by_side(a: &Stack, b: &Stack) -> bool {
    let one =
        |s: &Stack| s.sections.len() == 1 && !s.taper && s.sections[0].r[0] == s.sections[0].r[1];
    let [lo, hi] = a.span();
    let ends = b.span().map(|t| a.depth(add(b.origin, scale(b.axis, t))));
    let shared = hi.min(ends[0].max(ends[1])) - lo.max(ends[0].min(ends[1]));
    one(a) && one(b) && shared > 1e-6
}

fn add_cells(look: &Look, f: &Face, cells: &mut Vec<Cell>) {
    for t in &f.triangles {
        if let [Some(a), Some(b), Some(c)] = t.map(|i| f.vertices.get(i).copied()) {
            look.cells([a, b, c], cells);
        }
    }
}

/// Takes the piece with the thinnest wall out.
fn take_least(cells: &mut Vec<Cell>) -> Option<Cell> {
    let least = (0..cells.len()).min_by(|a, b| cells[*a].web.total_cmp(&cells[*b].web))?;
    Some(cells.swap_remove(least))
}

/// The thinnest place is where the round wall of a cut goes over into a flat wall, and the side is
/// parallel to that one: MACH-THIN-WALL, the check of walls between flat faces, has it.
fn told_by_the_flat(look: &Look, c: &Cell, f: &Face) -> bool {
    if f.kind != "plane" || look.hole.flats.is_empty() {
        return false;
    }
    let from = unit(look.hole.across(look.line(c, 0.0)[0]));
    let flats = look.hole.flats.iter();
    flats
        .filter(|m| dot(**m, f.normal) > END)
        .any(|m| dot(*m, from) > END)
}

fn bounds(points: &[V]) -> [V; 2] {
    points.iter().fold([[f64::MAX; 3], [f64::MIN; 3]], |b, p| {
        [
            [0, 1, 2].map(|k| b[0][k].min(p[k])),
            [0, 1, 2].map(|k| b[1][k].max(p[k])),
        ]
    })
}

/// How far two boxes are apart, along the axis where they are farthest apart.
pub(crate) fn apart(a: &[V; 2], b: &[V; 2]) -> f64 {
    (0..3)
        .map(|k| (a[0][k] - b[1][k]).max(b[0][k] - a[1][k]))
        .fold(f64::MIN, f64::max)
}
