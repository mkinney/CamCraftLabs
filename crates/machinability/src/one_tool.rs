//! The one tight spot that forces a small tool (CamCraftLabs#1292): one corner, slot or pocket
//! needs a much smaller end mill than all the others, so it is worth a change of the design.
//! Provenance: our own geometry; both sizes of the text are measured on the part, so it needs no
//! list of end mill sizes. How big the step must be is our own choice, and the text says so.

use crate::access::Access;
use crate::brep::Brep;
use crate::cyl::{self, CylGroup};
use crate::edgegeo::mesh_radius;
use crate::geom::{Mesh, V, dot, unit};
use crate::hints::Hint;
use crate::hole_cross::MAX_DRILL;
use crate::plan::{Setup, faces_text};
use crate::rules::Hit;
use crate::settings::Settings;
use crate::text::{f1, tr};
use crate::walls::pocket_floors;

/// The hint speaks when all the other places take a tool at least this many times as thick.
const STEP: f64 = 2.0;
/// Axes within about 1 degree count as the same direction (as in holdgeo.rs).
const ALIGN: f64 = 0.9998;
/// These findings say already that a corner takes no tool at all, or that the part is bent.
const SILENT: [&str; 3] = ["MACH-SHARP-CORNER", "MACH-SHEET-PART", "MACH-CLOSED-FOLD"];
/// The hints that stand before this one: what can fly or break, and what saves a setup.
const BEFORE: [&str; 5] = [
    "loose_window",
    "loose_part",
    "hollow",
    "small_setup",
    "find_again",
];

/// A corner, a slot or a pocket, and the thickest tool that fits it.
struct Place {
    tool: f64,
    /// The faces that the text names.
    faces: Vec<usize>,
    /// These and the walls beside them: two places that share one belong to the same pocket.
    near: Vec<usize>,
    /// A corner, and not the width of a pocket.
    corner: bool,
}

impl Place {
    fn touches(&self, other: &Place) -> bool {
        self.near.iter().any(|f| other.near.contains(f))
    }
}

/// The tight spot.
struct Spot {
    faces: Vec<usize>,
    /// The tool that it needs, and the one that fits all the other places.
    tool: f64,
    rest: f64,
}

/// Adds the hint to the first setup of `plan` that cuts the spot.
pub(crate) fn add(
    hints: &mut [Vec<Hint>],
    (brep, mesh, acc): (&Brep, &Mesh, &Access),
    plan: &[Setup],
    hits: &[Hit],
    s: &Settings,
) {
    let said = |h: &Hit| SILENT.contains(&h.finding.rule_id.as_str());
    if hits.iter().any(said) {
        return;
    }
    let Some(spot) = find(brep, places(brep, mesh, acc, plan, s), s) else {
        return;
    };
    let cuts = |p: &Setup| p.faces.iter().any(|f| spot.faces.contains(f));
    let setup = plan.iter().position(cuts);
    let Some(list) = setup.and_then(|i| hints.get_mut(i)) else {
        return;
    };
    let text = tr!(
        "hints.one_tool",
        faces = faces_text(&spot.faces),
        small = f1(spot.tool),
        rest = f1(spot.rest),
        step = STEP
    );
    let first = |h: &Hint| BEFORE.contains(&h.id.as_str());
    let at = list.iter().rposition(first).map_or(0, |i| i + 1);
    let id = "one_tool".to_string();
    list.insert(at, Hint { id, text });
}

/// The upright corners, the bores that are milled, and the widths of the pockets and slots. A round
/// along a floor is no corner: a bull-nose end mill cuts it, however thick it is
/// (CamCraftLabs#1287).
fn places(brep: &Brep, mesh: &Mesh, acc: &Access, plan: &[Setup], s: &Settings) -> Vec<Place> {
    let upright = |g: &CylGroup| {
        let cuts = |p: &&Setup| p.faces.iter().any(|f| g.faces.contains(f));
        let axis = unit(g.axis);
        let along = |p: &Setup| dot(p.direction, axis).abs() > ALIGN;
        let mut own = plan.iter().filter(cuts).peekable();
        // A corner that no setup reaches, such as one under a lip, is one of all the others too.
        if own.peek().is_none() {
            return plan.iter().any(along);
        }
        own.all(along)
    };
    let mut out: Vec<Place> = cyl::groups(brep)
        .into_iter()
        .filter(|g| !g.is_hole() || 2.0 * g.radius > MAX_DRILL)
        .filter(upright)
        .map(|g| Place {
            tool: 2.0 * g.radius,
            near: beside(brep, &g.faces, unit(g.axis)),
            faces: g.faces,
            corner: true,
        })
        .collect();
    let floors = pocket_floors(brep, mesh, acc, s).into_iter();
    out.extend(floors.map(|f| Place {
        tool: f.width,
        faces: vec![f.face],
        near: [vec![f.face], f.walls].concat(),
        corner: false,
    }));
    out
}

/// `faces` and the flat walls along `axis` that touch them.
fn beside(brep: &Brep, faces: &[usize], axis: V) -> Vec<usize> {
    let wall = |f: &usize| {
        let face = brep.faces.get(*f);
        face.is_some_and(|f| f.kind == "plane" && dot(f.normal, axis).abs() < 0.1)
    };
    let touch = brep.edges.iter().map(|e| &e.faces);
    let touch = touch.filter(|e| e.iter().any(|f| faces.contains(f)));
    let walls = touch.flat_map(|e| e.iter().copied()).filter(wall);
    walls.chain(faces.iter().copied()).collect()
}

/// The one spot, when there is one: all places that take no tool of [`STEP`] times the smallest one
/// are in the same corner, slot or pocket, and that smallest one is the smallest tool of the
/// settings or less. The width of the pocket that a tight corner is in is no other place: when all
/// corners of the only pocket are alike, there is nothing to compare them with.
fn find(brep: &Brep, mut places: Vec<Place>, s: &Settings) -> Option<Spot> {
    places.sort_by(|a, b| a.tool.total_cmp(&b.tool));
    let tool = places.first()?.tool;
    if tool <= 0.0 || tool > 2.0 * s.tool_min_radius + 1e-6 {
        return None;
    }
    let small = places.partition_point(|p| p.tool < STEP * tool - 1e-6);
    let rest = places.get(small)?.tool;
    let mut tight: Vec<Place> = places.drain(..small).collect();
    let mut spot = tight.remove(0);
    while let Some(i) = tight.iter().position(|p| p.touches(&spot)) {
        let p = tight.remove(i);
        spot.faces.extend(p.faces);
        spot.near.extend(p.near);
    }
    let other = places.iter().any(|p| p.corner || !p.touches(&spot));
    if !tight.is_empty() || !other || curved(brep, rest) {
        return None;
    }
    let mut faces = spot.faces;
    faces.sort_unstable();
    faces.dedup();
    Some(Spot { faces, tool, rest })
}

/// A hollow face that is no plane and no cylinder, such as the drafted corner of a pocket, is
/// tighter than the tool `rest`: its size is not known well enough to speak of all the others. The
/// blend of a corner into a floor (a torus or a sphere) is no upright corner.
fn curved(brep: &Brep, rest: f64) -> bool {
    let known = ["plane", "cylinder", "torus", "sphere"];
    let faces = brep.faces.iter();
    let mut others = faces.filter(|f| !known.contains(&f.kind.as_str()));
    others.any(|f| mesh_radius(f).is_some_and(|r| r < 0.0 && -2.0 * r < rest))
}
