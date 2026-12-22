//! When two places of MOLD-WALL-UNIFORM are the same feature repeated about the pull axis
//! (CamCraftLabs#967). Provenance: our own rule; no outside source.

use machinability::geom::{Mesh, V, add, scale};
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
/// Copies of one face stand on one circle about the pull axis, evenly spaced, within this many mm
/// (our own choice, for the tolerance of the mesh of a curved face).
const COPY_MM: f64 = 0.5;
/// On copies of one face the smaller change is at least this share of the larger one. Where the
/// samples find the steepest spot of a smooth face is chance: over 12 places and turns of the cup
/// the changes of its 16 equal flutes go down to 0.66 of the largest one (our own choice).
const COPY_CHANGE_SHARE: f64 = 0.6;
/// On copies of one face the places span at most this many mm along the axis, for the same reason
/// (13.3 mm over those places and turns of the cup).
const COPY_SPAN_MM: f64 = 20.0;

/// A point about the pull axis: (distance from the axis, height along it, angle around it).
pub(crate) type Polar = (f64, f64, f64);

/// The middle of the surface of these faces.
pub(crate) fn centre(mesh: &Mesh, faces: &[usize]) -> V {
    let (mut sum, mut area) = ([0.0; 3], 0.0);
    for t in mesh.tris.iter().filter(|t| faces.contains(&t.face)) {
        sum = add(sum, scale(add(t.a, add(t.b, t.c)), t.area / 3.0));
        area += t.area;
    }
    scale(sum, 1.0 / f64::max(area, 1e-12))
}

/// True when two places, each as (distance from the axis, height along it, angle around it),
/// stand on one ring: the same distance and the same height, at two angles.
fn same_ring(a: Polar, b: Polar) -> bool {
    (a.0 - b.0).abs() <= REPEAT_JOIN_MM && (a.1 - b.1).abs() <= REPEAT_SPAN_MM && apart(a, b)
}

/// True when two places are far enough from each other around the axis to be a repeat about it.
fn apart(a: Polar, b: Polar) -> bool {
    let turn = (a.2 - b.2).rem_euclid(TAU);
    a.0.min(b.0) * turn.min(TAU - turn) >= REPEAT_ARC_MM
}

/// True when the smaller of two wall changes (mm) is at least `share` of the larger one.
fn same_change(a: f64, b: f64, share: f64) -> bool {
    a.min(b) >= share * a.max(b)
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

/// True when the `group` of `places` has at least three, equally spaced around the pull axis
/// (CamCraftLabs#967): every gap is within `off(mean gap)` of the mean gap.
fn regular(places: &[Polar], group: &[usize], off: impl Fn(f64) -> f64) -> bool {
    if group.len() < 3 {
        return false;
    }
    let mut angles: Vec<f64> = group.iter().map(|&x| places[x].2).collect();
    angles.sort_by(f64::total_cmp);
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
    gaps.iter().all(|g| (g - mean).abs() <= off(mean))
}

/// The places, by index, in groups where `same` holds for every pair, so near steps cannot chain
/// into a tall one. They join in the order given.
fn rings(order: Vec<usize>, same: impl Fn(usize, usize) -> bool) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    for x in order {
        match out.iter_mut().find(|g| g.iter().all(|&y| same(x, y))) {
            Some(g) => g.push(x),
            None => out.push(vec![x]),
        }
    }
    out
}

