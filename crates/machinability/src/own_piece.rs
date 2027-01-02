//! A thin post, or a tall block, as its own piece (CamCraftLabs#1293): what stands on a flat face
//! and can be made apart, so that the finding it causes goes away. `advice` asks here; the fixes
//! are in the files of the rules.
//! Provenance: our own geometry and our own limits; the advice is general shop practice. It names no
//! fit and no depth of the pin, because no source for them was read.

use crate::brep::{Brep, Face};
use crate::checks::waste;
use crate::geom::{Mesh, Tri, V, add, cross, dot, len, scale, sub, unit};
use crate::hole_cross::MAX_DRILL;
use crate::hole_small;
use crate::own_piece_room as room;
use crate::rules::Hit;
use crate::settings::Settings;
use crate::sizes::{hull, square_to};

/// The rule of a part that is mostly chips, and the rules of a gap that no tool gets into.
pub const WASTE: &str = "MACH-WASTE";
pub const SMALL: &str = "MACH-SMALL-FEATURE";
pub const UNDERCUT: &str = "MACH-UNDERCUT";

/// A post is thin when it is at least this many times as high as it is wide. Our own number.
const SLENDER: f64 = 4.0;
/// A block has room for a screw when a round bar this many smallest drills wide fits into its foot.
/// Our own number.
pub(crate) const SCREW_ROOM: f64 = 2.0;
/// Directions within about 1 degree count as the same (as in holdgeo.rs).
const ALIGN: f64 = 0.9998;
/// Distances within this (mm) count as the same.
const TOL: f64 = 1e-3;
/// A cylinder goes round from this angle on (as `cyl` reads a hole).
const ROUND: f64 = 5.2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    /// A thin round post: a drilled hole and a pressed pin.
    Pin,
    /// A block that is taller than it is wide.
    Block,
}

/// What stands on a flat face and touches the rest of the part only there.
struct Standing {
    faces: Vec<usize>,
    /// How far its end lies along the direction that it stands in.
    top: f64,
    volume: f64,
    kind: Option<Kind>,
    /// A point on the axis and the diameter, when it is a plain round post.
    round: Option<(V, f64)>,
}

/// What the part must be made of so that the finding `h` goes away.
pub fn helps((brep, mesh): (&Brep, &Mesh), s: &Settings, h: &Hit) -> Option<Kind> {
    if h.finding.rule_id == WASTE {
        // The block of the rule stands along Z.
        let z = [[0.0, 0.0, 1.0], [0.0, 0.0, -1.0]];
        return z.into_iter().find_map(|d| less_waste((brep, mesh), s, d));
    }
    let next = neighbours(brep);
    let marked = |p: &Standing| p.faces.iter().any(|f| h.faces.contains(f));
    let pin = |d: &V| {
        let mut all = levels(brep, *d).into_iter();
        all.any(|z| {
            let on = standing((brep, mesh), &next, s, *d, z);
            let mut pins = on.iter().filter(|p| p.kind == Some(Kind::Pin));
            pins.any(|p| marked(p) && open(brep, mesh, p, *d))
        })
    };
    s.directions.iter().any(pin).then_some(Kind::Pin)
}

/// The part keeps enough of its block when all pins that stand higher than the rest are made apart,
/// or else all pins and blocks. What is neither belongs to the rest, such as a low boss.
fn less_waste((brep, mesh): (&Brep, &Mesh), s: &Settings, d: V) -> Option<Kind> {
    let kept = waste::kept(brep)?;
    let next = neighbours(brep);
    let along = |f: &Face| {
        let on = f.vertices.iter().map(|v| dot(*v, d));
        on.fold(f64::MIN, f64::max)
    };
    let low = brep.faces.iter().flat_map(|f| f.vertices.iter());
    let low = low.map(|v| dot(*v, d)).fold(f64::MAX, f64::min);
    let high = brep.faces.iter().map(along).fold(f64::MIN, f64::max);
    levels(brep, d).into_iter().find_map(|z| {
        let on = standing((brep, mesh), &next, s, d, z);
        let sets = [&[Kind::Pin][..], &[Kind::Pin, Kind::Block][..]];
        sets.into_iter().find_map(|set| {
            let made = on
                .iter()
                .filter(|p| p.kind.is_some_and(|k| set.contains(&k)));
            let made: Vec<&Standing> = made.collect();
            let apart = |f: &&Face| made.iter().any(|p| p.faces.contains(&f.id));
            let rest = brep.faces.iter().filter(|f| !apart(f));
            let rest = rest.map(along).fold(f64::MIN, f64::max);
            // A pin or a block that is no higher than the rest stays on it.
            let over: Vec<&&Standing> = made.iter().filter(|p| p.top > rest + TOL).collect();
            let left = brep.volume - over.iter().map(|p| p.volume).sum::<f64>();
            let share = kept * (left / brep.volume) * (high - low) / (rest - low).max(TOL);
            let all_pins = over.iter().all(|p| p.kind == Some(Kind::Pin));
            let kind = if all_pins { Kind::Pin } else { Kind::Block };
            (!over.is_empty() && share >= waste::MIN_KEPT).then_some(kind)
        })
    })
}

