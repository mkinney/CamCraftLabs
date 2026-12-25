//! What there is to cut in one clamping of the Make it page (CamCraftLabs#1295): holes, counterbores,
//! pockets, openings and chamfers, and the faces that the page has no step for.
//! Provenance: our own geometry on the B-rep faces, the hole groups and the piece that comes free.

use super::route::{ALIGN, Clamp, Kind};
use crate::analysis::Analysis;
use crate::brep::{Brep, Face};
use crate::cbore;
use crate::cyl::{self, CylGroup};
use crate::geom::{Mesh, V, dot, len, scale, sub};
use crate::holes;
use crate::loose;
use crate::settings::Settings;

/// A wider hole is milled: many small drill chucks take no thicker shank. Our own choice, mm.
pub const DRILL_MOST: f64 = 12.7;
/// The openings looked for are at least this wide, mm: three times this tool.
const FINE_TOOL: f64 = 1.0;

/// Holes of one size, all cut in the same way.
#[derive(Debug, Clone)]
pub struct Holes {
    pub count: usize,
    pub diameter: f64,
    /// How deep, from where the hole starts, mm.
    pub depth: f64,
    pub through: bool,
    /// Milled, and not drilled: a counterbore or a wide hole.
    pub milled: bool,
    /// The thread that this is the tap drill of, and whether the design says so.
    pub thread: Option<(String, bool)>,
}

/// What one clamping cuts, beside the top, the outline and the rest of the block.
#[derive(Debug, Default)]
pub struct Features {
    pub holes: Vec<Holes>,
    /// The deepest pocket or step, from the top of this side, mm.
    pub pocket: Option<f64>,
    /// An opening through the part that is no hole.
    pub opening: bool,
    pub chamfer: bool,
    /// The faces with a shape that no step here cuts.
    pub shaped: Vec<usize>,
}

/// The features of `clamp`.
pub fn find(
    (brep, mesh): (&Brep, &Mesh),
    a: &Analysis,
    clamp: &Clamp,
    after: &[Clamp],
    s: &Settings,
) -> Features {
    let d = clamp.setup.direction;
    let cuts = |f: &usize| clamp.setup.faces.contains(f);
    let mut out = Features::default();
    let mut done: Vec<usize> = Vec::new();
    let sinks = cbore::find(brep);
    let groups = cyl::groups(brep);
    let along = |g: &&CylGroup| dot(g.axis, d).abs() > ALIGN;
    for g in groups.iter().filter(|g| g.is_hole()).filter(along) {
        if !g.faces.iter().any(cuts) {
            continue;
        }
        done.extend(&g.faces);
        done.extend(ends(brep, g));
        let sink = sinks
            .iter()
            .find(|c| g.faces.iter().any(|f| c.faces.contains(f)));
        done.extend(sink.iter().flat_map(|c| &c.faces));
        let diameter = 2.0 * g.radius;
        let milled = sink.is_some() || diameter > DRILL_MOST;
        let thread = a.tapped.iter().find(|t| {
            let mut own = t.holes.iter().flat_map(|h| &h.faces);
            own.any(|f| g.faces.contains(f))
        });
        let hole = Holes {
            count: 1,
            diameter,
            depth: sink.map_or(g.depth, |c| c.depth),
            through: sink.is_none() && (holes::is_through(brep, g) || under_sink(&sinks, g)),
            milled,
            // A screw goes through the hole under a counterbore: no thread there unless it is said.
            thread: thread
                .map(|t| (t.thread.clone(), t.confirmed))
                .filter(|(_, sure)| !milled && (*sure || !under_sink(&sinks, g))),
        };
        let same = |h: &&mut Holes| {
            let near = |a: f64, b: f64| (a - b).abs() < 0.01;
            near(h.diameter, hole.diameter)
                && near(h.depth, hole.depth)
                && (h.through, h.milled) == (hole.through, hole.milled)
                && h.thread == hole.thread
        };
        match out.holes.iter_mut().find(same) {
            Some(h) => h.count += 1,
            None => out.holes.push(hole),
        }
    }
    let top = level(brep.faces.iter(), d);
    for f in brep
        .faces
        .iter()
        .filter(|f| cuts(&f.id) && !done.contains(&f.id))
    {
        let lean = dot(f.normal, d);
        match f.kind.as_str() {
            "plane" if lean > ALIGN => {
                let deep = top - level(std::iter::once(f), d);
                if deep > 0.01 {
                    out.pocket = Some(out.pocket.map_or(deep, |p: f64| p.max(deep)));
                }
            }
            "plane" if lean.abs() < 1.0 - ALIGN || lean < -ALIGN => {}
            "cylinder" if f.axis.is_some_and(|x| dot(x, d).abs() > ALIGN) => {}
            _ if a.tools.iter().any(|t| t.faces.contains(&f.id)) => out.chamfer = true,
            _ => out.shaped.push(f.id),
        }
    }
    if clamp.kind == Kind::First {
        let fine = Settings {
            tool_min_radius: FINE_TOOL / 2.0,
            ..s.clone()
        };
        let after: Vec<_> = after.iter().map(|c| c.setup.clone()).collect();
        let found = loose::find(brep, mesh, &clamp.setup, &after, &fine);
        out.opening = found.windows.iter().any(|f| !done.contains(f));
    }
    out
}

/// The bore under a counterbore goes on to the other side.
fn under_sink(sinks: &[cbore::Counterbore], g: &CylGroup) -> bool {
    let own = |c: &&cbore::Counterbore| c.hole_faces.iter().any(|f| g.faces.contains(f));
    sinks.iter().any(|c| own(&c))
}

/// The floor and the drill point of a hole: the faces that touch its wall and reach no farther out.
fn ends(brep: &Brep, g: &CylGroup) -> Vec<usize> {
    let touch = brep.edges.iter().map(|e| &e.faces);
    let touch = touch.filter(|e| e.iter().any(|f| g.faces.contains(f)));
    let inside = |f: &&Face| {
        f.vertices.iter().all(|v| {
            let q = sub(*v, g.centre);
            len(sub(q, scale(g.axis, dot(q, g.axis)))) < g.radius + 0.01
        })
    };
    let faces = touch.flatten().filter_map(|f| brep.faces.get(*f));
    faces.filter(inside).map(|f| f.id).collect()
}

/// The highest point of `faces` along `d`.
fn level<'a>(faces: impl Iterator<Item = &'a Face>, d: V) -> f64 {
    let points = faces.flat_map(|f| f.vertices.iter());
    points.map(|v| dot(*v, d)).fold(f64::MIN, f64::max)
}

/// The narrowest places of the part for an end mill, in mm: twice each inside corner, the widths
/// of the pockets and slots, and the milled holes.
pub fn narrow(brep: &Brep, floors: &[f64], clamps: &[Clamp], all: &[Features]) -> Vec<f64> {
    let upright = |g: &CylGroup| {
        clamps.iter().any(|c| {
            let own = g.faces.iter().any(|f| c.setup.faces.contains(f));
            own && dot(g.axis, c.setup.direction).abs() > ALIGN
        })
    };
    let corners = cyl::groups(brep).into_iter();
    let corners = corners.filter(|g| !g.is_hole() && upright(g));
    let holes = all.iter().flat_map(|f| &f.holes).filter(|h| h.milled);
    corners
        .map(|g| 2.0 * g.radius)
        .chain(floors.iter().copied())
        .chain(holes.map(|h| h.diameter))
        .collect()
}
