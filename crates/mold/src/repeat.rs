//! When two places of MOLD-WALL-UNIFORM are the same feature repeated about the pull axis
//! (CamCraftLabs#967). Provenance: our own rule; no outside source.

/// Findings of this rule that repeat over a regular pattern about the pull axis are one row
/// (CamCraftLabs#967): the worst value, the number of places and all the faces. Two findings are
/// the same repeated feature when they stand at the same distance from the pull axis and within
/// this many mm of each other.
const REPEAT_JOIN_MM: f64 = 7.5;
/// Along the pull axis the places of one group span at most this many mm. The sampled places of
/// one step wander: the 16 flutes of the fluted cup of CamCraftLabs#966 span 12.1 mm. Only places
/// on matching faces get this window (see `rings`), so steps of other features stay apart.
const REPEAT_SPAN_MM: f64 = 13.0;
/// A group of at least three findings is a regular pattern when its angles about the pull axis
/// are equally spaced within this share of the mean gap (our own choice: the 16 places of the
/// fluted cup of CamCraftLabs#966 are within 18 % of 22.5 degrees, which is the sampling noise
/// on the places of one step).
const REGULAR_SHARE: f64 = 0.25;

/// True when two places, each as (distance from the axis, height along it, angle around it),
/// stand on one ring: the same distance and the same height, whatever their angles.
fn same_ring(a: (f64, f64, f64), b: (f64, f64, f64)) -> bool {
    (a.0 - b.0).abs() <= REPEAT_JOIN_MM && (a.1 - b.1).abs() <= REPEAT_SPAN_MM
}

/// True when the angles of the places of one group, sorted, are equally spaced around the pull
/// axis (CamCraftLabs#967): every gap is within REGULAR_SHARE of the mean gap.
pub(crate) fn regular(angles: &[f64]) -> bool {
    let mean = std::f64::consts::TAU / angles.len() as f64;
    let mut gaps: Vec<f64> = Vec::new();
    for k in 0..angles.len() {
        let next = if k + 1 < angles.len() {
            angles[k + 1]
        } else {
            angles[0] + std::f64::consts::TAU
        };
        gaps.push(next - angles[k]);
    }
    gaps.iter()
        .all(|g| (g - mean).abs() <= REGULAR_SHARE * mean)
}

/// The places, by index, in groups that each stand on one ring and on matching faces (`alike`,
/// by index). This holds for every pair of a group, so near steps cannot chain into a tall one.
pub(crate) fn rings(
    places: &[(f64, f64, f64)],
    alike: impl Fn(usize, usize) -> bool,
) -> Vec<Vec<usize>> {
    let mut order: Vec<usize> = (0..places.len()).collect();
    order.sort_by(|&x, &y| {
        let (a, b) = (places[x], places[y]);
        a.1.total_cmp(&b.1).then(a.0.total_cmp(&b.0))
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

#[cfg(test)]
mod tests {
    use super::{rings, same_ring};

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
}
