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
