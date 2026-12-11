//! Silicone vents at every high point (CamCraftLabs#236, RESIN-BOX "vents at the high points"):
//! a peak or dome above a large flat top gets its own vent, not only the flat faces that are
//! big enough for an ejector pin; a high point with part above it is named in a note.

mod make_common;

use machinability::brep::{Brep, Face};
use make_common::{part, silicone_settings};
use mold::shape::Shape;
use mold::silicone::make;
use mold::silicone_vents::{high_points, plateaus};

type P = [f64; 3];

fn face(id: usize, normal: P, vertices: Vec<P>, triangles: Vec<[usize; 3]>) -> Face {
    Face {
        id,
        kind: "plane".into(),
        area: 0.0,
        normal,
        origin: vertices.first().copied(),
        axis: None,
        radius: None,
        concave: None,
        vertices,
        triangles,
    }
}

/// A closed box from `lo` to `hi`, as six flat faces of two triangles each.
fn box_faces(lo: P, hi: P, first_id: usize) -> Vec<Face> {
    let (x0, y0, z0, x1, y1, z1) = (lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]);
    let quad = |id, n: P, q: [P; 4]| face(id, n, q.to_vec(), vec![[0, 1, 2], [0, 2, 3]]);
    vec![
        quad(
            first_id,
            [0.0, 0.0, -1.0],
            [[x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]],
        ),
        quad(
            first_id + 1,
            [0.0, 0.0, 1.0],
            [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
        ),
        quad(
            first_id + 2,
            [-1.0, 0.0, 0.0],
            [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
        ),
        quad(
            first_id + 3,
            [1.0, 0.0, 0.0],
            [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]],
        ),
        quad(
            first_id + 4,
            [0.0, -1.0, 0.0],
            [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
        ),
        quad(
            first_id + 5,
            [0.0, 1.0, 0.0],
            [[x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]],
        ),
    ]
}

/// A four-sided peak over the square `lo`..`hi` at height `z`, with its tip at `tip`: four
/// sloping faces, none of them flat.
fn peak(lo: [f64; 2], hi: [f64; 2], z: f64, tip: P, first_id: usize) -> Vec<Face> {
    let b = [
        [lo[0], lo[1], z],
        [hi[0], lo[1], z],
        [hi[0], hi[1], z],
        [lo[0], hi[1], z],
    ];
    (0..4)
        .map(|i| {
            let (a, c) = (b[i], b[(i + 1) % 4]);
            let n = [
                (a[1] - c[1]).signum() * 0.5,
                (c[0] - a[0]).signum() * 0.5,
                0.7,
            ];
            face(first_id + i, n, vec![a, c, tip], vec![[0, 1, 2]])
        })
        .collect()
}

/// A 20 x 20 x 5 mm block with a 4 mm square peak 3 mm high near one corner of its top.
fn block_with_peak() -> Brep {
    let mut faces = box_faces([0.0; 3], [20.0, 20.0, 5.0], 0);
    faces.extend(peak([14.0, 14.0], [18.0, 18.0], 5.0, [16.0, 16.0, 8.0], 6));
    Brep {
        volume: 2000.0,
        faces,
        edges: Vec::new(),
    }
}

fn vents(m: &mold::silicone::SiliconeMade) -> Vec<P> {
    m.plan
        .cuts
        .iter()
        .filter(|c| c.piece.starts_with("Vent"))
        .filter_map(|c| match c.shape {
            Shape::Cylinder { base, .. } => Some(base),
            _ => None,
        })
        .collect()
}

fn settings() -> mold::make::MakeSettings {
    silicone_settings("peak", "resin-silicone", "smooth-cast-300", "mold-star")
}

#[test]
fn a_peak_above_a_large_flat_top_gets_its_own_vent() {
    let b = block_with_peak();
    // The two high plateaus: the flat top (its four corners) and the tip of the peak.
    let tops = plateaus(&b);
    assert_eq!(tops.len(), 2, "{tops:?}");
    assert!(
        tops.iter().any(|p| p == &vec![[16.0, 16.0, 8.0]]),
        "{tops:?}"
    );

    let m = make("peak.brep.json", &b, &settings()).expect("make");
    let v = vents(&m);
    assert_eq!(v.len(), 2, "{v:?}");
    // The scaled tip of the peak: about (16, 16, 8) from the origin (10, 10, 0).
    let k = m.plan.factor;
    let tip = [10.0 + 6.0 * k, 10.0 + 6.0 * k, 8.0 * k];
    assert!(
        v.iter()
            .any(|a| (0..3).all(|i| (a[i] - tip[i]).abs() < 1e-3)),
        "no vent at the tip {tip:?}: {v:?}"
    );
    // The flat top keeps its vent at its middle, from the ejector-face rule of CamCraftLabs#234.
    assert!(v.iter().any(|a| (a[2] - 5.0 * k).abs() < 1e-3), "{v:?}");
    let box_note = m
        .report
        .findings
        .iter()
        .find(|f| f.rule_id == "RESIN-BOX")
        .map(|f| f.what.clone())
        .unwrap_or_default();
    assert!(box_note.contains("2 vent(s)"), "{box_note}");
}

#[test]
fn the_flat_faces_alone_give_the_same_vents_as_before() {
    // The boss: a plate with a boss; both flat tops have a pin-sized face, so no vent is added
    // and the stored lane output (make_void) stays as it is.
    let b = part("boss");
    let r = mold::fit::Tables::shipped().expect("tables").rules;
    let p = b.bbox().0[2];
    let pins = mold::make_feed::ejectors(&r, &b, p).expect("pins");
    let h = high_points(&r, &b, p).expect("high points");
    assert_eq!(h.vents.len(), pins.len());
    assert!(h.covered.is_empty());
}

#[test]
fn a_high_point_with_part_above_it_is_named_not_vented() {
    // A peak inside the block, under its top: no vent can rise from it.
    let mut b = block_with_peak();
    b.faces
        .extend(peak([4.0, 4.0], [8.0, 8.0], 1.0, [6.0, 6.0, 3.0], 20));
    let r = mold::fit::Tables::shipped().expect("tables").rules;
    let h = high_points(&r, &b, 0.0).expect("high points");
    assert_eq!(h.covered, vec![[6.0, 6.0, 3.0]]);
    assert_eq!(h.vents.len(), 2, "{:?}", h.vents);
    let m = make("peak.brep.json", &b, &settings()).expect("make");
    assert!(
        m.plan
            .notes
            .iter()
            .any(|n| n.contains("has part above it") && n.contains("(6.0, 6.0, 3.0)")),
        "{:?}",
        m.plan.notes
    );
}

#[test]
fn a_part_wholly_at_the_parting_plane_still_gets_one_vent() {
    let b = block_with_peak();
    let r = mold::fit::Tables::shipped().expect("tables").rules;
    let h = high_points(&r, &b, 8.0).expect("high points");
    assert_eq!(h.vents, vec![[16.0, 16.0, 8.0]]);
}
