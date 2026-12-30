//! Provenance: our own regression for CamCraftLabs#1099, items 1 and 3: the thick ends of narrow
//! strips and bars, stepped and tapered, give the answer of the same end on a wide plate.
#[path = "support/one_rule.rs"]
mod one_rule;
#[path = "support/plate.rs"]
#[allow(dead_code)]
mod support;
use one_rule::OneRule;
use support::plate;

/// The findings of the profile `top`, `wide` mm along Y.
fn found(top: &[[f64; 2]], wide: f64, material: &str, spacing: f64) -> Vec<String> {
    OneRule::new(&plate(top, (0.0, wide)), spacing).measured(material)
}

/// A bar `t` thick and 16 mm long, with an end `high` thick and `long` mm long.
fn stepped(t: f64, high: f64, long: f64) -> [[f64; 2]; 4] {
    [[0.0, t], [16.0, t], [16.0, high], [16.0 + long, high]]
}

fn has_range(found: &[String], range: &str) -> bool {
    found.len() == 1 && found[0].contains(range)
}

/// The two strips of item 1, 3 mm wide.
#[test]
fn a_narrow_tapered_edge_on_a_strip_is_found_at_every_spacing() {
    let small = [[0.0, 1.0], [6.0, 1.0], [6.93, 1.3], [7.32, 1.3]];
    let large = [[0.0, 2.0], [12.0, 2.0], [14.1, 2.6], [14.88, 2.6]];
    for (top, range) in [(small, "(1.00 to 1.30 mm"), (large, "(2.00 to 2.60 mm")] {
        for m in ["pp", "abs"] {
            for spacing in [1.0, 0.5, 0.25] {
                let f = found(&top, 3.0, m, spacing);
                assert!(has_range(&f, range), "{range}, {m} at {spacing}: {f:?}");
            }
        }
    }
}

/// Few samples of a bar are where the ball fits in a short thick end: these ends, about as long as
/// they are thick, were missed at these spacings on a bar 6 mm wide.
#[test]
fn a_short_thick_end_on_a_bar_is_found_at_wide_spacings() {
    // The bar and the end in mm, the length of the end as a share of its thickness, the spacing.
    for (t, high, share, spacing, range) in [
        (1.25, 1.625, 1.0, 1.0, "(1.25 to 1.63 mm"),
        (1.25, 1.625, 1.0, 2.0, "(1.25 to 1.63 mm"),
        (1.75, 2.275, 0.95, 2.0, "(1.75 to 2.28 mm"),
        (1.75, 2.625, 1.0, 2.0, "(1.75 to 2.63 mm"),
    ] {
        let top = [[0.0, t], [8.0, t], [8.0, high], [8.0 + share * high, high]];
        for m in ["pp", "abs"] {
            let f = found(&top, 6.0, m, spacing);
            assert!(has_range(&f, range), "{range}, {m} at {spacing}: {f:?}");
        }
    }
}

/// Bars 1.0 to 1.8 times as wide as their end is thick, the end 1.0 to 1.6 times as long. Of
/// these 200 the slid ball misses 44 at 2 mm and 4 at 1 mm; without it 75 and 9 were missed. The
/// limits are a little above the measured counts.
#[test]
fn most_thick_ends_of_bars_are_found_at_wide_spacings() {
    let mut state = 0x0FED_CBA9_8765_4321_u64;
    let mut next = |lo: f64, hi: f64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        lo + (hi - lo) * (state % 1_000_000) as f64 / 1e6
    };
    let mut missed = [0; 2];
    for _ in 0..200 {
        let t = next(1.5, 3.0);
        let high = t * (1.0 + next(0.2, 0.5));
        let (long, wide) = (high * next(1.0, 1.6), high * next(1.0, 1.8));
        let range = format!("({t:.2} to {high:.2} mm");
        for (k, spacing) in [2.0, 1.0].into_iter().enumerate() {
            let f = found(&stepped(t, high, long), wide, "pp", spacing);
            missed[k] += usize::from(!has_range(&f, &range));
        }
    }
    assert!(missed[0] <= 50 && missed[1] <= 5, "{missed:?}");
}

/// The part of item 3: its end is 1.6 mm long, less than the wall of 1.9 mm is thick, and few
/// samples stand on it, but it is the thick end of a step at the end of the part: the pair of its
/// skins and the step are the evidence that it is the end of the wall it rises from, as the land
/// behind a taper is (CamCraftLabs#1068, #1099). The bar is 3.6 mm wide, about as wide across as
/// its end is long; at every spacing the finding names the two thicknesses of the part.
#[test]
fn a_short_thick_end_at_the_end_of_a_bar_is_a_wall() {
    for m in ["pp", "abs"] {
        for spacing in [2.0, 1.0, 0.5, 0.25] {
            let f = found(&stepped(1.9, 2.6, 1.6), 3.6, m, spacing);
            assert!(has_range(&f, "(1.90 to 2.60 mm"), "{m} at {spacing}: {f:?}");
        }
    }
}