/// The faces that share an edge with each face.
fn neighbours(brep: &Brep) -> Vec<Vec<usize>> {
    let mut out = vec![Vec::new(); brep.faces.len()];
    for e in &brep.edges {
        if let [a, b] = e.faces[..]
            && a != b
            && a.max(b) < out.len()
        {
            out[a].push(b);
            out[b].push(a);
        }
    }
    out
}

/// Where a flat face that looks along `d` lies; None for any other face.
fn level(f: &Face, d: V) -> Option<f64> {
    let flat = f.kind == "plane" && dot(unit(f.normal), d) > ALIGN;
    f.vertices.first().filter(|_| flat).map(|v| dot(*v, d))
}

/// The heights of the flat faces that look along `d`, the lowest first.
fn levels(brep: &Brep, d: V) -> Vec<f64> {
    let mut out: Vec<f64> = brep.faces.iter().filter_map(|f| level(f, d)).collect();
    out.sort_by(f64::total_cmp);
    out.dedup_by(|a, b| (*a - *b).abs() < TOL);
    out
}

/// What stands along `d` on the flat faces at `z`: faces that hang together without them, none of
/// which goes below `z`. A wall at the edge of a plate goes on down its side, so it is none.
fn standing(
    (brep, mesh): (&Brep, &Mesh),
    next: &[Vec<usize>],
    s: &Settings,
    d: V,
    z: f64,
) -> Vec<Standing> {
    let seat = |f: usize| {
        let at = brep.faces.get(f).and_then(|f| level(f, d));
        at.is_some_and(|at| (at - z).abs() < TOL)
    };
    let ends = |f: usize| {
        let points = brep.faces.get(f).into_iter().flat_map(|f| &f.vertices);
        let on = points.map(|v| dot(*v, d));
        on.fold((f64::MAX, f64::MIN), |(lo, hi), t| (lo.min(t), hi.max(t)))
    };
    let mut seen: Vec<bool> = (0..next.len()).map(seat).collect();
    let seats: Vec<usize> = (0..next.len()).filter(|f| seen[*f]).collect();
    let mut out = Vec::new();
    for start in seats.iter().flat_map(|f| next[*f].iter().copied()) {
        if std::mem::replace(&mut seen[start], true) {
            continue;
        }
        let (mut faces, mut open) = (Vec::new(), vec![start]);
        let (mut top, mut stands) = (f64::MIN, true);
        while let Some(f) = open.pop() {
            let (lo, hi) = ends(f);
            stands &= lo > z - TOL;
            top = top.max(hi);
            faces.push(f);
            for n in &next[f] {
                if !std::mem::replace(&mut seen[*n], true) {
                    open.push(*n);
                }
            }
        }
        if stands && top > z + TOL {
            let volume = volume(brep, &faces, d, z);
            let own: Vec<&Face> = faces.iter().filter_map(|f| brep.faces.get(*f)).collect();
            let round = round(&own, d);
            let kind = kind(mesh, &own, s, (d, z, top - z), round);
            out.push(Standing {
                faces,
                top,
                volume,
                kind,
                round,
            });
        }
    }
    // Two pins side by side need a wall between their holes too.
    let pins = |p: &&Standing| p.kind == Some(Kind::Pin);
    let axes: Vec<(V, f64)> = out.iter().filter(pins).filter_map(|p| p.round).collect();
    for p in out.iter_mut().filter(|p| p.kind == Some(Kind::Pin)) {
        let near = |(o, wide): &(V, f64)| {
            p.round.is_some_and(|(own, own_wide)| {
                let apart = across(sub(*o, own), d);
                apart > TOL && apart - (wide + own_wide) / 2.0 < s.min_wall - TOL
            })
        };
        if axes.iter().any(near) {
            p.kind = None;
        }
    }
    out
}

