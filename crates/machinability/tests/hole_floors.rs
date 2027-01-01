//! MACH-HOLE-FLAT-BOTTOM reads a floor only where the hole ends (CamCraftLabs#1641): a flat ring
//! beside the mouth of a through hole, with about the area of the hole, is no floor; a blind hole
//! with a flat bottom keeps the finding. Provenance: our own triangulated parts, sizes by hand.

use machinability::brep::{Brep, Edge, Face};
use machinability::geom::Mesh;
use machinability::holes;
use machinability::rules::{Hit, rules};
use machinability::settings::Settings;
use std::f64::consts::PI;

const TOP: f64 = 20.0;
const RULE: &str = "MACH-HOLE-FLAT-BOTTOM";

/// Points at `r` and height `z`, at the angles `from..=to` (in eighths of a turn).
fn arc(r: f64, z: f64, from: i32, to: i32) -> Vec<[f64; 3]> {
    (from..=to)
        .map(|i| {
            let a = f64::from(i) * PI / 4.0;
            [r * a.cos(), r * a.sin(), z]
        })
        .collect()
}

fn face(id: usize, kind: &str, normal: [f64; 3], vertices: Vec<[f64; 3]>) -> Face {
    Face {
        tolerance: 0.0,
        id,
        kind: kind.into(),
        area: 1.0,
        normal,
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        vertices,
        triangles: Vec::new(),
    }
}

fn wall(id: usize, r: f64, z0: f64, z1: f64) -> Face {
    let mut f = face(id, "cylinder", [0.0; 3], arc(r, z0, 0, 7));
    f.vertices.extend(arc(r, z1, 0, 7));
    f.area = 2.0 * PI * r * (z1 - z0);
    f.origin = Some([0.0, 0.0, z0]);
    f.axis = Some([0.0, 0.0, 1.0]);
    f.radius = Some(r);
    f.concave = Some(true);
    f
}

fn edge(a: usize, b: usize, r: f64, z: f64) -> Edge {
    Edge {
        faces: vec![a, b],
        line: false,
        a: [r, 0.0, z],
        b: [r, 0.0, z],
        mid: [-r, 0.0, z],
        normals: None,
    }
}

/// The ring between the radii `r` and `rr` at `z`, its area exact and its triangles a fan from
/// the inner ring to the outer.
fn ring_face(id: usize, r: f64, rr: f64, z: f64) -> Face {
    let mut f = face(id, "plane", [0.0, 0.0, 1.0], arc(rr, z, 0, 7));
    f.vertices.extend(arc(r, z, 0, 7));
    f.area = PI * (rr * rr - r * r);
    // vertices 0..8 are the outer ring, 8..16 the inner; 8 quads, each in two triangles.
    for k in 0..8 {
        let (a, b) = (k, (k + 1) % 8);
        let (c, d) = (8 + (k + 1) % 8, 8 + k);
        f.triangles.extend([[a, b, c], [a, c, d]]);
    }
    f
}

/// A through hole D`hole` up to a step at `zs`, then a counterbore D`dia` up to the top. Faces:
/// 0 top, 1 counterbore wall, 2 step, 3 hole wall, 4 bottom.
fn counterbored(hole: f64, dia: f64, zs: f64) -> Brep {
    let (r, rr) = (hole / 2.0, dia / 2.0);
    let out = 2.0 * dia.max(hole);
    let mut faces = vec![face(0, "plane", [0.0, 0.0, 1.0], arc(out, TOP, 0, 7))];
    faces[0].vertices.extend(arc(rr, TOP, 0, 7));
    faces.push(wall(1, rr, zs, TOP));
    faces.push(ring_face(2, r, rr, zs));
    faces.push(wall(3, r, 0.0, zs));
    let mut bottom = face(4, "plane", [0.0, 0.0, -1.0], arc(out, 0.0, 0, 7));
    bottom.vertices.extend(arc(r, 0.0, 0, 7));
    faces.push(bottom);
    let edges = vec![
        edge(0, 1, rr, TOP),
        edge(1, 2, rr, zs),
        edge(2, 3, r, zs),
        edge(3, 4, r, 0.0),
    ];
    Brep {
        volume: 1.0,
        faces,
        edges,
    }
}

/// A blind hole D`hole` from the top down to `zs`, with a flat floor at `zs`: a disc of the exact
/// area of the hole, its triangles a fan from the centre. Faces: 0 top, 1 wall, 2 floor, 3 bottom.
fn blind(hole: f64, zs: f64) -> Brep {
    let r = hole / 2.0;
    let out = 2.0 * hole;
    let mut faces = vec![face(0, "plane", [0.0, 0.0, 1.0], arc(out, TOP, 0, 7))];
    faces[0].vertices.extend(arc(r, TOP, 0, 7));
    faces.push(wall(1, r, zs, TOP));
    let mut floor = face(2, "plane", [0.0, 0.0, 1.0], vec![[0.0, 0.0, zs]]);
    floor.vertices.extend(arc(r, zs, 0, 7));
    floor.area = PI * r * r;
    for k in 0..8 {
        floor.triangles.push([0, 1 + k, 1 + (k + 1) % 8]);
    }
    faces.push(floor);
    let mut bottom = face(3, "plane", [0.0, 0.0, -1.0], arc(out, 0.0, 0, 7));
    bottom.vertices.push([0.0, 0.0, 0.0]);
    faces.push(bottom);
    let edges = vec![edge(0, 1, r, TOP), edge(1, 2, r, zs)];
    Brep {
        volume: 1.0,
        faces,
        edges,
    }
}

/// The MACH-HOLE-FLAT-BOTTOM findings of the part.
fn flats(b: &Brep) -> Vec<Hit> {
    let r = rules().unwrap_or_else(|e| panic!("{e}"));
    holes::check(&r, b, &Mesh::from_brep(b), &Settings::default())
        .unwrap_or_else(|e| panic!("{e}"))
        .into_iter()
        .filter(|h| h.finding.rule_id == RULE)
        .collect()
}

#[test]
fn a_through_hole_gets_no_flat_bottom_whatever_the_counterbore() {
    // the issue's part: D10 through, D14 counterbore 6 deep; the ring at its floor is
    // 75.4 mm2 against the 78.5 mm2 of the hole, within the 8 %.
    for (hole, dia) in [(10.0, 14.0), (10.0, 18.0), (10.0, 10.5)] {
        let b = counterbored(hole, dia, 14.0);
        assert!(flats(&b).is_empty(), "D{hole}/D{dia}");
    }
}

#[test]
fn a_blind_hole_with_a_flat_bottom_keeps_the_finding() {
    let b = blind(10.0, 5.0);
    let f = flats(&b);
    assert_eq!(
        f.len(),
        1,
        "{:?}",
        f.iter().map(|h| &h.finding).collect::<Vec<_>>()
    );
}

#[test]
fn a_counterbore_floor_with_only_a_small_hole_is_still_a_flat_bottom() {
    // D3.5 through a D14 counterbore: the ring lies inside the counterbore's wall, so it closes
    // the counterbore even though the axis passes through the small hole.
    let b = counterbored(3.5, 14.0, 14.0);
    let f = flats(&b);
    assert_eq!(
        f.len(),
        1,
        "{:?}",
        f.iter().map(|h| &h.finding).collect::<Vec<_>>()
    );
}
