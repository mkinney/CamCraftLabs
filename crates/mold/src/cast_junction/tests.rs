//! Exact junction finding wording for #711.
//! Provenance: our pre-extraction CAST-JUNCTION output and synthetic measurements.
use super::*;

#[test]
fn junction_findings_keep_precision_kind_and_suggestion() {
    let rules = crate::rules::rules().expect("rules");
    for (walls, kind) in [
        (vec![2.0; 2], "an L"),
        (vec![2.0; 3], "a T"),
        (vec![2.0; 4], "an X"),
    ] {
        let spot = Spot {
            at: [0.0; 3],
            axis: [0.0, 0.0, 1.0],
            ends: [[0.0; 3]; 2],
            circle: 3.4567,
            walls,
            faces: vec![1],
        };
        let f = finding(&rules, &spot, 1.5, "place".into(), vec![1]).finding;
        assert_eq!(
            f.what,
            format!(
                "Hot spot where walls meet: {kind} junction holds a circle of 3.46 mm, 1.73 x the thickest wall that meets there (2.00 mm)"
            )
        );
        if spot.walls.len() == 4 {
            assert_eq!(
                f.suggestions[0].fix,
                "Stagger the crossing walls so that they meet as two T junctions, or core a hole through the crossing."
            );
            assert_eq!(
                f.suggestions[0].trade_off,
                "Each T is a smaller hot spot than the X, but still one: thin the wall that joins there too."
            );
        }
        assert_eq!(
            f.why.measured.as_deref(),
            Some("circle 3.46 mm (1.73 x wall 2.00 mm)")
        );
        assert_eq!(
            f.why.limit.as_deref(),
            Some("at most 3.00 mm (1.5 x the wall)")
        );
    }
}
