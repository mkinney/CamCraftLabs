//! Property tests of the formulas against their own stated properties (data/formulas).
//! Provenance: the properties listed in each formula record; inputs from a fixed sweep.

use super::*;

/// A fixed, reproducible sweep of `n` values in `[lo, hi]`: both ends plus a
/// low-discrepancy fill (golden-ratio sequence), so no random-number dependency.
pub(crate) fn sweep(lo: f64, hi: f64, n: usize) -> Vec<f64> {
    let mut v = vec![lo, hi];
    let g = 0.618_033_988_749_894_9_f64;
    let mut x = 0.5_f64;
    for _ in 0..n {
        x = (x + g).fract();
        v.push(lo + (hi - lo) * x);
    }
    v
}

/// The engagement angle at which the mean chip thickness peaks: root of tan(phi/2) = phi
/// in (0, pi), about 2.3311 rad (133.6 degrees).
const PEAK_PHI: f64 = 2.331_122_370_414_423;

fn close(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * a.abs().max(b.abs()).max(1e-12)
}

#[test]
fn scallop_round_trip_and_anchors() {
    for r in sweep(0.1, 25.0, 40) {
        assert!(close(scallop_height(r, 2.0 * r).unwrap(), r, 1e-12));
        assert_eq!(scallop_height(r, 0.0).unwrap(), 0.0);
        for h in sweep(0.0, r, 60) {
            let s = scallop_stepover(r, h).unwrap();
            assert!(close(scallop_height(r, s).unwrap(), h, 1e-9), "r={r} h={h}");
        }
    }
}

#[test]
fn scallop_rises_with_stepover_and_beats_small_cusp_form() {
    for r in sweep(0.5, 10.0, 20) {
        let mut ss = sweep(0.0, 2.0 * r, 200);
        ss.sort_by(f64::total_cmp);
        let hs: Vec<f64> = ss.iter().map(|&s| scallop_height(r, s).unwrap()).collect();
        assert!(hs.windows(2).all(|w| w[1] >= w[0]));
        for (&s, &h) in ss.iter().zip(&hs) {
            // The small-cusp form s^2/(8R) never exceeds the exact height.
            assert!(s * s / (8.0 * r) <= h + 1e-12);
        }
    }
}

#[test]
fn scallop_refuses_out_of_range() {
    assert!(scallop_height(1.0, 2.000_001).is_err());
    assert!(scallop_height(0.0, 0.1).is_err());
    assert!(scallop_stepover(1.0, 1.1).is_err());
    assert!(scallop_stepover(f64::NAN, 0.1).is_err());
}

#[test]
fn engagement_anchors_inverse_and_monotone() {
    for d in sweep(1.0, 50.0, 30) {
        assert!(close(
            engagement_angle(d / 2.0, d).unwrap(),
            PI / 2.0,
            1e-12
        ));
        assert!(close(engagement_angle(d, d).unwrap(), PI, 1e-12));
        let mut aes = sweep(0.0, d, 100);
        aes.sort_by(f64::total_cmp);
        let phis: Vec<f64> = aes
            .iter()
            .map(|&ae| engagement_angle(ae, d).unwrap())
            .collect();
        assert!(phis.windows(2).all(|w| w[1] >= w[0]));
        for (&ae, &phi) in aes.iter().zip(&phis) {
            assert!((width_for_angle(phi, d).unwrap() - ae).abs() <= 1e-9 * d);
        }
    }
    assert!(engagement_angle(1.1, 1.0).is_err());
}

#[test]
fn mean_chip_bounds_and_full_slot() {
    for fz in sweep(0.001, 0.5, 20) {
        assert!(close(
            mean_chip_thickness(fz, PI).unwrap(),
            2.0 * fz / PI,
            1e-12
        ));
        let mut phis = sweep(1e-6, PI, 100);
        phis.sort_by(f64::total_cmp);
        let hm: Vec<f64> = phis
            .iter()
            .map(|&p| mean_chip_thickness(fz, p).unwrap())
            .collect();
        assert!(
            hm.iter()
                .all(|&h| h > 0.0 && h <= fz * PEAK_PHI.sin() + 1e-15)
        );
        // Rises up to the peak angle, falls after it (to 2 fz / pi at a full slot).
        let rising = |w: &[(f64, f64)]| w[1].1 >= w[0].1 - 1e-15;
        let pairs: Vec<(f64, f64)> = phis.iter().copied().zip(hm.iter().copied()).collect();
        let (up, down): (Vec<_>, Vec<_>) = pairs.iter().partition(|(p, _)| *p <= PEAK_PHI);
        assert!(up.windows(2).all(rising));
        assert!(down.windows(2).all(|w| w[1].1 <= w[0].1 + 1e-15));
    }
    // The peak satisfies tan(phi/2) = phi, where d/dphi of (1 - cos phi)/phi is zero.
    assert!(((PEAK_PHI / 2.0).tan() - PEAK_PHI).abs() < 1e-9);
    assert!(mean_chip_thickness(0.1, 0.0).is_err());
}

#[test]
fn chord_inverse_and_subdivision() {
    for r in sweep(0.1, 500.0, 30) {
        for theta in sweep(0.0, PI, 50) {
            let e = chord_sagitta(r, theta).unwrap();
            let l = chord_length(r, e).unwrap();
            assert!(
                (l - 2.0 * r * (theta / 2.0).sin()).abs() <= 1e-9 * r,
                "r={r} theta={theta}"
            );
        }
        assert!(close(chord_sagitta(r, PI).unwrap(), r, 1e-12));
    }
    assert!(chord_length(1.0, 1.5).is_err());
}

/// CamCraftLabs#1132: the sine of Windows gives the sagitta of a half circle as the next number
/// above `r`. The inverse takes it as `r`; more than rounding is still refused.
#[test]
fn the_chord_of_a_half_circle_survives_rounding() {
    for r in sweep(0.1, 500.0, 30) {
        let up = r.next_up();
        for e in [r, up, up.next_up()] {
            assert_eq!(chord_length(r, e).unwrap(), 2.0 * r, "r={r} e={e}");
        }
        assert!(chord_length(r, r * (1.0 + 1e-14)).is_err(), "r={r}");
    }
}

/// The rounding of the test above never takes a chord error that is not a finite number, also
/// where the bound just above `r` is itself too large for an `f64`.
#[test]
fn a_chord_error_that_is_not_finite_is_refused() {
    for r in [0.1, 1.0, 500.0, f64::MAX.next_down(), f64::MAX] {
        for e in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            assert!(chord_length(r, e).is_err(), "r={r} e={e}");
        }
    }
}

#[test]
fn spindle_speed_and_feed() {
    for vc in sweep(10.0, 1000.0, 20) {
        for d in sweep(0.5, 100.0, 20) {
            let n = spindle_speed(vc, d).unwrap();
            assert!(close(n * PI * d / 1000.0, vc, 1e-12));
            assert!(close(spindle_speed(vc, 2.0 * d).unwrap(), n / 2.0, 1e-12));
        }
    }
    // 100 m/min on a 10 mm cutter: 3183.1 rev/min; 4 teeth at 0.05 mm: 636.6 mm/min.
    let n = spindle_speed(100.0, 10.0).unwrap();
    assert!((n - 3_183.098_861_837_907).abs() < 1e-9);
    assert!((table_feed(0.05, 4, n).unwrap() - 636.619_772_367_581_4).abs() < 1e-9);
    assert!(table_feed(0.05, 0, n).is_err());
    assert!(spindle_speed(100.0, 0.0).is_err());
}
