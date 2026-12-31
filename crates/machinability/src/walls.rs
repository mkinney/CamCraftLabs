//! Thin walls and floors, and deep narrow pockets and slots, by ray casting inside and outside the part.
//! Provenance: our own geometry; the limits are rules of thumb (rules.json, settings).

use crate::access::Access;
use crate::brep::{Brep, Face};
use crate::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::Settings;
use crate::text::{f1, f2, face_near, tr};
use std::collections::BTreeMap;

/// At most this many samples of a face are probed.
const PROBES: usize = 150;

/// A tool direction counts as reaching a planar face from the side when it runs within this many
/// degrees of the face's plane (CamCraftLabs#308). Walls are drafted 1 to 5 degrees in practice,
/// and a drafted wall still stands along the tool direction: a 3 degree draft leaves the normal
/// sin 3 deg = 0.052 off horizontal, just past the old cutoff of 0.05 (2.9 degrees), so +Z was
/// dropped and the wall's length became its height. At 10 degrees every candidate direction's
/// extent is within 1.5 % of the face's own extent along it (cos 10 deg = 0.985), so the smallest
/// extent is still the wall's smallest in-plane dimension; a draft past 10 degrees keeps the old
/// behaviour and is measured along the face's in-plane directions only.
const SIDE_DEG: f64 = 10.0;

pub(crate) fn samples_of(acc: &Access, face: usize) -> Vec<usize> {
    let all: Vec<usize> = (0..acc.samples.len())
        .filter(|&i| acc.samples[i].face == face)
        .collect();
    let step = all.len().div_ceil(PROBES).max(1);
    all.into_iter().step_by(step).collect()
}

/// Thickness behind each planar face (median of probes) against the limits.
pub fn thin(rules: &Rules, brep: &Brep, mesh: &Mesh, acc: &Access, s: &Settings) -> Vec<Hit> {
    // face -> (thickness, face on the other side, height)
    let mut flagged: BTreeMap<usize, (f64, Option<usize>, f64)> = BTreeMap::new();
    for f in brep.faces.iter().filter(|f| f.kind == "plane") {
        let idx = samples_of(acc, f.id);
        let mut ts: Vec<(f64, usize)> = idx
            .iter()
            .filter_map(|&i| {
                let sm = acc.samples[i];
                let o = add(sm.p, scale(sm.n, -1e-3));
                mesh.hit(o, scale(sm.n, -1.0))
                    .map(|(t, tri)| (t + 1e-3, mesh.tris[tri].face))
            })
            .collect();
        if ts.is_empty() {
            continue;
        }
        ts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (t, opp) = ts[ts.len() / 2];
        let h = wall_height(brep, acc, f.id, &idx, s);
        if t < s.min_wall - 1e-6 || (h > 0.0 && h / t > s.max_wall_ratio) {
            flagged.insert(f.id, (t, Some(opp), h));
        }
    }
    let mut out = Vec::new();
    for (&id, &(t, opp, h)) in &flagged {
        // the two faces of one wall give one finding
        if let Some(o) = opp
            && o < id
            && flagged.get(&o).and_then(|x| x.1) == Some(id)
        {
            continue;
        }
        let Some(f) = brep.faces.get(id) else {
            continue;
        };
        let at = brep.centre(f);
        let tall = h > 0.0 && h / t > s.max_wall_ratio;
        let (measure, limit) = if tall {
            (
                tr!(
                    "wall.tall.measure",
                    height = f1(h),
                    t = f2(t),
                    ratio = f1(h / t)
                ),
                tr!("limit.ratio", limit = s.max_wall_ratio),
            )
        } else {
            (
                tr!("wall.thin.measure", t = f2(t)),
                tr!("limit.mm", limit = s.min_wall),
            )
        };
        out.push(hit(
            rules,
            HitSpec {
                rule: "MACH-THIN-WALL",
                severity: None,
                what: if h > 0.0 {
                    tr!("wall.high.what", face = id, t = f2(t), height = f1(h))
                } else {
                    tr!("wall.what", face = id, t = f2(t))
                },
                detail: match opp {
                    Some(o) => tr!("place.wall", face = id, other = o, at = p3(at)),
                    None => face_near(id, &p3(at)),
                },
                measure: Some((measure, limit)),
                extra: String::new(),
                faces: [Some(id), opp].into_iter().flatten().collect(),
                at,
            },
        ));
    }
    out
}

