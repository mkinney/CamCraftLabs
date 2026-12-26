//! What a setup leaves of the part's outside for jaws and clamps (CamCraftLabs#1084): two opposite
//! sides at the outermost points of the part, and a top to press down on. The closing directions
//! tried come from the part's own sides, so the answer turns with the part.
//! Provenance: our own geometry (docs/decisions/1084-hold-ways.md).

use crate::brep::Brep;
use crate::geom::{Mesh, V, add, dot, scale, sub, unit};
use crate::sizes::opening;

/// A face that leans up to 30 degrees from the tool direction is a side of the part.
const SIDE: f64 = 0.5 + 1e-6;
/// Jaws press on what faces them within about 25 degrees.
const FACING: f64 = 0.9;
/// Two sides face apart when a jaw direction half way between them faces both.
const APART: f64 = 1.0 - 2.0 * FACING * FACING;
/// Directions within about 1 degree count as the same.
const ALIGN: f64 = 0.9998;
/// Only the largest sides are paired with each other: a round side has a facet for each step.
const PAIRED: usize = 24;
/// Distances within this (mm) count as the same.
const TOL: f64 = 1e-3;

/// The sides of the part, as seen from outside along the plane square to the tool.
#[derive(Default)]
pub struct Outline {
    /// The setup cuts some of them.
    pub cut: bool,
    /// Two opposite sides are finished and stay uncut, of any size.
    pub opposite: bool,
    /// Two opposite sides are finished and stay uncut, with enough area for jaws (`grip` by
    /// `grip`): how far the jaws must open for the closest two, square to those sides.
    pub jaws: Option<f64>,
    /// The direction the jaws close on for `jaws`, from the movable side to the fixed one, square
    /// to the two sides they press on. None when `jaws` is None (CamCraftLabs#1294).
    pub jaws_dir: Option<V>,
    /// The faces of the two sides the jaws press on for `jaws_dir`.
    pub jaws_faces: Vec<usize>,
    /// The same two when a later setup may still cut them: the stock is on them until then.
    pub stock_opposite: bool,
    pub stock_jaws: Option<f64>,
    /// A flat top (`grip` by `grip`) stays uncut, with nothing over it.
    pub top: bool,
}

struct Side {
    face: usize,
    normal: V,
    middle: V,
    corners: [V; 3],
    area: f64,
    /// The jaws cannot press on it.
    cut: bool,
    /// A later setup cuts it, and this one does not.
    later: bool,
}

/// The uncut sides that one jaw closing against `c` presses on: their area, the sum of their
/// normals, and their faces. None when the jaw meets something else first: a side that the setup
/// cuts, or any point of the part that stands out past the uncut sides (a boss behind a block's
/// cut side).
fn jaw(brep: &Brep, sides: &[Side], c: V) -> Option<(f64, V, Vec<usize>)> {
    let (mut outer, mut inner, mut reach) = (f64::MIN, f64::MIN, f64::MIN);
    let (mut area, mut facing) = (0.0, [0.0; 3]);
    let mut faces: Vec<usize> = Vec::new();
    for x in sides.iter().filter(|x| dot(x.normal, c) >= FACING) {
        let t = dot(x.middle, c);
        if x.cut {
            outer = outer.max(t);
        } else {
            inner = inner.max(t);
            reach = x.corners.iter().map(|p| dot(*p, c)).fold(reach, f64::max);
            area += x.area;
            faces.push(x.face);
            facing = add(facing, scale(x.normal, x.area));
        }
    }
    let far = brep
        .faces
        .iter()
        .flat_map(|f| f.vertices.iter())
        .map(|p| dot(*p, c))
        .fold(f64::MIN, f64::max);
    (area > 0.0 && inner > outer - TOL && reach > far - TOL).then_some((area, facing, faces))
}

