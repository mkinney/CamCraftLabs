//! Provenance: our own regression for CamCraftLabs#1589: on a narrow bar a raised section behind a
//! slope is no wall of the part, though the least chord of its top can cut a corner of the section
//! and leave the bar at its side.
#[path = "support/one_rule.rs"]
mod one_rule;
#[path = "support/plate.rs"]
#[allow(dead_code)]
mod support;
use one_rule::OneRule;
use support::plate;

/// The findings of the profile `top`, `wide` mm along Y, at `spacing` mm, in pp.
fn found(top: &[[f64; 2]], wide: f64, spacing: f64) -> Vec<String> {
    OneRule::new(&plate(top, (0.0, wide)), spacing).measured("pp")
}

/// The top of the part of CamCraftLabs#1589: a bar 1.54 mm thick and 1.95 mm wide, a section
/// 2.13 mm high and 1.36 mm long behind a slope of 1.22 mm, the bar going on 2.7 mm past it. The
/// flat bar before the slope is `lead` mm long. The issue names no length for it; from 15 mm on the
/// section has less than the 5 % of the wall measures that a main wall has at least.
fn top_of(lead: f64) -> Vec<[f64; 2]> {
    let (t, high, long, past, slope) = (1.54, 2.13, 1.36, 2.7, 1.22);
    let (from, to) = (lead + slope, lead + slope + long);
    vec![
        [0.0, t],
        [lead, t],
        [from, high],
        [to, high],
        [to, t],
        [to + past, t],
    ]
}

/// The part of CamCraftLabs#1589 gives no finding at all. `main` names the height of the section (1.54 to
/// 2.13 mm) at 1 and 0.5 mm; with only the chord of `rim::at_the_end` repaired the width of the bar at the
/// section was still named (1.54 to 1.95 mm) at 0.5 and 0.25 mm.
#[test]
fn a_raised_section_on_a_narrow_bar_is_no_wall() {
    for lead in [15.0, 16.0, 20.0, 30.0] {
        for spacing in [1.0, 0.5, 0.25] {
            let f = found(&top_of(lead), 1.95, spacing);
            assert!(f.is_empty(), "{lead} before it, at {spacing} mm: {f:?}");
        }
    }
}

/// The same bar and the same height, where the jump is real: a long section in the middle is a wall by its
/// share, and a short one is the thick end where the bar stops at it.
#[test]
fn a_long_section_or_an_end_of_the_same_bar_is_a_wall() {
    let long = [
        [0.0, 1.54],
        [16.0, 1.54],
        [17.22, 2.13],
        [25.22, 2.13],
        [25.22, 1.54],
        [33.22, 1.54],
    ];
    for (name, top) in [("long", &long[..]), ("end", &top_of(16.0)[..4])] {
        for spacing in [1.0, 0.5, 0.25] {
            let f = found(top, 1.95, spacing);
            assert!(
                f.len() == 1 && f[0].contains("(1.54 to "),
                "{name} at {spacing} mm: {f:?}"
            );
        }
    }
}

/// Two more sections near the corner of whose top the least chord leaves the bar at its side: their
/// height is no wall. The width of the second bar, or of the section, is not asked about.
#[test]
fn the_height_of_a_short_section_on_a_narrow_bar_is_no_wall() {
    for (high, long, wide) in [(2.4, 0.5, 2.2), (2.6, 1.0, 2.9)] {
        let to = 15.7 + long;
        let top = [
            [0.0, 1.9],
            [15.0, 1.9],
            [15.7, high],
            [to, high],
            [to, 1.9],
            [to + 8.4, 1.9],
        ];
        for spacing in [2.0, 1.0, 0.5] {
            let f = found(&top, wide, spacing);
            let named = format!("{high:.2} mm");
            assert!(
                f.iter().all(|x| !x.contains(&named)),
                "{high} on a bar {wide} wide at {spacing} mm: {f:?}"
            );
        }
    }
}