/// Height of a wall: its smallest extent along the tool directions that reach it from the side,
/// that is, within [`SIDE_DEG`] of the face's plane, so a drafted wall is measured along its
/// height and not its length (CamCraftLabs#308).
fn wall_height(brep: &Brep, acc: &Access, face: usize, idx: &[usize], s: &Settings) -> f64 {
    let Some(f) = brep.faces.get(face) else {
        return 0.0;
    };
    let side_dot = SIDE_DEG.to_radians().sin();
    let mut best = f64::MAX;
    for (k, d) in s.directions.iter().enumerate() {
        if dot(f.normal, *d).abs() > side_dot || idx.is_empty() {
            continue;
        }
        let hit = idx.iter().filter(|&&i| acc.touch[i] >> k & 1 == 1).count();
        let e = brep.extent(f, *d);
        if hit * 2 >= idx.len() && e > 1e-6 {
            best = best.min(e);
        }
    }
    if best == f64::MAX { 0.0 } else { best }
}

/// A pocket or slot floor that a tool direction reaches, with the walls on both sides of it.
#[derive(Clone)]
pub struct Floor {
    pub face: usize,
    /// Depth over width of the median probe.
    pub ratio: f64,
    pub width: f64,
    /// The narrowest probe; one over a round inside corner counts at least twice its radius.
    pub least: f64,
    pub depth: f64,
    pub at: V,
    /// The faces on the two sides of the median probe (the walls of the pocket).
    pub walls: Vec<usize>,
}

/// Pockets and slots: from a floor that a direction reaches, the width between the walls
/// and the height of the walls. `floors` are the [`pocket_floors`] of the part.
pub fn deep(rules: &Rules, floors: &[Floor], s: &Settings) -> Vec<Hit> {
    let mut out = Vec::new();
    for fl in floors.iter().cloned() {
        let Floor {
            face,
            ratio,
            width,
            depth,
            at,
            walls,
            ..
        } = fl;
        if ratio > s.max_depth_ratio {
            // The place names the walls of the slot as well as its floor (CamCraftLabs#1563), and
            // the mark carries the floor first: the fixes and the saw advice read the first face
            // as the floor, and the reply's point is the first face's.
            let detail = tr!("place.slot", face = face, walls = format!("{:?}", walls));
            let mut faces = vec![face];
            faces.extend(walls);
            out.push(hit(
                rules,
                HitSpec {
                    rule: "MACH-DEEP-NARROW",
                    severity: None,
                    what: tr!(
                        "pocket.what",
                        face = face,
                        depth = f1(depth),
                        width = f1(width)
                    ),
                    detail,
                    measure: Some((
                        tr!("pocket.measure", ratio = f1(ratio)),
                        format!("{} x", s.max_depth_ratio),
                    )),
                    extra: tr!("pocket.why", width = f1(width), depth = f1(depth)),
                    faces,
                    at,
                },
            ));
        }
    }
    out
}

/// A floor at least this many times as long as it is wide gives the direction across itself. Our own
/// choice: a round or square floor has no one narrow direction.
const SLENDER: f64 = 2.0;

/// And only when it fills at least this part of the rectangle round it. The narrowest direction of a
/// slot with a bend (an L or a Z) lies across the bend, not across the slot. Our own choice.
const FULL: f64 = 0.6;

