//! When two places of MOLD-WALL-UNIFORM are the same feature repeated about the pull axis
//! (CamCraftLabs#967). Provenance: our own rule; no outside source.

use machinability::brep::Brep;
use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::TAU;

/// Findings of this rule that repeat over a regular pattern about the pull axis are one row
/// (CamCraftLabs#967): the worst value, the number of places and all the faces. Two findings are
/// the same repeated feature when they stand at the same distance from the pull axis and within
/// this many mm of each other.
const REPEAT_JOIN_MM: f64 = 7.5;
/// Along the pull axis the places of one group span at most this many mm. The sampled places of
/// one step wander: the 16 flutes of the fluted cup of CamCraftLabs#966 span 12.1 mm. Only places
/// on matching faces get this window (see `rings`), so steps of other features stay apart.
const REPEAT_SPAN_MM: f64 = 13.0;
/// Around the pull axis two places of one group are at least this many mm of arc apart: nearer
/// places are one above the other or side by side, which is not a repeat about the axis.
const REPEAT_ARC_MM: f64 = 5.0;
/// The smaller wall change of two places is at least this share of the larger one, or they are
/// not the same step (our own choice: the 16 flutes of the cup measure 1.81 to 2.24 mm).
const CHANGE_SHARE: f64 = 0.75;
/// The areas of two matching faces differ by at most this share of the larger one.
const AREA_SHARE: f64 = 0.02;
/// A group of at least three findings is a regular pattern when its angles about the pull axis
/// are equally spaced within this share of the mean gap (our own choice: the 16 places of the
/// fluted cup of CamCraftLabs#966 are within 18 % of 22.5 degrees, which is the sampling noise
/// on the places of one step).
const REGULAR_SHARE: f64 = 0.25;

/// Heights this near to each other (mm) are equal: rounding must not order the places.
const SAME_MM: f64 = 1e-6;
/// A face of one group of steps is a face of the row when at least this share of the steps that
/// stand on its most stood-on face also stand on it, unless it stands on two or more steps of the
/// group (our own choice: the stray cone sample of CamCraftLabs#1059 stood on 1 of the 35 steps of
/// one torus group, while every face of a repeated feature is stood on by the steps of every copy,
/// so the counts of one group are near equal; a face far below the share and stood on by a single
/// step is a sample at the border of two faces, and a face of two or more steps is a face of the
/// step even when the counts are far apart).
const STOOD_SHARE: f64 = 0.25;

/// As [`same_ring`], without the arc between the places: the copies of one step of a partial
/// pattern stand on the faces of one feature, at any angle between them (CamCraftLabs#1163).
pub(crate) fn one_ring(a: (f64, f64, f64), b: (f64, f64, f64)) -> bool {
    (a.0 - b.0).abs() <= REPEAT_JOIN_MM && (a.1 - b.1).abs() <= REPEAT_SPAN_MM
}

/// True when two places, each as (distance from the axis, height along it, angle around it),
/// stand on one ring: the same distance and the same height, at two angles.
fn same_ring(a: (f64, f64, f64), b: (f64, f64, f64)) -> bool {
    let turn = (a.2 - b.2).rem_euclid(TAU);
    let arc = a.0.min(b.0) * turn.min(TAU - turn);
    one_ring(a, b) && arc >= REPEAT_ARC_MM
}

/// True when two wall changes (mm) are near enough to be the same step.
pub(crate) fn same_change(a: f64, b: f64) -> bool {
    a.min(b) >= CHANGE_SHARE * a.max(b)
}

/// True when two sets of faces, each face as (kind, area), pair up by kind and size. The order
/// of the faces does not count: a face number says nothing about the shape.
pub(crate) fn same_faces(mut a: Vec<(&str, f64)>, mut b: Vec<(&str, f64)>) -> bool {
    let order = |x: &(&str, f64), y: &(&str, f64)| x.0.cmp(y.0).then(x.1.total_cmp(&y.1));
    a.sort_by(order);
    b.sort_by(order);
    a.len() == b.len()
        && a.iter()
            .zip(&b)
            .all(|(f, g)| f.0 == g.0 && (f.1 - g.1).abs() <= AREA_SHARE * f.1.max(g.1))
}

