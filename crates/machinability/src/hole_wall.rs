//! The least wall beside a hole, wherever it is along the hole and whatever shape the other side has
//! (MACH-HOLE-EDGE, CamCraftLabs#1618 and #1620): flat and leaning sides, cylinders, cones, the end of
//! a slot, another hole. `hole_side.rs` has the flat sides along the hole with the edge distance,
//! `hole_skin.rs` the faces that the hole itself opens on at an angle, `hole_break.rs` the edge breaks,
//! `hole_pair.rs` two holes.
//! Each place where something is left out is named in docs/decisions/1618-not-measured.md, with why.
//! Provenance: our own geometry (the thinnest piece first, one ray to see that only material is there).

use crate::brep::{Brep, Face};
use crate::geom::{Mesh, V, add, dot, len, scale};
use crate::hole_cone::{outline, span};
use crate::hole_mouth::{behind, runs_out};
use crate::hole_sight::touches;
use crate::hole_stack::{Next, Section, Stack, facets};
use crate::hole_surface::{Surface, apart, bounds};
use crate::hole_wall_cell::{Cell, Look, WIDEST, Way};
use std::cell::OnceCell;
use std::collections::BTreeSet;

/// A side that leans more than this from the hole (sine, 75 degrees) is measured by the shortest way
/// only, not square to it.
pub(crate) const STEEP: f64 = 0.966;
/// The axis of a round side leans up to 75 degrees from the hole (cosine).
const ALONG: f64 = 0.2588;
/// The same for a face that the hole opens on: the place where it does is no wall (sine, just under
/// 45 degrees, as in hole_open.rs).
pub(crate) const OPENS: f64 = 0.70;
/// A face with no exact surface whose lean changes by more than this (15 degrees) is round.
const TURNS: f64 = 15.0 * std::f64::consts::PI / 180.0;
/// A face that leans less than this from the hole (sine) is measured across it.
pub(crate) const UPRIGHT: f64 = 0.01;
/// A wall of this or less (mm): the two meet, and there is no wall to measure. The end of a hole
/// that is open at one side lies a bit off the side in some files.
pub(crate) const MEET: f64 = 1e-3;
const MEET_OPEN: f64 = 1e-2;
/// A wall or a hole this much beyond the limit (mm) still counts as the limit: radii of a file in
/// inches are rounded, and 1.00 mm comes out as 0.999998 (CamCraftLabs#1621).
pub(crate) const SLACK: f64 = 1e-3;
/// The mesh of a face that is measured on its mesh may be this far off (mm).
pub(crate) const MESH: f64 = 0.1;
/// The places that a ray goes from and to are this far inside their faces (mm).
const INSIDE: f64 = 5e-3;
/// A piece whose thinnest place is hidden is cut in four this many times.
const CUTS: u8 = 4;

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
    /// The thinnest short ledge at a groove (`hole_ledge.rs`): it is a note, and hides no other wall.
    pub ledge: Option<Wall>,
    /// Walls to faces that can be measured on the mesh only.
    pub rough: Vec<Wall>,
    /// The places in [`Part::floors`] of the findings of MACH-THIN-WALL that the least wall tells with the least value (CamCraftLabs#1660).
    pub told: BTreeSet<usize>,
}

impl Found {
    pub fn add(&mut self, wall: Wall, exact: bool) {
        if !exact {
            self.rough.push(wall);
        } else if self.least.is_none_or(|w| wall.web < w.web) {
            self.least = Some(wall);
        }
    }

    fn add_ledge(&mut self, wall: Wall) {
        if self.ledge.is_none_or(|w| wall.web < w.web) {
            self.ledge = Some(wall);
        }
    }

    pub fn join(&mut self, more: Found) {
        self.rough.extend(more.rough);
        self.told.extend(more.told);
        more.least.into_iter().for_each(|w| self.add(w, true));
        more.ledge.into_iter().for_each(|w| self.add_ledge(w));
    }
}

/// The part with what the searches of its holes share.
pub(crate) struct Part<'a> {
    pub brep: &'a Brep,
    pub mesh: &'a Mesh,
    pub next: Next,
    /// The edges of each face.
    pub edges: Vec<Vec<usize>>,
    boxes: Vec<[V; 2]>,
    surfaces: Vec<OnceCell<Option<Surface>>>,
    /// Walls from this on are thick enough.
    pub min_wall: f64,
    /// The faces of each finding of MACH-THIN-WALL: a wall is left to it only when it is in here.
    pub floors: &'a [Vec<usize>],
    /// The walls of all holes and cuts.
    walls: BTreeSet<usize>,
}

