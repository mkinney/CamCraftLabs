//! The least wall beside a hole, wherever it is along the hole and whatever shape the other side has
//! (MACH-HOLE-EDGE, CamCraftLabs#1618 and #1620): flat and leaning sides, cylinders, cones, the end of
//! a slot, another hole. `hole_side.rs` has the flat sides along the hole with the edge distance.
//! Provenance: our own geometry (the thinnest piece first, one ray to see that only material is there).

use crate::brep::{Brep, Face};
use crate::geom::{Mesh, V, add, dot, len, scale, sub, unit};
use crate::hole_cone::{cone, outline};
use crate::hole_stack::{Next, Stack};
use crate::hole_wall_cell::{Cell, Look, Surface};
use std::cell::OnceCell;

/// A face that leans more than this from the hole (sine, just under 45 degrees) is an end of it and
/// no side, as in hole_open.rs.
const STEEP: f64 = 0.70;
/// A wall of this or less (mm): the two meet, and there is no wall to measure.
const MEET: f64 = 1e-3;
/// The mesh of a face that is measured on its mesh may be this far off (mm).
const MESH: f64 = 0.1;
/// The place that a ray goes to is this far inside the piece of the face (mm).
const INSIDE: f64 = 5e-3;
/// A piece whose thinnest place is hidden is cut in four this many times.
const CUTS: u8 = 4;
/// The wall of a cut within this angle (sine) of its end is the flat wall of the slot.
const END: f64 = 0.02;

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

