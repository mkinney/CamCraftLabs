//! The area checks must still refuse a bad result: each test hands one a
//! made-up wrong answer. The Adaptive filter must skip only the long jobs.
//!
//! Provenance: our own harness.

use camcraft_geometry::geo2d::{Loop, Point2, Region};
use never_crash::far::leaves_the_range;
use never_crash::gen2d::adaptive_too_long;
use never_crash::plane::offset_law;

#[test]
fn a_bad_offset_of_a_small_square_is_refused() -> Result<(), String> {
    let points = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
        .map(|(x, y)| Point2::new(x, y))
        .to_vec();
    let outline = Loop::new(points).map_err(|e| e.to_string())?;
    let square = Region::new(vec![outline]).map_err(|e| e.to_string())?;
    // An empty result of growing, and a doubled one of shrinking.
    assert!(offset_law("offset", &square, 1.0, 0.0).is_err());
    assert!(offset_law("offset", &square, -0.1, 2.0).is_err());
    assert!(offset_law("offset", &square, 1.0, square.area()).is_ok());
    Ok(())
}

/// The filter of CamCraftLabs#1583 takes a flat edge times a large height, and
/// not a large number by itself.
#[test]
fn only_a_flat_edge_times_a_large_height_is_skipped() {
    let ring = |points: &[(f64, f64)]| -> Vec<Point2> {
        points.iter().map(|(x, y)| Point2::new(*x, *y)).collect()
    };
    let skipped = |points: &[(f64, f64)]| leaves_the_range(&[&ring(points)]);
    // A quarter of a millimetre of rise over 1e9 mm, and 1e9 mm of height.
    assert!(skipped(&[(0.0, 0.0), (1e9, 0.25), (0.0, 1e9)]));
    // The same edge at a height of 16 mm, and a square of 1e9 mm.
    assert!(!skipped(&[(0.0, 0.0), (1e9, 0.25), (0.0, 16.0)]));
    assert!(!skipped(&[(0.0, 0.0), (1e9, 0.0), (1e9, 1e9), (0.0, 1e9)]));
    // The height counts over all rings.
    let flat = ring(&[(0.0, 0.0), (1e9, 0.25), (0.0, 16.0)]);
    let high = ring(&[(0.0, 0.0), (5.0, 0.0), (5.0, 1e9)]);
    assert!(leaves_the_range(&[&flat, &high]));
}

#[test]
fn only_an_adaptive_job_of_more_than_100_passes_is_skipped() -> Result<(), String> {
    let points = [(0.0, 0.0), (10.0, 0.0), (10.0, 4.0), (0.0, 4.0)]
        .map(|(x, y)| Point2::new(x, y))
        .to_vec();
    let outline = Loop::new(points).map_err(|e| e.to_string())?;
    let region = Region::new(vec![outline]).map_err(|e| e.to_string())?;
    // 99 and 101 passes across the long side.
    assert!(!adaptive_too_long(&region, 10.0 / 99.0));
    assert!(adaptive_too_long(&region, 10.0 / 101.0));
    // A step below CamCraft's lattice comes in as infinity: CamCraft has to
    // refuse it, so the job is run.
    assert!(!adaptive_too_long(&region, f64::INFINITY));
    Ok(())
}
