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
/// flat bar before the slope is `lead` mm long. The issue names no length for it; 16 mm is one
/// where `main` names the section as a wall and this rule is quiet at 1 mm.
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

/// The part of CamCraftLabs#1589 gives no finding that names the section. At 1 mm it gives no
/// finding at all; at 0.5 mm the width of the bar under the section is still named (1.54 to
/// 1.95 mm) -- no finding of the section's height, but a finding of the bar's own width that the
/// chord repair of CamCraftLabs#1589 does not touch and the owner of the rule has to judge. On
/// `main` the section is named as a wall (1.54 to 2.13 mm) at both spacings.
#[test]
fn a_raised_section_on_a_narrow_bar_is_no_wall() {
    let top = top_of(16.0);
    let f = found(&top, 1.95, 1.0);
    assert!(f.is_empty(), "at 1 mm: {f:?}");
    let f = found(&top, 1.95, 0.5);
    assert!(f.iter().all(|s| !s.contains("2.13")), "at 0.5 mm: {f:?}");
}
