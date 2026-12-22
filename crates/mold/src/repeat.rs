//! When two places of MOLD-WALL-UNIFORM are the same feature repeated about the pull axis
//! (CamCraftLabs#967). Provenance: our own rule; no outside source.

/// Findings of this rule that repeat over a regular pattern about the pull axis are one row
/// (CamCraftLabs#967): the worst value, the number of places and all the faces. Two findings are
/// the same repeated feature when they stand at the same distance from the pull axis and within
/// this many mm of each other along it: the sampled places of one step can be a few spacings
/// apart along the pull, and the window keeps steps at other heights apart.
const REPEAT_JOIN_MM: f64 = 7.5;
/// A group of at least three findings is a regular pattern when its angles about the pull axis
/// are equally spaced within this share of the mean gap (our own choice: the 16 places of the
/// fluted cup of CamCraftLabs#966 are within 18 % of 22.5 degrees, which is the sampling noise
/// on the places of one step).
const REGULAR_SHARE: f64 = 0.25;

/// True when two places, each as (distance from the axis, height along it, angle around it),
/// stand on one ring: the same distance and the same height, whatever their angles.
pub(crate) fn same_ring(a: (f64, f64, f64), b: (f64, f64, f64)) -> bool {
    (a.0 - b.0).abs() <= REPEAT_JOIN_MM && (a.1 - b.1).abs() <= REPEAT_JOIN_MM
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

#[cfg(test)]
mod tests {
    use super::same_ring;

    #[test]
    fn steps_at_other_heights_stay_apart() {
        assert!(!same_ring((20.0, 0.0, 0.1), (20.0, 40.0, 0.1)));
    }

    #[test]
    fn one_ring_joins_at_any_angle() {
        assert!(same_ring((20.0, 5.0, -3.0), (20.0, 6.0, 3.0)));
    }
}
