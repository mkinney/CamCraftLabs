//! Provenance: our own regression for the review of CamCraftLabs#1063: a finding of MOLD-WALL-VAR
//! that the earlier rule gives rightly is kept when the added wall measure of CamCraftLabs#1053
//! would lose it.
#[path = "support/plate.rs"]
mod support;
use support::{measured, plate};

#[test]
fn a_short_thick_end_of_a_plate_keeps_its_finding() {
    // A 2 mm plate with an end 3 mm thick and 2.85 mm wide, 10 mm along Y: the wall varies by
    // 50 %. The pair samples of the added measure join the end's region, and no ball beside it
    // was left to certify it; the earlier rule finds it.
    let top = [[0.0, 2.0], [8.0, 2.0], [8.0, 3.0], [10.85, 3.0]];
    for m in ["pp", "abs"] {
        for spacing in [1.0, 0.5] {
            let found = measured(&plate(&top, (-5.0, 5.0)), m, spacing);
            assert_eq!(found.len(), 1, "{m} at {spacing}: {found:?}");
            assert!(
                found[0].contains("2.00 to 3.00 mm"),
                "{m} at {spacing}: {found:?}"
            );
        }
    }
}

#[test]
fn a_narrow_edge_behind_a_taper_is_found_at_one_mm_too() {
    // A 2 mm plate rising to 3 mm at 3.1:1, with an edge 0.9 mm wide, 40 mm along Y (review of
    // CamCraftLabs#1063 at 92c41fc1). At 1 mm the skin under the edge has no samples, and its
    // region counted one skin only, under the pad share; it was found at 0.5 and 0.25 mm.
    let top = [[0.0, 2.0], [12.0, 2.0], [15.1, 3.0], [16.0, 3.0]];
    for m in ["pp", "abs"] {
        for spacing in [1.0, 0.5, 0.25] {
            let found = measured(&plate(&top, (-20.0, 20.0)), m, spacing);
            assert_eq!(
                found,
                vec!["variation 50.0 % (2.00 to 3.00 mm, nominal wall 2.00 mm)".to_string()],
                "{m} at {spacing}"
            );
        }
    }
}

#[test]
fn a_short_narrow_edge_behind_a_taper_is_found_at_one_mm() {
    // The same edge 0.9 mm wide, 10 mm along Y (review of CamCraftLabs#1063 at 14bcca42). At
    // 1 mm the bottom has no sample under the edge, so no ray came back to it, and the pair of
    // faces measured none of its samples; it was found at 2, 0.5 and 0.25 mm.
    let top = [[0.0, 2.0], [8.0, 2.0], [11.1, 3.0], [12.0, 3.0]];
    for m in ["pp", "abs"] {
        for spacing in [2.0, 1.0, 0.5, 0.25] {
            let found = measured(&plate(&top, (-5.0, 5.0)), m, spacing);
            assert_eq!(
                found,
                vec!["variation 50.0 % (2.00 to 3.00 mm, nominal wall 2.00 mm)".to_string()],
                "{m} at {spacing}"
            );
        }
    }
}

#[test]
fn the_width_of_an_end_wider_than_it_is_tall_is_no_wall() {
    // A strip 3.02 mm wide, 2.5 mm thick, with an end 2.7 mm thick: the wall varies by 8 %,
    // within the limit of pp (review of CamCraftLabs#1063 at 14bcca42). The sliding ball that
    // fills 3.02 mm within FILLS fits in the 2.7 mm end, and made its width a wall at 1 mm.
    let top = [[0.0, 2.5], [7.0, 2.5], [7.0, 2.7], [9.75, 2.7]];
    for m in ["pp", "abs"] {
        for spacing in [2.0, 1.0, 0.5, 0.25] {
            let found = measured(&plate(&top, (0.0, 3.02)), m, spacing);
            assert!(found.is_empty(), "{m} at {spacing}: {found:?}");
        }
    }
}

#[test]
fn a_ball_in_a_thinner_plate_does_not_make_the_width_of_a_strip_a_wall() {
    // A strip 3 mm wide, 2.5 mm thick, with an end 2.75 mm thick: the wall varies by 10 %, within
    // the limit of pp. The ball that fills 2.75 mm within FILLS also fits in the 2.5 mm plate, and
    // made the end's region a wall with the strip's 3 mm width in it (review of CamCraftLabs#1063
    // at 92c41fc1). `main` gives the same 18.2 % at 2 mm, so that spacing is not asserted here.
    let top = [[0.0, 2.5], [7.0, 2.5], [7.0, 2.75], [10.3, 2.75]];
    for m in ["pp", "abs"] {
        for spacing in [1.0, 0.5, 0.25] {
            let found = measured(&plate(&top, (0.0, 3.0)), m, spacing);
            assert!(found.is_empty(), "{m} at {spacing}: {found:?}");
        }
    }
}
