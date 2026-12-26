//! What there is to cut in one clamping of the Make it page (CamCraftLabs#1295): holes, counterbores,
//! pockets, openings and chamfers, and the faces that the page has no step for.
//! Provenance: our own geometry on the B-rep faces, the hole groups and the piece that comes free.

use super::depth;
use super::places::Share;
use super::route::{ALIGN, Clamp, Kind};
use super::steps::BELOW;
use super::{slit, stock, tools};
use crate::analysis::Analysis;
use crate::brep::{Brep, Face};
use crate::cbore;
use crate::cyl::{self, CylGroup};
use crate::geom::{Mesh, V, dot};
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
    /// How deep, from where the tool starts to cut, mm.
    pub depth: f64,
    /// Where its walls start and end, from the top of this side, mm.
    pub start: f64,
    pub end: f64,
    pub through: bool,
    /// Something of the part is behind the far end, such as the other wall of a pocket.
    pub behind: bool,
    /// Milled, and not drilled: a counterbore or a wide hole.
    pub milled: bool,
    /// The thread that this is the tap drill of, and whether the design says so.
    pub thread: Option<(String, bool)>,
}

impl Holes {
    /// How much deeper than its end a milled hole is cut, mm: in the first clamping an open one goes
    /// a little into the rest of the block.
    pub fn below(&self, first: bool) -> f64 {
        if self.through && !self.behind && first {
            BELOW
        } else {
            0.0
        }
    }
}

/// What one clamping cuts, beside the top, the outline and the rest of the block.
#[derive(Debug, Default)]
pub struct Features {
    pub holes: Vec<Holes>,
    /// The deepest pocket or step, from the top of this side, mm.
    pub pocket: Option<f64>,
    /// The floors of all pockets and steps: the face, and how deep it is.
    pub floors: Vec<(usize, f64)>,
    /// Which end mill cuts how deep; known when the end mills are.
    pub share: Share,
    /// An opening through the part that is no hole.
    pub opening: bool,
    /// The walls of the openings.
    pub windows: Vec<usize>,
    /// How wide the slits without a floor are, mm.
    pub slits: Vec<f64>,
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
    let high = stock::level(brep, d);
    for g in groups.iter().filter(|g| g.is_hole()).filter(along) {
        if !g.faces.iter().any(cuts) {
            continue;
        }
        let over = over(&sinks, g);
        let reach = depth::reach(brep, mesh, g, d, over.is_some());
        // Another hole on the same line, which the tool cuts from the other side.
        if reach.as_ref().is_some_and(|r| !r.faces.iter().any(cuts)) {
            continue;
        }
        done.extend(&g.faces);
        done.extend(depth::ends(brep, g));
        let sink = sinks
            .iter()
            .find(|c| g.faces.iter().any(|f| c.faces.contains(f)));
        done.extend(sink.iter().flat_map(|c| &c.faces));
        let diameter = 2.0 * g.radius;
        let milled = sink.is_some() || diameter > DRILL_MOST;
        let reach = reach.filter(|r| milled || r.has_room(diameter));
        let Some(reach) = reach else {
            out.shaped.extend(&g.faces);
            continue;
        };
        let thread = a.tapped.iter().find(|t| {
            let mut own = t.holes.iter().flat_map(|h| &h.faces);
            own.any(|f| reach.faces.contains(f))
        });
        let hole = Holes {
            count: 1,
            diameter,
            // The bore under a counterbore is drilled first, from the top of the counterbore.
            depth: match (sink, over) {
                (Some(c), _) => c.depth,
                (None, Some(c)) if !milled => reach.long + c.depth,
                _ => reach.long,
            },
            start: high - reach.from,
            end: high - reach.to,
            through: sink.is_none() && reach.through,
            behind: reach.room.is_some(),
            milled,
            // A screw goes through the hole under a counterbore: no thread there unless it is said.
            thread: thread
                .map(|t| (t.thread.clone(), t.confirmed))
                .filter(|(_, sure)| !milled && (*sure || over.is_none())),
        };
        let same = |h: &&mut Holes| {
            let near = |a: f64, b: f64| (a - b).abs() < 0.01;
            near(h.diameter, hole.diameter)
                && near(h.depth, hole.depth)
                && near(h.start, hole.start)
                && near(h.end, hole.end)
                && (h.through, h.milled) == (hole.through, hole.milled)
                && h.behind == hole.behind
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
                    out.floors.push((f.id, deep));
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
        let own = |f: usize| cuts(&f) && !found.windows.contains(&f);
        out.slits = slit::find(brep, mesh, d, own);
        out.windows = found.windows;
    }
    out
}

/// The slits that the first end mill of `mills` cannot cut with the outline are openings, which the
/// last one cuts.
pub fn cut_slits(all: &mut [Features], mills: &[f64]) {
    let Some(first) = mills.first() else {
        return;
    };
    for f in all {
        f.opening |= f.slits.iter().any(|wide| !tools::fits(*first, *wide));
    }
}

/// The counterbore over the bore `g`.
fn over<'a>(sinks: &'a [cbore::Counterbore], g: &CylGroup) -> Option<&'a cbore::Counterbore> {
    let own = |c: &&cbore::Counterbore| c.hole_faces.iter().any(|f| g.faces.contains(f));
    sinks.iter().find(own)
}

/// The highest point of `faces` along `d`.
fn level<'a>(faces: impl Iterator<Item = &'a Face>, d: V) -> f64 {
    let points = faces.flat_map(|f| f.vertices.iter());
    points.map(|v| dot(*v, d)).fold(f64::MIN, f64::max)
}

/// The narrowest places of the part for an end mill, in mm: twice each inside corner, the widths
/// of the pockets, slots and slits, and the milled holes.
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
        .chain(all.iter().flat_map(|f| f.slits.iter().copied()))
        .chain(holes.map(|h| h.diameter))
        .collect()
}
