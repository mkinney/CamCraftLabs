//! The part as it is rated: in its component's own axes (CamCraftLabs#1446). The rating takes its
//! tool directions from the axes of the part, so a turn of the component in an assembly must not
//! turn them: a part that lies on its side there is still milled from its own top. What the user
//! or SolidCraft sees (the names of the faces, the points of the findings, the jaws and the cuts) is
//! where the part stands, so it goes through the placement here.
//! Provenance: our own geometry; the replies are those of SolidCraft's documented commands
//! `component.list` and `inspect.measure` (their schemas).

use crate::frame::{Frame, Place, bounds, captured, of_body, v3};
use machinability::bodies;
use machinability::brep::Brep;
use machinability::geom::{V, add, len, sub};
use serde_json::{Value, json};

/// The room between parts of different components, mm: a tool gets between them (10 is enough for the
/// default tools), and the stock round both gives no waste of its own.
const APART: f64 = 20.0;
/// How far the mesh of a round face may lie off SolidCraft's box, mm.
const NEAR: f64 = 0.5;

/// The part (or the parts) of a design.
#[derive(Debug, Clone)]
pub struct Part {
    /// In the coordinates of the rating.
    pub brep: Brep,
    /// Placements from those coordinates to the design's.
    frames: Vec<Frame>,
    /// The placement of each face; empty when all have the first one.
    of: Vec<usize>,
    /// True when a component of the part is moved or turned, or its place is not known for certain.
    pub moved: bool,
    /// True when a move is not captured yet: SolidCraft shows the part there, and its commands work
    /// on the captured place.
    pub pending: bool,
    /// False when the part was read where it is shown, and the commands work on another place.
    pub known: bool,
}

/// How SolidCraft writes the part: the whole design without names gives each part in its component's
/// own coordinates, and named bodies stand where they are in the design (`frame::export_in_place`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Export {
    Whole,
    Named,
}

/// The export for the parts `own` (without the copies), from the reply of `component.list`. A design
/// with fixture bodies has to name the part's. A single part needs no names, and neither do several
/// when one has a move that is not captured: the list does not have that place.
pub fn export(list: &Value, own: &[String], fixtures: bool) -> Export {
    let pending = || own.iter().any(|b| captured(list, b).is_some_and(|c| c.1));
    if !fixtures && (own.len() == 1 || pending()) {
        Export::Whole
    } else {
        Export::Named
    }
}

impl Part {
    /// The part, when each of its faces was read: what changes a part or holds it needs them all.
    pub fn all_read(self) -> Result<Self, String> {
        crate::whole(&self.brep).map(|()| self)
    }

    /// A part that is not moved.
    pub fn still(brep: Brep) -> Part {
        Part {
            brep,
            frames: vec![Frame::DESIGN],
            of: Vec::new(),
            moved: false,
            pending: false,
            known: true,
        }
    }

    /// The parts `own` as [`Export::Whole`] gives them. Several come here only with a move that is not
    /// captured; their points then stay in the coordinates of the file.
    pub fn whole(brep: Brep, list: &Value, own: &[String]) -> Part {
        let found: Vec<_> = own.iter().filter_map(|b| captured(list, b)).collect();
        let frame = match found.as_slice() {
            [one] if own.len() == 1 => Some(one.0),
            _ => None,
        };
        Part {
            frames: vec![frame.unwrap_or(Frame::DESIGN)],
            moved: own.iter().any(|b| of_body(list, b) != Place::Unmoved),
            pending: found.iter().any(|c| c.1),
            ..Part::still(brep)
        }
    }

    /// The parts `own` as [`Export::Named`] gives them, in their own axes. `measured` gives
    /// the reply of `inspect.measure`; it is asked only when they have different placements.
    pub fn named<E>(
        brep: Brep,
        list: &Value,
        own: &[String],
        measured: impl FnOnce() -> Result<Value, E>,
    ) -> Result<Part, E> {
        let found: Vec<_> = own.iter().map(|b| captured(list, b)).collect();
        let mut part = Part::still(brep);
        if found.iter().flatten().any(|c| c.1) {
            (part.moved, part.pending, part.known) = (true, true, false);
            return Ok(part);
        }
        let placed = |c: &Option<(Frame, bool)>| c.map_or(Frame::DESIGN, |c| c.0);
        let frames: Vec<Frame> = found.iter().map(placed).collect();
        part.moved = frames.iter().any(|f| *f != Frame::DESIGN);
        let Some(first) = frames.first().filter(|_| part.moved) else {
            return Ok(part);
        };
        if frames.iter().all(|f| f == first) {
            part.frames = vec![*first];
        } else {
            part.side_by_side(own, &frames, &measured()?);
        }
        part.enter();
        Ok(part)
    }

    /// Puts the parts of each placement in their own axes, beside the others and on one floor: each
    /// then has the findings that it has alone. In one another, or one higher than the other, they
    /// would hide each other's faces from the tool.
    fn side_by_side(&mut self, own: &[String], frames: &[Frame], measured: &Value) {
        let all = bodies::bodies(&self.brep);
        let placed: Vec<Frame> = (0..all.count)
            .map(|k| {
                let solid = bodies::part(&self.brep, &all, k).0;
                let found = body_of(&solid, own, measured).and_then(|i| frames.get(i));
                found.copied().unwrap_or(Frame::DESIGN)
            })
            .collect();
        let mut groups: Vec<Frame> = Vec::new();
        for f in &placed {
            if !groups.contains(f) {
                groups.push(*f);
            }
        }
        let group = |k: &usize| groups.iter().position(|g| Some(g) == placed.get(*k));
        self.of = all.of.iter().map(|k| group(k).unwrap_or(0)).collect();
        let mut last: Option<[V; 2]> = None;
        for (g, frame) in groups.iter_mut().enumerate() {
            let of = self.brep.faces.iter().zip(&self.of);
            let faces = of.filter(|(_, x)| **x == g).map(|(f, _)| f);
            let points = faces.flat_map(|f| f.vertices.iter().map(|p| frame.exact_in(*p)));
            let Some(mut room) = span(points) else {
                continue;
            };
            if let Some([lo, hi]) = last {
                let by = [hi[0] + APART - room[0][0], 0.0, lo[2] - room[0][2]];
                *frame = frame.seen_from(by);
                room = room.map(|p| add(p, by));
            }
            last = Some(room);
        }
        self.frames = groups;
    }