/// The length of `w` square to `d`.
fn across(w: V, d: V) -> f64 {
    len(sub(w, scale(d, dot(w, d))))
}

/// The volume over the plane at `z` that the faces close (the divergence theorem along `d`: the
/// plane itself adds nothing).
fn volume(brep: &Brep, faces: &[usize], d: V, z: f64) -> f64 {
    let faces = faces.iter().filter_map(|f| brep.faces.get(*f));
    let each = faces.flat_map(|f| {
        f.triangles.iter().filter_map(|t| {
            let [a, b, c] = t.map(|i| f.vertices.get(i).copied());
            let (a, b, c) = (a?, b?, c?);
            let high = (dot(a, d) + dot(b, d) + dot(c, d)) / 3.0 - z;
            Some(high * dot(cross(sub(b, a), sub(c, a)), d) / 2.0)
        })
    });
    each.sum()
}

/// What the piece of the faces can be made as; it stands along `d` on the plane at `z`, `high` high.
fn kind(
    mesh: &Mesh,
    faces: &[&Face],
    s: &Settings,
    (d, z, high): (V, f64, f64),
    round: Option<(V, f64)>,
) -> Option<Kind> {
    let drill = hole_small::for_new_holes(s);
    if let Some((o, wide)) = round {
        let thin = high >= SLENDER * wide - TOL;
        if thin && wide >= drill - TOL && wide <= MAX_DRILL + TOL {
            let foot = add(o, scale(d, z - dot(o, d)));
            return room::pin(mesh, d, foot, wide / 2.0, s.min_wall).then_some(Kind::Pin);
        }
    }
    let (u, v) = square_to(d);
    let hull = hull(faces.iter().flat_map(|f| f.vertices.iter()), u, v);
    let far = |a: &[f64; 2]| {
        let to = |b: &[f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
        hull.iter().map(to).fold(0.0, f64::max)
    };
    let widest = hull.iter().map(far).fold(0.0, f64::max);
    if high <= widest + TOL {
        return None;
    }
    let own = |t: &&Tri| faces.iter().any(|f| f.id == t.face);
    let own: Vec<Tri> = mesh.tris.iter().filter(own).copied().collect();
    room::screw(&own, d, z, SCREW_ROOM * drill).then_some(Kind::Block)
}

/// A point on the axis and the diameter of a plain round post along `d`: one round face all the way round, with flat ends
/// square to it, an edge that is broken, and a round at its foot.
fn round(faces: &[&Face], d: V) -> Option<(V, f64)> {
    let sides: Vec<&&Face> = faces.iter().filter(|f| f.kind == "cylinder").collect();
    let first = sides.first()?;
    let (origin, radius) = (first.origin?, first.radius?);
    let off = |q: V| across(sub(q, origin), d);
    let same = |f: &&Face| {
        f.concave == Some(false)
            && f.axis.is_some_and(|a| dot(unit(a), d).abs() > ALIGN)
            && f.radius.is_some_and(|r| (r - radius).abs() < TOL)
            && f.origin.is_some_and(|o| off(o) < TOL)
    };
    let ends = sides
        .iter()
        .flat_map(|f| f.vertices.iter())
        .map(|v| dot(*v, d));
    let (lo, hi) = ends.fold((f64::MAX, f64::MIN), |(a, b), t| (a.min(t), b.max(t)));
    let area: f64 = sides.iter().map(|f| f.area).sum();
    let plain = |f: &&Face| match f.kind.as_str() {
        "cylinder" | "torus" => true,
        "plane" => dot(unit(f.normal), d) > ALIGN && within(f, &off, radius),
        "cone" | "sphere" => within(f, &off, radius),
        _ => false,
    };
    let good = sides.iter().all(|f| same(f))
        && faces.iter().all(plain)
        && area >= ROUND * radius * (hi - lo);
    good.then_some((origin, 2.0 * radius))
}

fn within(f: &Face, off: &impl Fn(V) -> f64, radius: f64) -> bool {
    f.vertices.iter().all(|v| off(*v) <= radius + TOL)
}

/// Nothing of the part stands over the post: its hole can be drilled from there.
fn open(brep: &Brep, mesh: &Mesh, p: &Standing, d: V) -> bool {
    let side = p.faces.iter().filter_map(|f| brep.faces.get(*f));
    let origin = side.filter(|f| f.kind == "cylinder").find_map(|f| f.origin);
    origin.is_some_and(|o| !mesh.blocked(add(o, scale(d, p.top + TOL - dot(o, d))), d))
}