/// True when the faces of two steps are all of one kind and the same kind (CamCraftLabs#1059):
/// the two samples of one transition are the same step on faces of one kind -- the arms of
/// CamCraftLabs#977 measure one taper as 0.33 and 0.40 mm -- while two features that measure the
/// same wall on faces of another kind keep their own rows -- the bore and the flutes of the cup
/// at 0.85 measure the same wall.
pub(crate) fn same_kinds(
    brep: &Brep,
    places: &BTreeMap<usize, usize>,
    a: [usize; 2],
    b: [usize; 2],
) -> bool {
    let kind = |f: usize| crate::faceids::face(brep, places, f).map(|f| f.kind.as_str());
    let one = |fs: [usize; 2]| {
        let k0 = kind(fs[0])?;
        fs.iter()
            .all(|&f| kind(f).is_some_and(|k| k == k0))
            .then_some(k0)
    };
    let (ka, kb) = (one(a), one(b));
    ka.is_some() && ka == kb
}

/// True when the angles of the places of one group, sorted, are equally spaced around the pull
/// axis (CamCraftLabs#967): every gap is within REGULAR_SHARE of the mean gap.
fn regular(angles: &[f64]) -> bool {
    let mean = TAU / angles.len() as f64;
    let mut gaps: Vec<f64> = Vec::new();
    for k in 0..angles.len() {
        let next = if k + 1 < angles.len() {
            angles[k + 1]
        } else {
            angles[0] + TAU
        };
        gaps.push(next - angles[k]);
    }
    gaps.iter()
        .all(|g| (g - mean).abs() <= REGULAR_SHARE * mean)
}

/// The places, by index, in groups that each stand on one ring and are the same step (`alike`,
/// by index). This holds for every pair of a group, so near steps cannot chain into a tall one.
fn rings(places: &[(f64, f64, f64)], alike: impl Fn(usize, usize) -> bool) -> Vec<Vec<usize>> {
    let mut order: Vec<usize> = (0..places.len()).collect();
    order.sort_by(|&x, &y| {
        let (a, b) = (places[x], places[y]);
        let near = |v: f64| (v / SAME_MM).round();
        let by_height = near(a.1).total_cmp(&near(b.1));
        by_height.then(near(a.0).total_cmp(&near(b.0)))
    });
    let mut out: Vec<Vec<usize>> = Vec::new();
    for x in order {
        match out.iter_mut().find(|g| {
            g.iter()
                .all(|&y| same_ring(places[x], places[y]) && alike(x, y))
        }) {
            Some(g) => g.push(x),
            None => out.push(vec![x]),
        }
    }
    out
}

/// The places, by index, in rows: a group of `rings` is one row only when it has at least three
/// places, evenly spaced around the axis. The count and the gap then give every place, so the row
/// loses none. The places of any other group are a row each.
pub(crate) fn rows(
    places: &[(f64, f64, f64)],
    alike: impl Fn(usize, usize) -> bool,
) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    for group in rings(places, alike) {
        let mut angles: Vec<f64> = group.iter().map(|&x| places[x].2).collect();
        angles.sort_by(f64::total_cmp);
        if group.len() >= 3 && regular(&angles) {
            out.push(group);
        } else {
            out.extend(group.into_iter().map(|x| vec![x]));
        }
    }
    out
}

/// The faces the steps of one group stand on, without the faces that only a stray step of the
/// sampling stands on (CamCraftLabs#1059): the steps of a group are the steps of every copy of
/// one feature, so a face that a single step stands on and that is far below the share of the
/// most stood-on face is a sample at the border of two faces, not a face of the step. A face of
/// two or more steps stays whatever the counts, so a face of a step that only one copy reaches
/// is not lost when the counts of the group are far apart.
pub(crate) fn stood(steps: &[usize], face_of: impl Fn(usize) -> [usize; 2]) -> BTreeSet<usize> {
    let mut count: BTreeMap<usize, usize> = BTreeMap::new();
    for &s in steps {
        for f in face_of(s) {
            *count.entry(f).or_default() += 1;
        }
    }
    let most = count.values().copied().max().unwrap_or(0);
    count
        .into_iter()
        .filter(|&(_, c)| c >= 2 || (c as f64) >= STOOD_SHARE * most as f64)
        .map(|(f, _)| f)
        .collect()
}

/// The copies of each face about the pull axis: how many there are, and the face that each turn
/// by one more step of the pattern gives, from the face itself on. None for a face alone.
pub(crate) type Copies = Vec<Option<Vec<usize>>>;