    /// The placement of the face `face`.
    fn frame(&self, face: Option<usize>) -> &Frame {
        let k = face.and_then(|f| self.of.get(f)).copied().unwrap_or(0);
        self.frames.get(k).unwrap_or(&Frame::DESIGN)
    }

    /// Takes the shape from the design's coordinates to those of the rating.
    fn enter(&mut self) {
        let mut brep = self.take();
        let point = |f, p| self.point_in(f, p);
        map(&mut brep, point, |f, d| self.frame(f).exact_dir_in(d));
        self.brep = brep;
    }

    /// Takes the shape out; the placement stays.
    pub fn take(&mut self) -> Brep {
        let empty = Brep {
            volume: 0.0,
            faces: Vec::new(),
            edges: Vec::new(),
        };
        std::mem::replace(&mut self.brep, empty)
    }

    /// The shape where it stands in the design.
    pub fn in_design(&self) -> Brep {
        let mut brep = self.brep.clone();
        map(&mut brep, |f, p| self.out(f, p), |f, d| self.turn(f, d));
        brep
    }

    /// The point `p` at the face `face`, in the design.
    pub fn out(&self, face: Option<usize>, p: V) -> V {
        self.frame(face).out(p)
    }

    /// The direction `d` at the face `face`, in the design.
    pub fn turn(&self, face: Option<usize>, d: V) -> V {
        self.frame(face).turn(d)
    }

    /// The point `p` of the design in the coordinates of the rating at the face `face`.
    pub fn point_in(&self, face: Option<usize>, p: V) -> V {
        self.frame(face).exact_in(p)
    }

    /// The one placement of all the parts, and none when they have different ones: then the shape of the
    /// rating is not that of the design.
    pub fn one_place(&self) -> Option<&Frame> {
        match self.frames.as_slice() {
            [one] => Some(one),
            _ => None,
        }
    }

    /// The command that a fix of the one part runs, and its parameters, from the ones planned in the
    /// coordinates of the rating. `solid.cylinder` takes a place in the design. A recorded feature
    /// has its points in the component's own coordinates, as the rating has them, and
    /// `solid.offset_face` takes them in the design's (frame.rs), so for a moved part the feature
    /// itself is added.
    pub fn command(&self, command: &str, params: &Value) -> (String, Value) {
        let mut out = params.clone();
        match command {
            "solid.cylinder" => {
                if let Some(p) = v3(&params["base"]) {
                    out["base"] = json!(self.out(None, p));
                }
                if let Some(d) = v3(&params["axis"]) {
                    out["axis"] = json!(self.turn(None, d));
                }
            }
            "solid.offset_face" if self.moved => {
                // A plain number would be in the design's own unit (lengths.rs).
                let distance = params["distance"].as_f64().map(crate::lengths::mm);
                let feature = json!({"type": "offset_face", "faces": params["faces"],
                    "distance": distance, "body": params["body"]});
                return ("timeline.add".into(), json!({ "feature": feature }));
            }
            _ => {}
        }
        (command.into(), out)
    }
}

/// The box round `points`; none when there are none.
fn span(points: impl Iterator<Item = V>) -> Option<[V; 2]> {
    points.fold(None, |b, p| {
        let [lo, hi] = b.unwrap_or([p, p]);
        let k = [0, 1, 2];
        Some([k.map(|k| lo[k].min(p[k])), k.map(|k| hi[k].max(p[k]))])
    })
}

/// The place in `own` of the body that `solid` is or, for one lump of a body in several, is part of:
/// the smallest one that it lies in.
fn body_of(solid: &Brep, own: &[String], measured: &Value) -> Option<usize> {
    if let Some(name) = bodies::name(measured, solid)
        && let Some(i) = own.iter().position(|b| *b == name)
    {
        return Some(i);
    }
    let (lo, hi) = solid.bbox();
    let size = |i: usize| -> Option<f64> {
        let [a, b] = bounds(measured, own.get(i)?)?;
        let inside = (0..3).all(|k| a[k] - NEAR <= lo[k] && hi[k] <= b[k] + NEAR);
        inside.then_some(len(sub(b, a)))
    };
    let found = (0..own.len()).filter_map(|i| Some((size(i)?, i)));
    found.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, i)| i)
}

/// Maps every point and direction of `brep`, by the face that it belongs to.
fn map(
    brep: &mut Brep,
    point: impl Fn(Option<usize>, V) -> V,
    dir: impl Fn(Option<usize>, V) -> V,
) {
    for (i, f) in brep.faces.iter_mut().enumerate() {
        let at = Some(i);
        f.normal = dir(at, f.normal);
        f.origin = f.origin.map(|p| point(at, p));
        f.axis = f.axis.map(|d| dir(at, d));
        for v in &mut f.vertices {
            *v = point(at, *v);
        }
    }
    for e in &mut brep.edges {
        let at = e.faces.first().copied();
        for p in [&mut e.a, &mut e.b, &mut e.mid] {
            *p = point(at, *p);
        }
        e.normals = e.normals.map(|n| n.map(|d| dir(at, d)));
    }
}