impl<'a> Part<'a> {
    pub fn new(
        brep: &'a Brep,
        mesh: &'a Mesh,
        min_wall: f64,
        floors: &'a [Vec<usize>],
    ) -> Part<'a> {
        let mut edges = vec![Vec::new(); brep.faces.len()];
        for (i, e) in brep.edges.iter().enumerate() {
            for f in &e.faces {
                edges.get_mut(*f).into_iter().for_each(|x| x.push(i));
            }
        }
        Part {
            edges,
            brep,
            mesh,
            next: Next::new(brep),
            boxes: brep.faces.iter().map(|f| bounds(&f.vertices)).collect(),
            surfaces: brep.faces.iter().map(|_| OnceCell::new()).collect(),
            min_wall,
            floors,
            walls: BTreeSet::new(),
        }
    }

    /// The cones of holes are about the axis of the hole, which is known better than a cone alone
    /// tells.
    pub fn learn(&mut self, holes: &[Stack]) {
        self.walls
            .extend(holes.iter().flat_map(|h| h.faces.iter().copied()));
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
            let own = [&hole.faces, &hole.floors, &hole.steps];
            let own = own.iter().any(|all| all.contains(&f.id));
            if to > WIDEST * self.min_wall + MESH || own || !counts(f.id) {
                continue;
            }
            let opens = hole.beside.contains(&f.id);
            let out = self.come_out_at(hole, f);
            let mouth = f.kind == "plane" && dot(f.normal, hole.axis).abs() >= OPENS;
            let mouth = mouth && !out.is_empty();
            let told = self.told_as_floor(hole, f);
            // A face is left out only for the part of the hole that it belongs to.
            let measured =
                |s: &&Section| !told.contains(&s.wall) && (!mouth || behind(hole, &out, s));
            let mut sections: Vec<Section> =
                hole.sections.iter().filter(measured).copied().collect();
            let mut parts = Vec::new();
            if !opens {
                parts = self.square_parts(hole, &sections, f);
            }
            let near = to <= self.min_wall + MESH;
            if sections.is_empty() || (!near && parts.is_empty()) {
                continue;
            }
            let edge = self.breaks_edge(hole, f);
            let side = |s: &Section| edge.as_ref().is_none_or(|at| behind(hole, at, s));
            sections.retain(side);
            parts.retain(|(s, _)| side(s));
            if near {
                let crosses = opens && self.crosses(hole, f);
                if crosses && f.kind != "plane" {
                    found.join(self.skin(hole, sections.iter(), f));
                    continue;
                }
                let met =
                    |s: &&Section| opens && (out.contains(&s.wall) || runs_out(hole, &out, s));
                if crosses {
                    found.join(self.skin(hole, sections.iter().filter(met), f));
                }
                let free = sections.iter().filter(|s| !met(s));
                parts.extend(free.map(|s| (*s, Way::Near)));
                if !opens {
                    let ends = hole.ends.iter().filter(measured).filter(|s| side(s));
                    parts.extend(ends.map(|s| (*s, Way::Near)));
                }
            }
            if !parts.is_empty() {
                let mut look = self.look(hole, f, parts);
                let at_it = hole.sections.iter().filter(|s| out.contains(&s.wall));
                look.mouth = at_it.copied().collect();
                looks.push((look, f));
            }
        }
        found.join(self.search(hole, looks, None));
        found
    }

    /// The parts of the hole to measure square to a leaning side: those that end at a flat face at
    /// which the side ends too. The wall is thinnest there, and the way square to the side is less
    /// than the way across.
    pub(crate) fn square_parts(
        &self,
        hole: &Stack,
        sections: &[Section],
        f: &Face,
    ) -> Vec<(Section, Way)> {
        let leans = match self.surface(f) {
            Some(Surface::Flat) => (UPRIGHT..STEEP).contains(&dot(f.normal, hole.axis).abs()),
            Some(Surface::Round {
                axis,
                slope,
                inside,
                ..
            }) => {
                // The rim of a countersink is measured across, as the rim that it is.
                let sunk = inside && slope != 0.0 && self.walls.contains(&f.id);
                // A round face across the hole has no one lean: the shortest way is its wall.
                let level = dot(axis, hole.axis).abs();
                !sunk && level > ALONG && (slope.abs() > UPRIGHT || level < 1.0 - 1e-4)
            }
            // The mesh says how it leans.
            None => {
                let lean = |(n, _): (V, V)| dot(n, hole.axis).abs() / len(n).max(1e-12);
                let [lo, hi] = span(facets(f).map(lean));
                // One that turns away from the hole is round across it: again the shortest way.
                let turns = hi.min(1.0).asin() - lo.min(1.0).asin() > TURNS;
                !turns && facets(f).map(lean).any(|x| (UPRIGHT..STEEP).contains(&x))
            }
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
        let all = sections.iter().filter(ends_there);
        all.map(|s| (*s, Way::Square)).collect()
    }

    pub(crate) fn look<'b>(
        &self,
        hole: &'b Stack,
        f: &Face,
        parts: Vec<(Section, Way)>,
    ) -> Look<'b> {
        let surface = self.surface(f);
        Look {
            hole,
            parts,
            surface,
            face: f.id,
            limit: self.min_wall + if surface.is_some() { 0.0 } else { MESH },
            mouth: Vec::new(),
            over: self.told_over(hole, f),
        }
    }

    /// The least wall from the hole to the faces, the piece with the thinnest one first. With
    /// `pair` they are the walls of that other hole, at any angle: a wall of it that this one meets
    /// is left out.
    pub(crate) fn search(
        &self,
        hole: &Stack,
        faces: Vec<(Look, &Face)>,
        pair: Option<&Stack>,
    ) -> Found {
        let mut found = Found::default();
        let mut cells: Vec<Cell> = Vec::new();
        for (look, f) in &faces {
            add_cells(look, f, &mut cells);
        }
        let meet = if hole.cut { MEET_OPEN } else { MEET };
        while let Some(c) = take_least(&mut cells) {
            if let Some(other) = pair.filter(|_| c.web <= meet) {
                let wall = other.wall_of(c.face);
                cells.retain(|x| x.face != c.face && !wall.contains(&x.face));
                continue;
            }
            let Some((look, f)) = faces.iter().find(|l| l.0.face == c.face) else {
                continue;
            };
            if c.web <= meet || self.told_by_the_flat(look, &c, f) {
                // Nothing of the wall is left there: the report names the place. (A face far inside is
                // a pin in the hole.)
                if c.web.abs() <= meet && touches(hole, look, &c) {
                    found.rough.push(Wall {
                        web: 0.0,
                        face: c.face,
                    });
                }
                cells.retain(|x| x.face != c.face);
                continue;
            }
            let web = match c.way {
                Way::Near => look.wall(&c),
                Way::Square => (dot(c.normal(), hole.axis).abs() < STEEP).then_some(c.web),
            };
            let there = |f: usize| f == c.face || pair.is_some_and(|h| h.floors.contains(&f));
            let seen = || {
                let [from, to] = look.line(&c, INSIDE);
                if pair.is_some_and(|h| h.is_open_before(hole, [from, to], c.normal())) {
                    return false;
                }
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
            let within = || pair.is_none_or(|h| self.is_within(hole, h, look, &c));
            let Some(web) = web.filter(|_| seen() && within()) else {
                if c.cuts < CUTS {
                    cells.extend(look.split(&c));
                }
                continue;
            };
            let face = c.face;
            let wall = Wall { web, face };
            if look.surface.is_some() {
                if pair.is_none() && web < self.min_wall - SLACK && self.is_ledge(hole, &c, f) {
                    // The search goes on: a thicker wall beside the ledge is a fault all the same.
                    found.add_ledge(wall);
                    cells.retain(|x| x.face != face || x.wall() != c.wall());
                    continue;
                }
                found.least = (web < self.min_wall - SLACK).then_some(wall);
                // The least wall tells the MACH-THIN-WALL finding over its floor or step (CamCraftLabs#1660).
                if pair.is_none()
                    && let Some(k) = look.over.get(&c.wall())
                {
                    found.told.extend(k.iter().copied());
                }
                break;
            }
            found.rough.push(wall);
            cells.retain(|x| x.face != c.face);
        }
        found
    }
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