/// The places, by index, in rows. A group is one row only when it has at least three places, evenly
/// spaced around the axis. The count and the gap then give every place, so the row loses none. The
/// places of any other group are a row each. `centres` has the middle of the faces of each place,
/// `change` its wall change, and `alike` tells if the faces of two places match.
///
/// First the places on evenly spaced copies of one face: there the faces tell that the step
/// repeats, wherever the samples found it on each copy. Then the others, by the places themselves.
pub(crate) fn rows(
    places: &[Polar],
    centres: &[Polar],
    change: &[f64],
    alike: impl Fn(usize, usize) -> bool,
) -> Vec<Vec<usize>> {
    let copies = |x: usize, y: usize| {
        let (a, b) = (centres[x], centres[y]);
        (a.0 - b.0).abs() <= COPY_MM
            && (a.1 - b.1).abs() <= COPY_MM
            && apart(a, b)
            && (places[x].1 - places[y].1).abs() <= COPY_SPAN_MM
            && same_change(change[x], change[y], COPY_CHANGE_SHARE)
            && alike(x, y)
    };
    // The largest change first: a copy with more than one place gives its main one.
    let mut order: Vec<usize> = (0..places.len()).collect();
    order.sort_by(|&x, &y| change[y].total_cmp(&change[x]));
    let (mut out, rest): (Vec<_>, Vec<_>) = rings(order, copies)
        .into_iter()
        .partition(|g| regular(centres, g, |_| COPY_MM / centres[g[0]].0));
    // The lower places first.
    let mut rest = rest.concat();
    rest.sort_by(|&x, &y| {
        let (a, b) = (places[x], places[y]);
        a.1.total_cmp(&b.1)
            .then(a.0.total_cmp(&b.0))
            .then(x.cmp(&y))
    });
    let same = |x: usize, y: usize| {
        same_ring(places[x], places[y])
            && same_change(change[x], change[y], CHANGE_SHARE)
            && alike(x, y)
    };
    for group in rings(rest, same) {
        if regular(places, &group, |mean| REGULAR_SHARE * mean) {
            out.push(group);
        } else {
            out.extend(group.into_iter().map(|x| vec![x]));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{CHANGE_SHARE, Polar, rings, rows, same_change, same_faces, same_ring};

    /// The rows of equal steps on one turned surface, whose middle is on the axis.
    fn turned(places: &[Polar]) -> Vec<Vec<usize>> {
        let n = places.len();
        rows(places, &vec![(0.0, 10.0, 0.0); n], &vec![1.0; n], |_, _| {
            true
        })
    }

    /// Places at one height and radius, at these angles in degrees.
    fn at(degrees: &[f64]) -> Vec<Polar> {
        let place = |d: &f64| (20.0, 10.0, d.to_radians());
        degrees.iter().map(place).collect()
    }

    #[test]
    fn three_even_places_are_one_row() {
        let three = at(&[-120.0, 0.0, 120.0]);
        assert_eq!(turned(&three), vec![vec![0, 1, 2]]);
    }

    #[test]
    fn two_places_keep_their_rows() {
        assert_eq!(turned(&at(&[0.0, 180.0])), vec![vec![0], vec![1]]);
    }

    #[test]
    fn uneven_places_keep_their_rows() {
        let uneven = at(&[0.0, 60.0, 180.0]);
        assert_eq!(turned(&uneven), vec![vec![0], vec![1], vec![2]]);
    }

    /// Even copies of one face are one row although the samples find the step at uneven spots.
    #[test]
    fn even_copies_of_a_face_are_one_row_wherever_the_step_is_found() {
        let centres = at(&[0.0, 90.0, 180.0, 270.0]);
        let found = [
            (20.0, 4.0, 0.3),
            (20.0, 18.0, 1.1),
            (20.0, 9.0, 3.1),
            (20.0, 10.0, -1.6),
        ];
        let one = |change: &[f64]| rows(&found, &centres, change, |_, _| true).len() == 1;
        assert_eq!(turned(&found).len(), 4);
        assert!(one(&[2.2, 1.45, 2.0, 1.9]));
        // Half the change is another step, and uneven copies do not repeat.
        assert!(!one(&[2.0, 1.0, 2.0, 2.0]));
        let uneven = at(&[0.0, 80.0, 180.0, 270.0]);
        assert_eq!(rows(&found, &uneven, &[2.0; 4], |_, _| true).len(), 4);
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
        let same = |x: usize, y: usize| same_ring(steps[x], steps[y]);
        assert_eq!(rings(vec![0, 1, 2], same), vec![vec![0, 1], vec![2]]);
    }

    #[test]
    fn steps_on_other_faces_stay_apart() {
        let three = at(&[-120.0, 0.0, 120.0]);
        let apart = rows(&three, &three, &[1.0; 3], |_, _| false);
        assert_eq!(apart, vec![vec![0], vec![1], vec![2]]);
    }

    #[test]
    fn steps_at_one_angle_stay_apart() {
        assert!(!same_ring((20.0, 0.0, 0.4), (20.0, 10.0, 0.4)));
        // The angle wraps: these two are 0.02 rad apart, not 6.26.
        assert!(!same_ring((20.0, 0.0, -3.13), (20.0, 10.0, 3.13)));
    }

    #[test]
    fn a_smaller_step_is_not_the_same_step() {
        assert!(!same_change(1.0, 0.5, CHANGE_SHARE));
        assert!(same_change(1.81, 2.24, CHANGE_SHARE));
    }

    #[test]
    fn faces_match_in_any_order() {
        let a = vec![("plane", 100.0), ("plane", 200.0)];
        let b = vec![("plane", 200.0), ("plane", 100.0)];
        assert!(same_faces(a.clone(), b));
        assert!(!same_faces(a.clone(), vec![("plane", 100.0)]));
        assert!(!same_faces(a, vec![("plane", 100.0), ("cone", 200.0)]));
    }
}