/// The floors of pockets and slots: planar faces that a direction reaches and that have a wall
/// on both sides across them. Each probe gives the narrower of the two directions across the
/// floor; the median probe counts.
pub fn pocket_floors(brep: &Brep, mesh: &Mesh, acc: &Access, s: &Settings) -> Vec<Floor> {
    let mut out = Vec::new();
    let frame = brep.frame();
    let hole_faces: Vec<usize> = crate::cyl::groups(brep)
        .iter()
        .filter(|g| g.is_hole())
        .flat_map(|g| g.faces.clone())
        .collect();
    for f in brep.faces.iter().filter(|f| f.kind == "plane") {
        let Some((k, d)) = s
            .directions
            .iter()
            .enumerate()
            .find(|(_, d)| dot(f.normal, **d) > 0.9999)
        else {
            continue;
        };
        // the bottom of a hole is judged by the hole rules
        let hole_bottom = brep
            .edges
            .iter()
            .filter(|e| e.faces.contains(&f.id))
            .all(|e| e.faces.iter().all(|i| *i == f.id || hole_faces.contains(i)));
        if hole_bottom {
            continue;
        }
        let axes = floor_axes(frame, f, *d);
        // ratio, width, depth, point, the two wall faces
        let mut probes: Vec<(f64, f64, f64, V, [usize; 2])> = Vec::new();
        for i in samples_of(acc, f.id)
            .into_iter()
            .filter(|&i| acc.mask[i] >> k & 1 == 1)
        {
            let p = acc.samples[i].p;
            let probe = across(brep, axes, mesh, p, *d);
            probes.extend(probe.map(|(r, w, h, walls)| (r, w, h, p, walls)));
        }
        probes.sort_by(|a, b| a.0.total_cmp(&b.0));
        let least = probes
            .iter()
            .map(|p| room(brep, f.id, *d, p.1, p.4))
            .fold(f64::MAX, f64::min);
        if let Some(&(ratio, width, depth, at, walls)) = probes.get(probes.len() / 2) {
            out.push(Floor {
                face: f.id,
                ratio,
                width,
                least,
                depth,
                at,
                walls: walls.to_vec(),
            });
        }
    }
    out
}

/// How thick a tool the probe of width `width` between `walls` has room for. A chord over a round
/// inside corner is narrower than the pocket, but a tool as thick as the corner is round still gets
/// into it (CamCraftLabs#1431). Only for walls that stand on `floor`: the real gaps between those are
/// measured by `worksheet::necks`.
fn room(brep: &Brep, floor: usize, d: V, width: f64, walls: [usize; 2]) -> f64 {
    let stands = |w: usize| {
        let both = |faces: &[usize]| faces.contains(&w) && faces.contains(&floor);
        brep.edges.iter().any(|e| both(&e.faces))
    };
    if !walls.iter().all(|w| stands(*w)) {
        return width;
    }
    let corner = |w: &usize| {
        let f = brep.faces.get(*w)?;
        let along = f.axis.is_some_and(|a| dot(unit(a), d).abs() > 0.9999);
        let round = f.kind == "cylinder" && f.concave == Some(true) && along;
        f.radius.filter(|_| round)
    };
    let smallest = walls.iter().filter_map(corner).reduce(f64::min);
    smallest.map_or(width, |r| width.max(2.0 * r))
}

/// The probe at floor point `p` of a floor reached along `d`: of the two directions across the
/// floor that have a wall on both sides, the narrower one: depth over width, the width, the depth
/// (the lower wall) and the two wall faces. Each direction starts along one of `axes`
/// ([`floor_axes`]) and then follows the plane walls that it hits on both sides ([`follow`]), so a
/// pocket turned in its plate is measured across its own walls (CamCraftLabs#1253).
pub fn across(
    brep: &Brep,
    axes: [V; 2],
    mesh: &Mesh,
    p: V,
    d: V,
) -> Option<(f64, f64, f64, [usize; 2])> {
    let o = add(p, scale(d, 0.05));
    let mut best: Option<(f64, f64, f64, [usize; 2])> = None;
    for axis in axes {
        let Some(start) = measure(mesh, o, axis, d) else {
            continue;
        };
        let (width, depth, walls, _) = follow(brep, mesh, o, d, start);
        if width > 1e-6 && best.is_none_or(|w| width < w.1) {
            best = Some((depth / width, width, depth, walls));
        }
    }
    best
}

