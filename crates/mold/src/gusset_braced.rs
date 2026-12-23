//! What a gusset braces (MOLD-GUSSET): the bosses, walls and ribs that its sides run into, and
//! how far the top of each stands above the gusset's base, with a chamfer or a round on top of
//! it counted (CamCraftLabs#624).
//! Provenance: our own geometry.

use crate::sample::Field;
use crate::topo::{is_concave_edge, is_sharp_edge, pair};
use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, dot, len, sub, unit};
use std::collections::BTreeSet;

/// What a gusset braces: (height above the base, kind, faces).
pub(crate) type Braced = (f64, &'static str, Vec<usize>);

/// The lowest and highest vertex of a face along `up`.
pub(crate) fn reach(f: &Face, up: V) -> (f64, f64) {
    f.vertices
        .iter()
        .map(|v| dot(*v, up))
        .fold((f64::MAX, f64::MIN), |(lo, hi), h| (lo.min(h), hi.max(h)))
}

/// The top of a feature along `up`: from its faces on over every face that lies wholly at or
/// above the top of the one before (a chamfer, a round, the end face), not over an inside
/// corner. The surface samples add the crown of a round, which has no vertex.
fn top(brep: &Brep, field: &Field, faces: &[usize], up: V) -> f64 {
    let mut seen: BTreeSet<usize> = faces.iter().copied().collect();
    let mut todo: Vec<usize> = faces.to_vec();
    while let Some(id) = todo.pop() {
        let Some(f) = brep.faces.get(id) else {
            continue;
        };
        let hi = reach(f, up).1;
        for e in brep.edges.iter().filter(|e| e.faces.contains(&id)) {
            let Some((x, y)) = pair(brep, e) else {
                continue;
            };
            let next = if x.id == id { y } else { x };
            let inside = is_sharp_edge(e, x, y) && is_concave_edge(e, x, y);
            if !inside && reach(next, up).0 >= hi - 1e-4 && seen.insert(next.id) {
                todo.push(next.id);
            }
        }
    }
    seen.iter()
        .flat_map(|id| {
            let vertices = brep.faces.get(*id).into_iter().flat_map(|f| &f.vertices);
            vertices.map(|v| dot(*v, up)).chain(
                field
                    .of_face(*id)
                    .into_iter()
                    .map(|i| dot(field.samples[i].p, up)),
            )
        })
        .fold(f64::MIN, f64::max)
}

/// The convex cylinders on the axis and radius of `c` (a boss that the CAD kernel split).
fn boss_lump<'a>(brep: &'a Brep, c: &Face) -> Vec<&'a Face> {
    let (Some(ax), Some(o), Some(r)) = (c.axis, c.origin, c.radius) else {
        return Vec::new();
    };
    brep.faces
        .iter()
        .filter(|f| {
            let (Some(fa), Some(fo), Some(fr)) = (f.axis, f.origin, f.radius) else {
                return false;
            };
            let d = sub(fo, o);
            let off = sub(
                d,
                [ax[0] * dot(d, ax), ax[1] * dot(d, ax), ax[2] * dot(d, ax)],
            );
            f.concave == Some(false)
                && len(cross(fa, ax)) < 1e-4
                && (fr - r).abs() < 1e-4
                && len(off) < 1e-3
        })
        .collect()
}

/// The bosses (round about the base normal) and the walls or ribs (square to the gusset) that
/// the side faces run into. `level` is the height of the base along its normal.
pub(crate) fn braced_by(
    brep: &Brep,
    field: &Field,
    inside: &[BTreeSet<usize>],
    sides: [&Face; 2],
    skip: usize,
    level: f64,
) -> Vec<Braced> {
    let (up, along) = (
        brep.faces[skip].normal,
        unit(cross(sides[0].normal, brep.faces[skip].normal)),
    );
    let mut out = Vec::new();
    let mut done: BTreeSet<usize> = BTreeSet::new();
    for c in sides.iter().flat_map(|s| inside[s.id].iter()) {
        let Some(c) = brep.faces.get(*c) else {
            continue;
        };
        if c.id == skip || sides.iter().any(|s| s.id == c.id) {
            continue;
        }
        let boss = c.kind == "cylinder"
            && c.concave == Some(false)
            && c.axis.is_some_and(|x| dot(x, up).abs() > 0.99);
        let wall =
            c.kind == "plane" && dot(c.normal, up).abs() < 0.2 && dot(c.normal, along).abs() > 0.8;
        let faces: Vec<usize> = if boss && !done.contains(&c.id) {
            let lump: Vec<usize> = boss_lump(brep, c).iter().map(|f| f.id).collect();
            done.extend(lump.iter().copied());
            lump
        } else if wall && done.insert(c.id) {
            vec![c.id]
        } else {
            continue;
        };
        let kind = if boss { "gusset.boss" } else { "gusset.wall" };
        out.push((top(brep, field, &faces, up) - level, kind, faces));
    }
    out
}