/// The part with what the searches of its holes share.
pub(crate) struct Part<'a> {
    brep: &'a Brep,
    mesh: &'a Mesh,
    pub next: Next,
    boxes: Vec<[V; 2]>,
    surfaces: Vec<OnceCell<Option<Surface>>>,
    /// Walls from this on are thick enough.
    min_wall: f64,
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
            let face = self.brep.faces.get(f).filter(|f| f.kind == "cone");
            let line = face.and_then(|f| outline(h.origin, h.axis, f));
            let ends = line.and_then(|l| Some((*l.first()?, *l.last()?)));
            if let (Some((a, b)), Some(known)) = (ends, self.surfaces.get_mut(f)) {
                let slope = (b[1] - a[1]) / (b[0] - a[0]);
                *known = OnceCell::from(Some(Surface::Round {
                    o: h.origin,
                    axis: h.axis,
                    r: a[1] - a[0] * slope,
                    slope,
                }));
            }
        }
    }

    /// The exact surface of a face, `None` when the check cannot measure to it.
    fn surface(&self, f: &Face) -> Option<Surface> {
        let find = || match f.kind.as_str() {
            "plane" => Some(Surface::Flat),
            "cylinder" => Some(Surface::Round {
                o: f.origin?,
                axis: unit(f.axis?),
                r: f.radius?,
                slope: 0.0,
            }),
            "cone" => {
                let (o, axis, r, slope) = cone(self.brep, &self.next, f)?;
                Some(Surface::Round { o, axis, r, slope })
            }
            _ => None,
        };
        self.surfaces.get(f.id).and_then(|s| *s.get_or_init(find))
    }

    fn box_of(&self, hole: &Stack) -> [V; 2] {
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
        let near = |f: &&Face| {
            let to = self.boxes.get(f.id).map(|b| apart(&mine, b));
            to.is_some_and(|x| x <= self.min_wall + MESH)
                && !hole.faces.contains(&f.id)
                && !hole.beside.contains(&f.id)
                && counts(f.id)
        };
        let faces = self.brep.faces.iter().filter(near);
        self.search(hole, faces, false).unwrap_or_default()
    }

    /// The least wall between two holes, seen across each of them; `None` when they meet, and when
    /// they are parallel cylinders, for which the distance of the axes is enough.
    pub fn between(&self, a: &Stack, b: &Stack) -> Option<Found> {
        let parallel = dot(a.axis, b.axis).abs() > 1.0 - 1e-6;
        if (parallel && a.is_plain() && b.is_plain())
            || apart(&self.box_of(a), &self.box_of(b)) > self.min_wall + MESH
            || b.faces.iter().any(|f| a.beside.contains(f))
        {
            return None;
        }
        let walls = |of: &[usize]| -> Vec<&Face> {
            of.iter().filter_map(|f| self.brep.faces.get(*f)).collect()
        };
        let mut one = self.search(a, walls(&b.faces).into_iter(), true)?;
        let other = self.search(b, walls(&a.faces).into_iter(), true)?;
        one.rough.extend(other.rough);
        let both = [one.least, other.least].into_iter().flatten();
        one.least = both.min_by(|x, y| x.web.total_cmp(&y.web));
        Some(one)
    }

    /// The least wall across the hole to the faces, the piece with the thinnest one first. With
    /// `pair` they are the walls of another hole, at any angle: `None` when the two meet.
    fn search<'f>(
        &self,
        hole: &Stack,
        faces: impl Iterator<Item = &'f Face>,
        pair: bool,
    ) -> Option<Found> {
        let mut found = Found::default();
        let mut looks: Vec<Look> = Vec::new();
        let mut cells: Vec<Cell> = Vec::new();
        for f in faces {
            let look = self.look(hole, f);
            add_cells(&look, f, &mut cells);
            looks.push(look);
        }
        while let Some(c) = take_least(&mut cells) {
            if pair && c.web <= MEET {
                return None;
            }
            if c.web <= MEET || hole.wedge.is_some_and(|w| at_the_end(hole, &c, w)) {
                cells.retain(|x| x.face != c.face);
                continue;
            }
            let Some(look) = looks.iter().find(|l| l.face == c.face) else {
                continue;
            };
            let side = pair || dot(c.normal(), hole.axis).abs() < STEEP;
            if !(side && self.sees(hole, &c)) {
                if c.cuts < CUTS {
                    cells.extend(look.split(&c));
                }
                continue;
            }
            let wall = Wall {
                web: c.web,
                face: c.face,
            };
            if look.exact {
                found.least = (c.web < self.min_wall - 1e-6).then_some(wall);
                break;
            }
            found.rough.push(wall);
            cells.retain(|x| x.face != c.face);
        }
        Some(found)
    }

    fn look<'b>(&self, hole: &'b Stack, f: &Face) -> Look<'b> {
        let exact = self.surface(f);
        Look {
            hole,
            surface: exact.unwrap_or(Surface::Flat),
            face: f.id,
            exact: exact.is_some(),
            limit: self.min_wall + if exact.is_some() { 0.0 } else { MESH },
        }
    }

    /// Across the hole, from its axis to the thinnest place of the piece, comes the wall of the hole
    /// first and then the face, with the material between them.
    fn sees(&self, hole: &Stack, c: &Cell) -> bool {
        let p = c.place(INSIDE);
        let across = hole.across(p);
        let (far, d) = (len(across), unit(across));
        let r = c.section.radius(hole.depth(p));
        // The flat triangles of a wall lie inside its circle, by about a hundredth of the radius.
        let start = far - (r * 0.98 - MEET).max(r / 2.0);
        let mut o = sub(p, scale(d, start));
        let (mut gone, mut wall, mut face) = (0.0, false, false);
        for _ in 0..8 {
            let Some((t, tri)) = self.mesh.hit(o, d) else {
                break;
            };
            let Some(tri) = self.mesh.tris.get(tri) else {
                break;
            };
            gone += t;
            // The triangles of the two can lie past each other when the wall is very thin.
            let thin = c.web < 3.0 * MESH;
            if hole.faces.contains(&tri.face) && (!face || thin) {
                wall = true;
            } else if tri.face == c.face && (wall || thin) && dot(tri.n, d) > 0.0 {
                face = true;
            } else {
                break;
            }
            if wall && face {
                return (gone - start).abs() < 3.0 * MESH;
            }
            o = add(o, scale(d, t + 1e-7));
            gone += 1e-7;
        }
        false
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

/// The thinnest place is where the round wall of a cut ends and the flat wall of the slot begins:
/// the check of walls between flat faces has that one.
fn at_the_end(hole: &Stack, c: &Cell, wedge: [V; 2]) -> bool {
    let d = unit(hole.across(c.place(0.0)));
    wedge.iter().any(|n| dot(*n, d) < END)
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
fn apart(a: &[V; 2], b: &[V; 2]) -> f64 {
    (0..3)
        .map(|k| (a[0][k] - b[1][k]).max(b[0][k] - a[1][k]))
        .fold(f64::MIN, f64::max)
}
