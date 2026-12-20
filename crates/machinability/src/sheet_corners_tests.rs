//! The words of the corner note for one corner and for more, sharp or with a small radius.
//! Provenance: our own tests.

use super::Corners;
use crate::rules::rules;

/// The finding of corners with these radii in a 2 mm sheet, as (what, measured, limit).
fn words(radii: &[f64]) -> (String, String, String) {
    let mut c = Corners::default();
    for (i, r) in radii.iter().enumerate() {
        c.put([i, i], *r, [0.0; 3]);
    }
    let f = c
        .hit(&rules().expect("rules"), 2.0)
        .expect("a note")
        .finding;
    let what = f.what.split_once(": ").expect("title").1.to_string();
    let why = f.why;
    (
        what,
        why.measured.expect("measured"),
        why.limit.expect("limit"),
    )
}

#[test]
fn the_note_counts_the_corners_and_names_the_smallest_radius() {
    let limit = "R1.00 mm or more (0.5 x t, at least 0.8 mm)";
    for (radii, what, measured) in [
        (&[0.0][..], "1 corner of the blank with no radius", "sharp"),
        (
            &[0.4, 0.0],
            "2 corners of the blank with no radius",
            "sharp",
        ),
        (
            &[0.4],
            "1 corner of the blank with a radius down to 0.40 mm",
            "R0.40 mm",
        ),
        (
            &[0.5, 0.4],
            "2 corners of the blank with a radius down to 0.40 mm",
            "R0.40 mm",
        ),
    ] {
        let want = (what.to_string(), measured.to_string(), limit.to_string());
        assert_eq!(words(radii), want, "{radii:?}");
    }
}