/// The face that `face` gives when it is turned by `k` of `n` even turns.
pub(crate) fn copy(copies: &Copies, face: usize, k: usize, n: usize) -> usize {
    match copies.get(face).and_then(Option::as_ref) {
        Some(ring) if ring.len() % n == 0 => ring[k * (ring.len() / n)],
        _ => face,
    }
}

/// The faces that `face` gives under the `n` even turns of a group, the face itself among them
/// (CamCraftLabs#1059): the turns of one feature, so that the faces of one feature are told from
/// the faces of two without trying the turns of the group for every pair of faces again and again.
pub(crate) fn closes(copies: &Copies, n: usize) -> Vec<BTreeSet<usize>> {
    (0..copies.len())
        .map(|face| (0..n).map(|k| copy(copies, face, k, n)).collect())
        .collect()
}

/// The faces that turn into `face` under the `n` even turns, the other way round of [`closes`]
/// (CamCraftLabs#1059).
pub(crate) fn turned_from(closes: &[BTreeSet<usize>]) -> Vec<BTreeSet<usize>> {
    let mut out: Vec<BTreeSet<usize>> = (0..closes.len()).map(|_| BTreeSet::new()).collect();
    for (face, ring) in closes.iter().enumerate() {
        for &to in ring {
            if let Some(from) = out.get_mut(to) {
                from.insert(face);
            }
        }
    }
    out
}

/// True when the faces `f` and `g` are the faces of one feature under its turns: `g` is `f` or a
/// copy of it, or the other way round (CamCraftLabs#1059).
pub(crate) fn same_feature(closes: &[BTreeSet<usize>], f: usize, g: usize) -> bool {
    let closed = |from: usize, to: usize| match closes.get(from) {
        Some(ring) => ring.contains(&to),
        None => from == to,
    };
    closed(f, g) || closed(g, f)
}

/// True when the faces of two steps are the faces of one feature: a face of one is a face of the
/// other or a copy of it under the turns of the group (CamCraftLabs#1059). The flutes of a cup
/// stand within 5 mm of the inner wall across from them at 0.85 of its size, but are no copies of it.
pub(crate) fn steps_of_one(closes: &[BTreeSet<usize>], a: [usize; 2], b: [usize; 2]) -> bool {
    a.iter()
        .any(|&f| b.iter().any(|&g| same_feature(closes, f, g)))
}

/// The faces of one feature as a step on `f` stands: the closes of `f` and the faces that turn
/// into `f` (CamCraftLabs#1059).
pub(crate) fn widen(
    rel: &mut BTreeSet<usize>,
    close: &[BTreeSet<usize>],
    turns: &[BTreeSet<usize>],
    f: usize,
) {
    if let Some(r) = close.get(f) {
        rel.extend(r.iter().copied());
    }
    if let Some(r) = turns.get(f) {
        rel.extend(r.iter().copied());
    }
}

/// The faces of one feature as any step of `steps` stands on (CamCraftLabs#1059).
pub(crate) fn related(
    close: &[BTreeSet<usize>],
    turns: &[BTreeSet<usize>],
    steps: &[[usize; 2]],
) -> BTreeSet<usize> {
    let mut rel: BTreeSet<usize> = BTreeSet::new();
    for step in steps {
        for &f in step.iter() {
            widen(&mut rel, close, turns, f);
        }
    }
    rel
}

#[cfg(test)]
mod tests {
    use super::{rings, rows, same_change, same_faces, same_kinds, same_ring, stood};
    use machinability::brep::Brep;
    use std::collections::BTreeSet;

    /// Places at one height and radius, at these angles in degrees.
    fn at(degrees: &[f64]) -> Vec<(f64, f64, f64)> {
        let place = |d: &f64| (20.0, 10.0, d.to_radians());
        degrees.iter().map(place).collect()
    }

    #[test]
    fn three_even_places_are_one_row() {
        let three = at(&[-120.0, 0.0, 120.0]);
        assert_eq!(rows(&three, |_, _| true), vec![vec![0, 1, 2]]);
    }

    #[test]
    fn two_places_keep_their_rows() {
        assert_eq!(
            rows(&at(&[0.0, 180.0]), |_, _| true),
            vec![vec![0], vec![1]]
        );
    }

    #[test]
    fn uneven_places_keep_their_rows() {
        let uneven = at(&[0.0, 60.0, 180.0]);
        assert_eq!(rows(&uneven, |_, _| true), vec![vec![0], vec![1], vec![2]]);
    }

