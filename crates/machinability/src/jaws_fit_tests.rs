//! How far a V jaw closes on a bar (CamCraftLabs#1085), worked out by hand for a 90 degree V.
//! Provenance: our own tests.

use super::*;

const HALF: f64 = std::f64::consts::FRAC_PI_4;

#[test]
fn a_bar_touches_the_flanks_or_the_edges_of_the_v() {
    // R5 in a V 6.35 deep: the centre is 5 x 1.4142 = 7.071 from the apex and 5 from the fixed jaw.
    let (face, touch) = v_closes(5.0, 6.35, HALF);
    assert!((face - (6.35 - 12.0711)).abs() < 1e-3, "{face}");
    assert!((touch - 3.5355).abs() < 1e-3, "{touch}");
    // R25: the flanks are too short, the edges are 6.35 off the middle: 25 + sqrt(625 - 40.3225).
    let (face, touch) = v_closes(25.0, 6.35, HALF);
    assert!((face + 49.1801).abs() < 1e-3, "{face}");
    assert!((touch - 6.35).abs() < 1e-9, "{touch}");
    // Where the one passes into the other, both say the same.
    let r = 6.35 / HALF.cos();
    let (a, b) = (
        v_closes(r - 1e-9, 6.35, HALF),
        v_closes(r + 1e-9, 6.35, HALF),
    );
    assert!((a.0 - b.0).abs() < 1e-6 && (a.1 - b.1).abs() < 1e-6);
}

/// The edges of the V lie on or outside the bar, never in it, and the bar touches it.
#[test]
fn the_v_never_enters_the_bar() {
    for r in [3.0, 6.0, 9.0, 9.5, 15.0, 30.0, 50.0] {
        for depth in [6.35, 12.7] {
            let (face, _) = v_closes(r, depth, HALF);
            let apex = face - depth;
            // Along a flank, from the apex to the edge: the distance to the middle of the bar.
            let near = (0..=1000).map(|i| {
                let t = depth * f64::from(i) / 1000.0;
                (apex + t + r).hypot(t)
            });
            let near = near.fold(f64::MAX, f64::min);
            assert!((near - r).abs() < 1e-3, "R{r} in {depth}: {near}");
        }
    }
}
