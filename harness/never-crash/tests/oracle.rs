//! The area checks must still refuse a bad result: each test hands one a
//! made-up wrong answer. The Adaptive filter must skip only the long jobs.
//!
//! Provenance: our own harness.

use camcraft_geometry::geo2d::{Loop, Point2, Region};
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
