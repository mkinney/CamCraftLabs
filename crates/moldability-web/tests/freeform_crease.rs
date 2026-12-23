//! The reproductions of CamCraftLabs#1081 through the page's own code: the STEP file read by the
//! browser reader, and the mold verdict on the crease edge at the origin, in both face orders.
//! The exact normals of the two faces settle the verdict; the mesh fit of CamCraftLabs#1079, which
//! the issue reports wrong on these very shapes, is no longer what reads them. Provenance: our own
//! test geometry, stored under data/mold/freeform (tests/stepgen/freeform.rs of machinability-web).

use machinability::brep::{Brep, Edge};
use machinability_web::step;
use mold::topo::{is_sharp_edge, pair};
use std::path::PathBuf;

/// Reads one stored reproduction solid with the browser reader.
fn read(stem: &str) -> Brep {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/mold/freeform")
        .join(format!("{stem}.step"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    step::read(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The crease edge of a reproduction: the one at the origin (every reproduction has its crease
/// at x = 0, z = 0, along y).
fn origin_edge(b: &Brep) -> &Edge {
    b.edges
        .iter()
        .find(|e| {
            e.mid
                .iter()
                .zip([0.0, 0.0, 0.0])
                .all(|(a, b)| (a - b).abs() < 1e-9)
        })
        .expect("an edge at the origin")
}

/// The verdict on the origin edge in both face orders, with the reader's exact normals present.
fn verdict(stem: &str) -> bool {
    let b = read(stem);
    let e = origin_edge(&b);
    assert!(
        e.normals.is_some(),
        "{stem}: the browser reader wrote no exact normals for the crease edge"
    );
    let (a, c) = pair(&b, e).expect("the crease edge has two faces");
    let one = is_sharp_edge(e, a, c);
    assert_eq!(
        one,
        is_sharp_edge(e, c, a),
        "{stem}: the order of the faces moved the verdict"
    );
    one
}

/// CamCraftLabs#1081 items 1 to 3: the crease of 2.29 degrees between the two freeform faces is
/// sharp, and the two tangent shapes (uneven rows; a flat into a fourth-order face) are tangent,
/// in both orders.
#[test]
fn the_three_reproductions_give_the_right_answer_in_both_orders() {
    assert!(
        verdict("q1081_crease_5x5"),
        "item 1: the 2.29 degree crease"
    );
    assert!(
        !verdict("q1081_tangent_5x4"),
        "item 2: tangent faces, uneven rows"
    );
    assert!(
        !verdict("q1081_fourth_order"),
        "item 3: flat into a fourth-order face"
    );
}

/// CamCraftLabs#1081 item 4: the 8.77 and 2.59 degree inside creases that the mesh rows on their
/// chords hid from the fits are found through the reader, in both orders; the rows reproduction is
/// flat into its Bezier and reads as tangent.
#[test]
fn the_hidden_creases_are_found_through_the_reader() {
    assert!(
        verdict("q1081_bezier_877"),
        "item 4: the 8.77 degree crease"
    );
    assert!(
        verdict("q1081_bezier_259"),
        "item 4: the 2.59 degree crease"
    );
    assert!(
        !verdict("q1081_bezier_rows"),
        "the rows reproduction is tangent"
    );
}