/// The same profile on a plate 40 mm wide: its end is a rim running across the end of a wide part,
/// not the end of a bar (CamCraftLabs#1068, and the review of CamCraftLabs#1063 in
/// `wall_var_join.rs`). The step's height is no wall there, at any spacing.
#[test]
fn the_same_step_on_a_wide_plate_is_a_rim() {
    for spacing in [2.0, 1.0, 0.5, 0.25] {
        let f = found(&stepped(1.9, 2.6, 1.6), 40.0, "pp", spacing);
        assert!(f.is_empty(), "{spacing}: {f:?}");
    }
}

/// A step up and back down in the middle of a plate is no end of the part: the part goes on past
/// it on both sides, and its thick middle is no wall of the step's own (CamCraftLabs#1099).
#[test]
fn a_step_in_the_middle_of_a_plate_is_no_thick_end() {
    let top = [
        [0.0, 1.9],
        [8.0, 1.9],
        [8.0, 2.6],
        [10.0, 2.6],
        [10.0, 1.9],
        [18.0, 1.9],
    ];
    for spacing in [2.0, 1.0, 0.5, 0.25] {
        let f = found(&top, 3.6, "pp", spacing);
        assert!(f.is_empty(), "{spacing}: {f:?}");
    }
}

/// The profile of a raised section in the middle of a bar 1.9 mm thick: `long` mm long and `high`
/// thick, with sides `slope` mm long on the left and on the right, `right` mm of the bar past it.
fn raised(high: f64, long: f64, slope: (f64, f64), right: f64) -> [[f64; 2]; 6] {
    let from = 8.0 + slope.0;
    let to = from + long + slope.1;
    [
        [0.0, 1.9],
        [8.0, 1.9],
        [from, high],
        [from + long, high],
        [to, 1.9],
        [to + right, 1.9],
    ]
}

/// The part of the review of CamCraftLabs#1572 and the raised sections round it, stepped and with a
/// slope on one side: the bar goes on past both sides, so the height of the section is no wall,
/// however long, high and wide it is and however much of the bar is past it. Left out are the
/// sections that hold a ball of 0.9 times their height: the ball makes those a wall
/// (CamCraftLabs#1034), not the step. The width of a section named as a wall is not asked about.
#[test]
fn no_raised_section_in_the_middle_of_a_bar_is_a_thick_end() {
    // How long a section of this height is, where the bar goes on, when it holds that ball.
    let holds = |high: f64| {
        let r = 0.45 * high;
        2.0 * (r * r - (1.9 - r) * (1.9 - r)).sqrt()
    };
    let (mut wrong, mut asked) = (Vec::new(), 0);
    for high in [2.4, 2.6, 2.8, 3.1] {
        for long in [0.5, 0.8, 1.0, 1.2, 1.4, 1.6, 1.8] {
            for wide in [3.6, 5.0, 9.0] {
                for right in [1.0, 8.4] {
                    for slope in [(0.0, 0.0), (0.7, 0.0), (0.0, 0.7)] {
                        if long + slope.0 + slope.1 >= holds(high) {
                            continue;
                        }
                        let top = raised(high, long, slope, right);
                        for spacing in [2.0, 1.0, 0.5] {
                            let f = found(&top, wide, "pp", spacing);
                            asked += 1;
                            if f.iter().any(|x| x.contains(&format!("{high:.2} mm"))) {
                                wrong.push(format!(
                                    "{high} x {long} x {wide}, {right} past it, {slope:?} at {spacing}: {f:?}"
                                ));
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(asked > 1000, "{asked}");
    let top = raised(2.6, 1.6, (0.0, 0.0), 8.4);
    for m in ["pp", "abs"] {
        let f = found(&top, 3.6, m, 0.25);
        assert!(f.is_empty(), "{m} at 0.25: {f:?}");
    }
    assert!(wrong.is_empty(), "{}: {}", wrong.len(), wrong.join("\n"));
}

/// The bar past the section may be thinner or thicker than the bar before it: it goes on all the same.
#[test]
fn a_bar_that_goes_on_at_another_thickness_does_not_end_at_the_step() {
    for past in [0.1, 0.6, 1.2, 2.1, 3.4] {
        let mut top = raised(2.6, 1.6, (0.0, 0.0), 8.4);
        top[4][1] = past;
        top[5][1] = past;
        for spacing in [2.0, 1.0, 0.5, 0.25] {
            let f = found(&top, 3.6, "pp", spacing);
            assert!(
                f.iter().all(|x| !x.contains("2.60 mm")),
                "{past} at {spacing}: {f:?}"
            );
        }
    }
}

/// A low rib in the middle of a plate, as wide as the ball that fills its height with the plate, is no
/// end of the part: the slid ball does not make that height a wall.
#[test]
fn a_low_rib_in_the_middle_is_no_thick_end() {
    let top = [
        [0.0, 1.5],
        [10.0, 1.5],
        [10.0, 2.5],
        [12.25, 2.5],
        [12.25, 1.5],
        [22.25, 1.5],
    ];
    for spacing in [2.0, 1.0, 0.5] {
        let f = found(&top, 20.0, "pp", spacing);
        assert!(f.is_empty(), "{spacing}: {f:?}");
    }
}