/// The directions that jaws could close along: square to each uncut side, and half way between
/// two uncut sides that face apart but are not parallel.
fn directions(sides: &[Side]) -> Vec<V> {
    let mut own: Vec<(V, f64)> = Vec::new();
    for x in sides.iter().filter(|x| !x.cut) {
        match own.iter_mut().find(|(n, _)| dot(*n, x.normal) > ALIGN) {
            Some((_, area)) => *area += x.area,
            None => own.push((x.normal, x.area)),
        }
    }
    own.sort_by(|a, b| b.1.total_cmp(&a.1));
    let large = &own[..own.len().min(PAIRED)];
    let mut out: Vec<V> = own.iter().map(|(n, _)| *n).collect();
    for (i, (a, _)) in large.iter().enumerate() {
        for (b, _) in &large[i + 1..] {
            let d = dot(*a, *b);
            if d <= APART && d > -ALIGN {
                out.push(unit(sub(*a, *b)));
            }
        }
    }
    out
}

/// The outline of the part square to the tool direction `d`, when the setup cuts the faces `cut`
/// and the setups after it the faces `later`. A side counts when nothing of the part lies in front
/// of it.
pub fn outline(
    brep: &Brep,
    mesh: &Mesh,
    d: V,
    (cut, later): (&[usize], &[usize]),
    grip: f64,
) -> Outline {
    let mut sides: Vec<Side> = Vec::new();
    let mut top = 0.0;
    for t in &mesh.tris {
        let up = dot(t.n, d);
        let middle = scale(add(add(t.a, t.b), t.c), 1.0 / 3.0);
        let is_cut = cut.contains(&t.face);
        if up > ALIGN && !is_cut && !mesh.blocked(middle, d) {
            top += t.area;
        }
        if up.abs() > SIDE {
            continue;
        }
        let normal = unit(sub(t.n, scale(d, up)));
        if !mesh.blocked(middle, normal) {
            sides.push(Side {
                face: t.face,
                normal,
                middle,
                corners: [t.a, t.b, t.c],
                area: t.area,
                cut: is_cut,
                later: !is_cut && later.contains(&t.face),
            });
        }
    }
    let least = grip * grip - TOL;
    let mut out = Outline {
        cut: sides.iter().any(|x| x.cut),
        top: top >= least,
        ..Outline::default()
    };
    let (stock_opposite, stock_jaws, stock_dir, stock_faces) = grips(brep, &sides, least);
    (out.stock_opposite, out.stock_jaws) = (stock_opposite, stock_jaws);
    (out.opposite, out.jaws) = (stock_opposite, stock_jaws);
    out.jaws_dir = stock_dir;
    out.jaws_faces = stock_faces;
    if sides.iter().any(|x| x.later) {
        sides.iter_mut().for_each(|x| x.cut |= x.later);
        let (opposite, jaws, dir, faces) = grips(brep, &sides, least);
        (out.opposite, out.jaws) = (opposite, jaws);
        out.jaws_dir = dir;
        out.jaws_faces = faces;
    }
    out
}

/// Two opposite sides that are not cut: whether there are any, and for the closest two of at least
/// the area `least`, how far jaws must open, the direction they close on, and the faces they press
/// on (CamCraftLabs#1294).
fn grips(brep: &Brep, sides: &[Side], least: f64) -> (bool, Option<f64>, Option<V>, Vec<usize>) {
    let (mut opposite, mut jaws) = (false, None);
    let (mut dir, mut faces) = (None, Vec::new());
    for c in directions(sides) {
        let Some((one, n, fs)) = jaw(brep, sides, c) else {
            continue;
        };
        let Some((other, m, gs)) = jaw(brep, sides, scale(c, -1.0)) else {
            continue;
        };
        opposite = true;
        if one.min(other) >= least {
            // The jaws stand square to the sides they press on, not to the direction tried.
            let open_dir = unit(sub(n, m));
            let open = opening(brep, open_dir);
            if jaws.is_none_or(|w| open < w) {
                jaws = Some(open);
                dir = Some(open_dir);
                faces = [fs, gs].concat();
                faces.sort_unstable();
                faces.dedup();
            }
        }
    }
    (opposite, jaws, dir, faces)
}
