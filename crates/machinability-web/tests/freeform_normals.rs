//! The reproduction solids of CamCraftLabs#1081, read from the files they are stored as under
//! `data/mold/freeform/`: every edge carries the exact normals of its two faces, the crease
//! angles are the true ones, and `densify` no longer makes a chord point of rounding noise.
//! Provenance: our own test geometry (tests/stepgen/freeform.rs); the entities are those of
//! ISO 10303-42.

// Each test file compiles the stepgen writer for itself; the functions this file does not use
// are dead code here (CamCraftLabs#1081).
#[allow(dead_code)]
mod stepgen;

use machinability::brep::{Brep, Edge};
use machinability::geom::{V, cross, len, sub};
use machinability_web::step;
use machinability_web::uvloop::densify;
use std::path::PathBuf;

use stepgen::freeform;

/// The stored STEP file of one reproduction solid.
fn file(stem: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../data/mold/freeform")
        .join(format!("{stem}.step"))
}

/// Reads the stored STEP file of one reproduction solid.
fn read(stem: &str) -> Brep {
    let path = file(stem);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    step::read(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The edge of a solid that runs through the crease at the origin (every reproduction has its
/// crease at x = 0, z = 0, along y).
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

/// The angle between an edge's two exact normals, in degrees.
fn normal_angle(e: &Edge) -> f64 {
    let [na, nb] = e.normals.expect("the readers write the normals");
    len(cross(na, nb)).asin().to_degrees()
}

/// The stored files are the writer's text, byte for byte: a change to the writer that does not
/// change the stored files is a change to nothing the tests read.
#[test]
fn the_stored_files_are_the_writer_s_text() {
    for (stem, text) in freeform::solids() {
        let path = file(stem);
        let stored =
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_eq!(
            stored, text,
            "{stem} differs from the writer; run the ignored test"
        );
    }
}

/// Writes the stored files again, after a change to the writer on purpose:
/// `cargo test -p machinability-web --test freeform_normals regenerate -- --ignored`.
#[test]
#[ignore = "regenerates data/mold/freeform from the writer"]
fn regenerate_the_stored_files() {
    for (stem, text) in freeform::solids() {
        let path = file(stem);
        std::fs::write(&path, text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    }
}

/// Every edge of every reproduction carries the outward normals of its two faces (CamCraftLabs#1081).
#[test]
fn every_edge_carries_the_two_face_normals() {
    for (stem, _) in freeform::solids() {
        let b = read(stem);
        assert!(
            b.edges.iter().all(|e| e.normals.is_some()),
            "{stem}: an edge without its two face normals"
        );
    }
}

/// The crease of CamCraftLabs#1081 item 1: two freeform faces meeting at 2.29 degrees read as
/// 2.29 degrees, not as tangent (the fit of the PR head read it as tangent).
#[test]
fn the_two_freeform_crease_reads_as_it_is() {
    let ang = normal_angle(origin_edge(&read("q1081_crease_5x5")));
    assert!((ang - 2.29).abs() < 0.01, "crease {ang}");
}

/// The two tangent faces of CamCraftLabs#1081 item 2, with different row counts, read as tangent:
/// the false corner of the PR head is gone.
#[test]
fn the_tangent_faces_with_uneven_rows_read_as_tangent() {
    let ang = normal_angle(origin_edge(&read("q1081_tangent_5x4")));
    assert!(ang < 0.001, "tangent read as {ang}");
}

/// The flat into the fourth-order face of CamCraftLabs#1081 item 3 reads as tangent.
#[test]
fn the_flat_into_a_fourth_order_face_reads_as_tangent() {
    let ang = normal_angle(origin_edge(&read("q1081_fourth_order")));
    assert!(ang < 0.001, "tangent read as {ang}");
}

/// The two creases of CamCraftLabs#1081 item 4 read through the reader as themselves: the
/// browser reader's exact normals give the 8.77 and the 2.59 degree creases that the mesh rows
/// on their chords hid from the fits.
#[test]
fn the_hidden_creases_read_through_the_reader() {
    let a = normal_angle(origin_edge(&read("q1081_bezier_877")));
    assert!((a - 8.77).abs() < 0.01, "crease {a}");
    let b = normal_angle(origin_edge(&read("q1081_bezier_259")));
    assert!((b - 2.59).abs() < 0.01, "crease {b}");
    // The rows reproduction is flat into its Bezier: tangent at the edge.
    let c = normal_angle(origin_edge(&read("q1081_bezier_rows")));
    assert!(c < 0.001, "tangent read as {c}");
}

/// `densify` keeps a segment whose (u, v) length is a whole number of grid steps within the
/// rounding noise (CamCraftLabs#1081): a ratio of 1 does not become 2 parts, and a point is not
/// put half way along the chord of a boundary step.
#[test]
fn densify_keeps_a_whole_number_of_steps() {
    let at = |end: f64| {
        let lp: Vec<V> = vec![[0.0, 0.0, 0.0], [3.0, 0.0, 0.0]];
        let uvs = vec![(0.0, 0.0), (end, 0.0)];
        densify(&lp, &uvs, (Some(1.0), None), true)
    };
    // A ratio of 1 within the noise: the two ends only, no point along the chord.
    let (pts, _) = at(1.0 + 1e-12);
    assert_eq!(pts.len(), 2, "rounding noise split a step: {pts:?}");
    // A whole number of steps: no extra point either.
    let (pts, _) = at(2.0);
    assert_eq!(pts.len(), 4, "a whole number of steps was split");
    // A real fraction: the segment is split, and the new points are on the chord (#258).
    let (pts, _) = at(2.5);
    assert_eq!(pts.len(), 6, "a fraction of a step was not split");
    assert!(sub(pts[1], [1.0, 0.0, 0.0]).iter().all(|d| d.abs() < 1e-12));
    assert!(sub(pts[2], [2.0, 0.0, 0.0]).iter().all(|d| d.abs() < 1e-12));
    // Just above the noise: a real split stays.
    let (pts, _) = at(1.0 + 1e-6);
    assert_eq!(pts.len(), 4, "a real split was dropped");
}

/// The mesh of a cone, a sphere or a torus is not changed: only a freeform face has the tolerance.
#[test]
fn densify_leaves_the_other_faces_as_they_were() {
    let lp: Vec<V> = vec![[0.0, 0.0, 0.0], [3.0, 0.0, 0.0]];
    let uvs = vec![(0.0, 0.0), (1.0 + 1e-12, 0.0)];
    let (pts, _) = densify(&lp, &uvs, (Some(1.0), None), false);
    assert_eq!(pts.len(), 4, "{pts:?}");
}
