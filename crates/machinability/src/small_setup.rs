//! A setup for almost nothing (CamCraftLabs#1292): a setup that cuts only chamfers, or only one
//! side hole, and the ways to do without it.
//! Provenance: our own geometry; the advice is general shop practice. It gives no size and no reach
//! of a back-chamfer tool, because no catalogue page was read for them.

use crate::brep::{Brep, Face};
use crate::cyl::{self, CylGroup};
use crate::edgegeo;
use crate::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use crate::hole_cross::MAX_DRILL;
use crate::plan::{Setup, faces_text};
use crate::settings::Settings;
use crate::tapped;
use crate::text::{sentences, tr};

/// Axes within about 1 degree count as the same direction (as in holdgeo.rs).
const ALIGN: f64 = 0.9998;
/// Distances within this (mm) count as the same.
const TOL: f64 = 1e-3;
/// A back-chamfer tool is offered for a chamfer of 45 degrees, to within about half a degree (the
/// cosine). Our own choice: other angles are rarer.
const HALF: [f64; 2] = [0.700, 0.714];
/// The lines of [`slot`]: this many along the hole, and at these shares of its radius across it.
const ALONG: usize = 5;
const ACROSS: [f64; 3] = [-0.9, 0.0, 0.9];

/// The part is turned for each setup: every tool direction is a side of the part. With a rotary
/// table (a direction between two sides) one more position costs little.
pub(crate) fn turned(s: &Settings) -> bool {
    let side = |d: &V| d.iter().any(|x| x.abs() > ALIGN);
    s.directions.iter().all(side)
}

/// The hint for the setup `p`, when it is only for chamfers or one side hole. `others` are the
/// other setups of the plan.
pub(crate) fn text(
    brep: &Brep,
    mesh: &Mesh,
    p: &Setup,
    others: &[&Setup],
    s: &Settings,
) -> Option<String> {
    if others.is_empty() || p.faces.is_empty() || !turned(s) {
        return None;
    }
    if only_chamfers(brep, p, s) {
        let faces = faces_text(&p.faces);
        let back = |q: &&&Setup| {
            let over = dot(q.direction, p.direction) < -ALIGN;
            over && p.faces.iter().all(|f| reached(brep, mesh, *f, p, q, s))
        };
        let tool = others.iter().find(back);
        let tool = tool.map(|q| tr!("hints.small_back", side = q.side));
        return Some(sentences(&[
            tr!("hints.small_chamfers", faces = faces),
            tool.unwrap_or_default(),
            tr!("hints.small_file"),
        ]));
    }
    let g = side_hole(brep, p, others)?;
    let open = others.iter().find(|q| slot(mesh, &g, p, q, s));
    let held = threaded(brep, s).iter().any(|f| g.faces.contains(f));
    let way = match open.filter(|_| !held) {
        Some(q) => tr!("hints.small_slot", side = q.side),
        None => tr!("hints.small_without"),
    };
    let faces = faces_text(&p.faces);
    Some(sentences(&[tr!("hints.small_hole", faces = faces), way]))
}

/// The setup cuts nothing but chamfers.
pub(crate) fn only_chamfers(brep: &Brep, p: &Setup, s: &Settings) -> bool {
    let all = edgegeo::chamfers(brep, &s.directions);
    !p.faces.is_empty() && p.faces.iter().all(|f| all.iter().any(|c| c.face == *f))
}

/// The walls of the holes that the settings name as threads.
fn threaded(brep: &Brep, s: &Settings) -> Vec<usize> {
    let all = tapped::find(brep, s).unwrap_or_default();
    let sure = all.iter().filter(|t| t.confirmed);
    let holes = sure.flat_map(|t| t.holes.iter());
    holes.flat_map(|h| h.faces.clone()).collect()
}

/// The corners of a face's triangles.
fn triangles(f: &Face) -> impl Iterator<Item = [V; 3]> + '_ {
    f.triangles.iter().filter_map(|t| {
        let at = |k: usize| f.vertices.get(t[k]).copied();
        Some([at(0)?, at(1)?, at(2)?])
    })
}

