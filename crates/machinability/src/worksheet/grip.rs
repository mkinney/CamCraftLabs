//! What the jaws of a clamping of the Make it page really touch (CamCraftLabs#1295): the outer limits
//! of two faces say nothing about the metal between them. Rays through the band of the jaws measure
//! where both jaws touch and how much metal is behind it, and rays from above how far the part stands
//! out beside the jaws and how thick it is there. A thin, hollow or short hold is no hold.
//! Provenance: our own geometry; all the limits are our own choice and careful, for a first part.

use super::route::Kind;
use crate::brep::Brep;
use crate::geom::{Mesh, V, add, scale};
use crate::jaws::{JawType, Jaws};
use crate::plan::Setup;

/// The rays through the band, along the jaws and up, and over the part from above.
const ALONG: usize = 100;
const UP: usize = 150;
const PLAN: usize = 80;
/// A jaw touches a face that is this near, mm.
const TOUCH: f64 = 0.01;
/// The jaws touch the part at a height when they touch this share of the longest line there.
const LINE: f64 = 0.5;
/// With less than this share of metal from jaw to jaw, and less than `UNBROKEN` of the contact with
/// metal all the way, the jaws press on free walls (as in pair.rs).
const FILLED: f64 = 2.0 / 3.0;
const UNBROKEN: f64 = 1.0 / 3.0;
/// What the tool cuts stands out beside the jaws by at most this many times its own thickness, and
/// by no more than the jaws are apart.
const STANDS_OUT: f64 = 3.0;
/// A smaller share of the part may do so: the thin tip of a slanted edge.
const TIP: f64 = 0.05;

/// The hold with what it really touches; none when the metal is too weak for it.
pub fn real(brep: &Brep, mesh: &Mesh, mut j: Jaws, setup: &Setup, kind: Kind) -> Option<Jaws> {
    let half = j.grip_length / 2.0;
    let mut along = [-half, half];
    if j.kind != JawType::V {
        let touched = band(mesh, &j)?;
        j.grip_height = touched.height;
        j.grip_length = touched.length;
        along = touched.along;
    }
    steady(brep, mesh, &j, setup, kind, along).then_some(j)
}

struct Touched {
    height: f64,
    length: f64,
    /// From the first to the last place along the jaws.
    along: [f64; 2],
}

/// The world point of a point in the frame of the jaws.
fn world(j: &Jaws, [x, y, z]: V) -> V {
    let f = &j.frame;
    let side = add(scale(f.x, x), scale(f.y, y));
    add(f.origin, add(side, scale(f.z, z)))
}

/// All the places where the ray from `o` along `d` passes the skin of the part.
fn passes(mesh: &Mesh, o: V, d: V) -> Vec<f64> {
    let mut out = Vec::new();
    let mut at = 0.0;
    while let Some((t, _)) = mesh.hit(add(o, scale(d, at)), d) {
        out.push(at + t);
        at += t + 1e-5;
        if out.len() > 200 {
            break;
        }
    }
    out
}

/// What both jaws touch; none when there is only a thin wall with air behind it, or nothing.
fn band(mesh: &Mesh, j: &Jaws) -> Option<Touched> {
    let gap = -j.movable.hi[1];
    let top = j.fixed.hi[2];
    let (dx, dz) = (j.grip_length / ALONG as f64, j.grip_height / UP as f64);
    let inward = scale(j.frame.y, -1.0);
    let mut rows = vec![0usize; UP];
    let mut columns = [ALONG, 0];
    let (mut count, mut filled, mut unbroken) = (0.0, 0.0, 0.0);
    for (k, row) in rows.iter_mut().enumerate() {
        let z = top - (k as f64 + 0.5) * dz;
        for i in 0..ALONG {
            let x = (i as f64 + 0.5) * dx - j.grip_length / 2.0;
            let hits = passes(mesh, world(j, [x, 1.0, z]), inward);
            let (Some(first), Some(last)) = (hits.first(), hits.last()) else {
                continue;
            };
            if (first - 1.0).abs() > TOUCH || (last - 1.0 - gap).abs() > TOUCH {
                continue;
            }
            let metal: f64 = hits.as_chunks::<2>().0.iter().map(|[a, b]| b - a).sum();
            *row += 1;
            columns = [columns[0].min(i), columns[1].max(i + 1)];
            count += 1.0;
            filled += (metal / gap).min(1.0);
            unbroken += f64::from(u8::from(hits.len() == 2));
        }
    }
    let longest = *rows.iter().max()?;
    if longest == 0 || filled < FILLED * count && unbroken < UNBROKEN * count {
        return None;
    }
    let held: Vec<usize> = rows
        .into_iter()
        .filter(|n| *n as f64 >= LINE * longest as f64)
        .collect();
    let mean = held.iter().sum::<usize>() as f64 / held.len() as f64;
    let place = |i: usize| i as f64 * dx - j.grip_length / 2.0;
    Some(Touched {
        height: held.len() as f64 * dz,
        length: mean * dx,
        along: columns.map(place),
    })
}

/// What the tool cuts here does not stand far out over nothing beside the jaws.
fn steady(brep: &Brep, mesh: &Mesh, j: &Jaws, setup: &Setup, kind: Kind, along: [f64; 2]) -> bool {
    let f = &j.frame;
    let limits = |points: &mut dyn Iterator<Item = V>| {
        let mut out = [[f64::MAX, f64::MIN]; 3];
        for p in points {
            let q = f.to_local(p);
            for (o, x) in out.iter_mut().zip(q) {
                *o = [o[0].min(x), o[1].max(x)];
            }
        }
        out
    };
    let points = |of: &[usize]| {
        let faces = brep.faces.iter().filter(|x| of.contains(&x.id));
        let points: Vec<V> = faces.flat_map(|x| x.vertices.iter().copied()).collect();
        limits(&mut points.into_iter())
    };
    let whole = limits(&mut mesh.tris.iter().flat_map(|t| [t.a, t.b, t.c]));
    // The turned part is cut all over; another side only where its faces are.
    let cut = match kind {
        Kind::Side => points(&setup.faces),
        _ => whole,
    };
    let held = points(&j.faces)[1];
    let gap = held[1] - held[0];
    let step = |[a, b]: [f64; 2], i: usize| a + (b - a) * (i as f64 + 0.5) / PLAN as f64;
    let (mut all, mut weak) = (0usize, 0usize);
    for (i, k) in (0..PLAN).flat_map(|i| (0..PLAN).map(move |k| (i, k))) {
        let (x, y) = (step(cut[0], i), step(cut[1], k));
        let hits = passes(mesh, world(j, [x, y, whole[2][1] + 1.0]), scale(f.z, -1.0));
        let [top, under, ..] = hits[..] else {
            continue;
        };
        all += 1;
        let past = |v: f64, [a, b]: [f64; 2]| (a - v).max(v - b).max(0.0);
        let (beside, beyond) = (past(y, held), past(x, along));
        // What stands on the parallels has them under it, as far as the jaws go.
        let stands = under >= whole[2][1] + 1.0 - whole[2][0] - TOUCH;
        if stands && x.abs() <= j.fixed.hi[0] {
            continue;
        }
        let out = beside.hypot(beyond);
        weak += usize::from(out > STANDS_OUT * (under - top) || beside > gap);
    }
    weak as f64 <= TIP * all as f64
}