/// The two directions, square to `d` and to each other, in which the width of `floor` is first
/// measured. A long, narrow and straight floor gives its own, across and along itself, so a slot with
/// no plane wall along it keeps its width when it is turned in its plate (CamCraftLabs#1311). Any
/// other floor takes the part's own sides (`frame` is [`Brep::frame`]), not the axes of the file, so
/// the width does not depend on how the part is turned (CamCraftLabs#1212).
pub fn floor_axes(frame: Option<V>, floor: &Face, d: V) -> [V; 2] {
    let reference = if d[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        frame.unwrap_or([1.0, 0.0, 0.0])
    };
    let u = unit(cross(d, reference));
    let v = cross(d, u);
    let (wide, [x, y]) = crate::sizes::width(floor.vertices.iter(), u, v);
    let long = add(scale(u, -y), scale(v, x));
    let along = floor.vertices.iter().map(|q| dot(*q, long));
    let (lo, hi) = along.fold((f64::MAX, f64::MIN), |(lo, hi), t| (lo.min(t), hi.max(t)));
    if wide < 1e-6 || hi - lo < SLENDER * wide || floor.area < FULL * wide * (hi - lo) {
        return [u, v];
    }
    // The one of the two that lies nearest to `u` comes first and points the same way, so the two
    // walls of a slot keep their order.
    let (x, y) = if x.abs() < y.abs() { (y, -x) } else { (x, y) };
    let first = scale(add(scale(u, x), scale(v, y)), x.signum());
    [first, cross(d, first)]
}

/// The width, the depth (the lower wall), the two wall faces and their normals.
type Span = (f64, f64, [usize; 2], [V; 2]);

/// The narrowest span from `o` square to a plane wall that `start` hits, on either side
/// (CamCraftLabs#1253). One side is not enough: a ray can leave a slot through its open end and
/// hit a wall that lies along it, and only one of two walls may be a plane. `start` itself counts
/// when no wall hit is a plane (on a round floor the chord at the probe is the width), and when
/// each of them is shorter than half of `start`: a tooth on a wall is not the wall. It does not
/// count beside a longer wall, because a chord over the corner of a pocket is too narrow.
fn follow(brep: &Brep, mesh: &Mesh, o: V, d: V, start: Span) -> Span {
    let mut best: Option<Span> = None;
    let mut long = false;
    // The normals point into the pocket: `side` keeps the two walls in the order of `start`.
    for ((&w, n), side) in start.2.iter().zip(start.3).zip([-1.0, 1.0]) {
        let square = scale(unit(sub(n, scale(d, dot(n, d)))), side);
        let Some(f) = brep.faces.get(w).filter(|f| f.kind == "plane") else {
            continue;
        };
        if len(square) < 1e-9 {
            continue;
        }
        let Some(span) = measure(mesh, o, square, d) else {
            continue;
        };
        long |= 2.0 * brep.extent(f, cross(d, square)) >= start.0;
        if best.is_none_or(|b| span.0 < b.0) {
            best = Some(span);
        }
    }
    best.filter(|b| long || b.0 < start.0).unwrap_or(start)
}

/// The span across the floor from `o` along ±`dir`.
fn measure(mesh: &Mesh, o: V, dir: V, d: V) -> Option<Span> {
    let a = wall(mesh, o, dir, d)?;
    let b = wall(mesh, o, scale(dir, -1.0), d)?;
    Some((a.0 + b.0, a.1.min(b.1), [a.2, b.2], [a.3, b.3]))
}

/// Distance from `o` to the wall along `dir`, the height of that wall along `up`, the wall face
/// and the normal of the wall.
fn wall(mesh: &Mesh, o: V, dir: V, up: V) -> Option<(f64, f64, usize, V)> {
    let (t, tri) = mesh.hit(o, dir)?;
    let tri = mesh.tris.get(tri)?;
    let inside = add(o, add(scale(dir, t), scale(dir, 0.01)));
    let (h, _) = mesh.hit(inside, up)?;
    Some((t, h + 0.05, tri.face, tri.n))
}

#[cfg(test)]
#[path = "walls_tests.rs"]
mod tests;
