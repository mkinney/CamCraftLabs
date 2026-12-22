//! When two places of MOLD-WALL-UNIFORM are the same feature repeated about the pull axis
//! (CamCraftLabs#967). Provenance: our own rule; no outside source.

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

/// True when two places, each as (distance from the axis, height along it, angle around it),
/// stand on one ring: the same distance and the same height, at two angles.
fn same_ring(a: (f64, f64, f64), b: (f64, f64, f64)) -> bool {
    let turn = (a.2 - b.2).rem_euclid(TAU);
    let arc = a.0.min(b.0) * turn.min(TAU - turn);
    (a.0 - b.0).abs() <= REPEAT_JOIN_MM
        && (a.1 - b.1).abs() <= REPEAT_SPAN_MM
        && arc >= REPEAT_ARC_MM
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

#[cfg(test)]
mod tests {
    use super::{rings, rows, same_change, same_faces, same_ring};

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
}