/// A tool that comes from the side of `q`, past the wall, cuts the chamfer `face` of the setup `p`
/// from behind: the chamfer leans 45 degrees, and beside it there is room for the smallest tool of
/// the settings all the way up.
fn reached(brep: &Brep, mesh: &Mesh, face: usize, p: &Setup, q: &Setup, s: &Settings) -> bool {
    let Some(f) = brep.faces.get(face) else {
        return false;
    };
    let mut tris = triangles(f).peekable();
    let tool = 2.0 * s.tool_min_radius;
    let clear = |[a, b, c]: [V; 3]| {
        let n = unit(cross(sub(b, a), sub(c, a)));
        let lean = dot(n, p.direction);
        if lean < HALF[0] || lean > HALF[1] {
            return false;
        }
        // Out of the material, square to the tool.
        let out = unit(sub(n, scale(p.direction, lean)));
        let middle = scale(add(a, add(b, c)), 1.0 / 3.0);
        let edge = [a, b, c].map(|v| dot(sub(v, middle), out));
        let edge = edge.into_iter().fold(0.0, f64::max);
        [0.05, tool / 2.0, tool].iter().all(|room| {
            let o = add(middle, scale(out, edge + room));
            !mesh.blocked(o, q.direction)
        })
    };
    tris.peek().is_some() && tris.all(clear)
}

/// The one hole that is all the work of the setup `p`, across the tool of another setup: its wall,
/// with a flat or pointed floor, a step or a countersink on the same axis.
fn side_hole(brep: &Brep, p: &Setup, others: &[&Setup]) -> Option<CylGroup> {
    let d = p.direction;
    let mine = |g: &CylGroup| g.faces.iter().any(|f| p.faces.contains(f));
    let holes = cyl::groups(brep);
    let holes: Vec<&CylGroup> = holes.iter().filter(|g| g.is_hole() && mine(g)).collect();
    let g = holes.iter().min_by(|a, b| a.radius.total_cmp(&b.radius))?;
    let off = |q: V| {
        let w = sub(q, g.centre);
        len(sub(w, scale(g.axis, dot(w, g.axis))))
    };
    let one = holes
        .iter()
        .all(|h| dot(unit(h.axis), d).abs() > ALIGN && off(h.centre) < TOL);
    let wide = holes.iter().map(|h| h.radius).fold(0.0, f64::max);
    let in_hole = |f: &usize| {
        let wall = holes.iter().any(|h| h.faces.contains(f));
        let rest = brep.faces.get(*f).is_some_and(|x| {
            let cone = x.kind == "cone" && x.axis.is_some_and(|a| dot(unit(a), d).abs() > ALIGN);
            let round = cone && x.origin.is_none_or(|o| off(o) < TOL);
            let floor = x.kind == "plane" && dot(x.normal, d).abs() > ALIGN;
            round || (floor && x.vertices.iter().all(|v| off(*v) < wide + TOL))
        });
        wall || rest
    };
    let across = others.iter().any(|q| dot(q.direction, d).abs() < TOL);
    let only = one && across && 2.0 * wide <= MAX_DRILL && p.faces.iter().all(in_hole);
    only.then(|| (*g).clone())
}

/// The hole `g` can be a slot that is open to the side of `q`: over it lies one layer of the part
/// and nothing else, an end mill of the settings fits in it, and it is not too deep for that tool.
fn slot(mesh: &Mesh, g: &CylGroup, p: &Setup, q: &Setup, s: &Settings) -> bool {
    let up = q.direction;
    let wide = 2.0 * g.radius;
    if dot(up, p.direction).abs() > TOL || p.faces.iter().any(|f| !g.faces.contains(f)) {
        return false;
    }
    let side = unit(cross(g.axis, up));
    let open = |i: usize, share: f64| {
        let t = g.depth * ((i as f64 + 0.5) / ALONG as f64 - 0.5);
        let o = add(g.centre, scale(g.axis, t));
        let o = add(o, scale(side, share * g.radius));
        let Some((wall, tri)) = mesh.hit(o, up) else {
            return false;
        };
        let own = mesh.tris.get(tri);
        let own = own.is_some_and(|t| g.faces.contains(&t.face));
        let inside = add(o, scale(up, wall + TOL));
        let Some((over, _)) = mesh.hit(inside, up) else {
            return false;
        };
        let top = wall + TOL + over;
        let deep = top + g.radius <= s.max_depth_ratio * wide + 1e-6;
        own && deep && !mesh.blocked(add(o, scale(up, top + TOL)), up)
    };
    wide >= 2.0 * s.tool_min_radius - 1e-6
        && (0..ALONG).all(|i| ACROSS.iter().all(|share| open(i, *share)))
}