    #[test]
    fn steps_at_other_heights_stay_apart() {
        assert!(!same_ring((20.0, 0.0, 0.1), (20.0, 40.0, 0.1)));
    }

    #[test]
    fn one_ring_joins_at_any_angle() {
        assert!(same_ring((20.0, 5.0, -3.0), (20.0, 6.0, 3.0)));
    }

    #[test]
    fn near_steps_do_not_chain_into_one_ring() {
        let steps = [(20.0, 10.0, 0.0), (20.0, 17.0, 3.1), (20.0, 24.0, 1.6)];
        assert_eq!(rings(&steps, |_, _| true), vec![vec![0, 1], vec![2]]);
    }

    #[test]
    fn steps_on_other_faces_stay_apart() {
        let steps = [(20.0, 10.0, 0.0), (20.0, 11.0, 3.1)];
        assert_eq!(rings(&steps, |_, _| false), vec![vec![0], vec![1]]);
    }

    #[test]
    fn steps_at_one_angle_stay_apart() {
        assert!(!same_ring((20.0, 0.0, 0.4), (20.0, 10.0, 0.4)));
        // The angle wraps: these two are 0.02 rad apart, not 6.26.
        assert!(!same_ring((20.0, 0.0, -3.13), (20.0, 10.0, 3.13)));
    }

    #[test]
    fn a_smaller_step_is_not_the_same_step() {
        assert!(!same_change(1.0, 0.5));
        assert!(same_change(1.81, 2.24));
    }

    #[test]
    fn faces_match_in_any_order() {
        let a = vec![("plane", 100.0), ("plane", 200.0)];
        let b = vec![("plane", 200.0), ("plane", 100.0)];
        assert!(same_faces(a.clone(), b));
        assert!(!same_faces(a.clone(), vec![("plane", 100.0)]));
        assert!(!same_faces(a, vec![("plane", 100.0), ("cone", 200.0)]));
    }

    /// A B-rep with one face of each of these kinds, in order.
    fn brep_of(kinds: &[&str]) -> Brep {
        Brep {
            volume: 0.0,
            faces: kinds
                .iter()
                .enumerate()
                .map(|(i, kind)| machinability::brep::Face {
                    id: i,
                    kind: (*kind).to_string(),
                    area: 1.0,
                    normal: [0.0, 0.0, 1.0],
                    origin: None,
                    axis: None,
                    radius: None,
                    concave: None,
                    tolerance: 0.0,
                    vertices: Vec::new(),
                    triangles: Vec::new(),
                })
                .collect(),
            edges: Vec::new(),
        }
    }

    /// Two steps of one place are the same step on faces of one kind (CamCraftLabs#1059): the arms
    /// of CamCraftLabs#977 measure one taper on planes; the bore and the flutes of the cup measure
    /// the same wall on a cone and a cylinder, and are not one step.
    #[test]
    fn the_same_step_on_faces_of_one_kind_is_one_step() {
        let b = brep_of(&["plane", "cone"]);
        let places = crate::faceids::places(&b);
        assert!(same_kinds(&b, &places, [0, 0], [0, 0]));
        assert!(!same_kinds(&b, &places, [0, 1], [0, 0]));
        assert!(!same_kinds(&b, &places, [0, 0], [1, 1]));
    }

    /// A face that only one stray step of the group stands on is not a face of the row
    /// (CamCraftLabs#1059); the faces of every copy are.
    #[test]
    fn a_stray_face_of_one_step_is_not_a_face_of_the_group() {
        let steps: Vec<usize> = (0..9).collect();
        let mut pairs: Vec<[usize; 2]> = (0..8).map(|_| [3, 3]).collect();
        pairs.push([2, 3]);
        let kept = stood(&steps, |s| pairs[s]);
        assert_eq!(kept, BTreeSet::from([3]));
    }

    #[test]
    fn the_faces_of_every_copy_of_a_feature_stay() {
        let steps: Vec<usize> = (0..16).collect();
        let pairs: Vec<[usize; 2]> = (0..16).map(|f| [38 + 2 * f, 38 + 2 * f]).collect();
        let kept = stood(&steps, |s| pairs[s]);
        assert_eq!(kept.len(), 16);
    }

    #[test]
    fn both_faces_of_a_single_step_stay() {
        let steps = vec![0];
        let pairs = [[2, 3]];
        let kept = stood(&steps, |s| pairs[s]);
        assert_eq!(kept, BTreeSet::from([2, 3]));
    }
}
