//! The area checks must still refuse a bad result: each test hands one a
//! made-up wrong answer. The Adaptive filter must skip only the long jobs.
//!
//! Provenance: our own harness.

use camcraft_geometry::geo2d::{Loop, Point2, Region};
use never_crash::far::leaves_the_range;
use never_crash::gen2d::adaptive_too_long;
use never_crash::guard::{Failure, run};
use never_crash::plane::{
    kernel_region, kernel_region_strict, offset_law, region_ops, region_ops_strict,
};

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

/// A point that CamCraft refuses by itself does not make a shape one of the
/// class: the refusal, and what runs before it, is what the search is for.
#[test]
fn a_point_that_camcraft_refuses_is_not_skipped() {
    let ring = |far: f64| [(0.0, 0.0), (far, 0.25), (0.0, 1e9)].map(|(x, y)| Point2::new(x, y));
    // The last number below the limit of 1e12 mm, and the limit itself.
    assert!(leaves_the_range(&[&ring(1e12_f64.next_down())]));
    for far in [1e12, 1e13, 1e300, f64::MAX, f64::INFINITY, f64::NAN] {
        assert!(!leaves_the_range(&[&ring(far)]), "{far}");
        assert!(!leaves_the_range(&[&ring(-far)]), "-{far}");
        // Also next to a shape of the class: the refusal comes first.
        assert!(!leaves_the_range(&[&ring(1e9), &ring(far)]), "{far}");
    }
}

/// The next number below `n` of a fixed pseudo-random sequence with the state
/// `x`, so each run has the same shapes.
fn next_below(x: &mut u64, n: u64) -> u8 {
    *x ^= *x << 13;
    *x ^= *x >> 7;
    *x ^= *x << 17;
    ((*x >> 11) % n) as u8
}

/// Input bytes for `region_ops` with many level edges, shared points and far
/// points (1e6, 1e9 and -1e9 mm). The offset is 0.25 to 2 mm, or 1e6 mm with
/// `far_offset`.
fn far_shape(x: &mut u64, far_offset: bool) -> Vec<u8> {
    let mut below = |n: u64| next_below(x, n);
    let mut data = Vec::new();
    for _ in 0..2 {
        let loops = 1 + below(2);
        data.push(loops);
        for _ in 0..loops {
            let points = 3 + below(7);
            data.push(points);
            for _ in 0..2 * points {
                // The two bytes of `Bytes::coord`: a special value, or a
                // small number on the grid.
                let far = below(6) == 0;
                data.push(if far { 200 } else { 0 });
                data.push(if far { 8 + below(3) } else { below(8) });
            }
        }
    }
    // The offset, the probe point, and how the regions are built.
    let near = [0, 1 + below(8)];
    data.extend(if far_offset { [200, 8] } else { near });
    data.extend([0, 0, 0, 0, below(3)]);
    data
}

/// Input bytes for `kernel_region`: two to four chains of three to five points
/// with far points as in [`far_shape`]. In half of the inputs the first chain
/// has an infinite point: the kernel refuses that chain and gets the others.
fn far_chains(x: &mut u64) -> (Vec<u8>, bool) {
    let mut below = |n: u64| next_below(x, n);
    let more = 1 + below(3);
    let refused = below(2) == 0;
    let mut data = vec![more];
    for chain in 0..=more {
        let points = 3 + below(3);
        data.push(points);
        for i in 0..2 * points {
            let far = below(6) == 0;
            let small = below(8);
            data.extend(if refused && chain == 0 && i == 0 {
                [200, 3]
            } else if far {
                [200, 8 + small % 3]
            } else {
                [0, small]
            });
        }
        // Closed.
        data.push(1);
    }
    // A cutter with a radius of 0.1 to 0.8 mm and a corner of 0.1 mm that can
    // plunge, with a flute of 10 mm; from Z 0 to -1 mm, no leave, inside.
    data.extend([0, below(8), 0, 0, 1, 0, 99, 0, 0, 0, 252, 0, 0, 1]);
    (data, refused)
}

/// `kernel_region` skips each shape that panics, also when the kernel gets it
/// only because it refused another chain of the same input.
#[test]
fn no_kernel_shape_outside_the_skipped_class_panics() -> Result<(), String> {
    let limit = std::time::Duration::from_secs(10);
    let (mut x, mut strict_panics) = (0x9E37_79B9_7F4A_7C15_u64, 0);
    for _ in 0..20_000 {
        let (data, refused) = far_chains(&mut x);
        let hex: String = data.iter().map(|b| format!("{b:02x}")).collect();
        run(kernel_region, &data, limit).map_err(|e| format!("{e}\ninput hex: {hex}"))?;
        if refused
            && strict_panics == 0
            && matches!(
                run(kernel_region_strict, &data, limit),
                Err(Failure::Panic(_))
            )
        {
            strict_panics += 1;
        }
    }
    // Without the filter a shape next to a refused chain does reach the panic.
    assert_eq!(strict_panics, 1);
    Ok(())
}

/// The filter of CamCraftLabs#1583 leaves out each shape that panics, also in
/// the booleans and offsets after the build. One shape in 200 has an offset of
/// 1e6 mm. An offset of 1e9 mm can take seconds for one shape, so it is not
/// here; the fuzz run has it.
#[test]
fn no_shape_outside_the_skipped_class_panics() -> Result<(), String> {
    let limit = std::time::Duration::from_secs(10);
    let (mut x, mut strict_panics) = (0x9E37_79B9_7F4A_7C15_u64, 0);
    for i in 0..20_000 {
        let data = far_shape(&mut x, i % 200 == 0);
        let hex: String = data.iter().map(|b| format!("{b:02x}")).collect();
        run(region_ops, &data, limit).map_err(|e| format!("{e}\ninput hex: {hex}"))?;
        if strict_panics < 3
            && matches!(run(region_ops_strict, &data, limit), Err(Failure::Panic(_)))
        {
            strict_panics += 1;
        }
    }
    // Without the filter the same shapes do reach the panic.
    assert_eq!(strict_panics, 3);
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
