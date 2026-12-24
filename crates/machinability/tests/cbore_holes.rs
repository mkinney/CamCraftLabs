//! MACH-CBORE with MACH-HOLE-SIZE (CamCraftLabs#640, review of e10235d1): the bores of a
//! counterbore sized for a cap screw are no odd drill size, and a counterbore whose step is split
//! into several faces is one counterbore.

use machinability::brep::{Brep, Edge, Face};
use machinability::cbore;
use machinability::geom::Mesh;
use machinability::holes;
use machinability::rules::rules;
use machinability::settings::Settings;
use std::f64::consts::PI;

const TOP: f64 = 20.0;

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

fn edge(a: usize, b: usize, r: f64, z: f64, at: f64) -> Edge {
    let p = [r * at.cos(), r * at.sin(), z];
    Edge {
        faces: vec![a, b],
        line: false,
        a: p,
        b: p,
        mid: p,
        normals: None,
    }
}

/// A through hole D`hole` up to a step at `TOP - depth`, then a counterbore D`dia` up to the top.
/// Faces: 0 top, 1 counterbore wall, 2 step, 3 hole wall, 4 bottom; with `split`, the step is
/// two half rings, 2 and 5. Without a counterbore (`dia` 0), faces 0 top, 3 hole, 4 bottom.
fn part(hole: f64, dia: f64, depth: f64, split: bool) -> Brep {
    let (r, rr, zs) = (hole / 2.0, dia / 2.0, TOP - depth);
    let out = 2.0 * hole.max(dia);
    let mut faces = vec![face(0, "plane", [0.0, 0.0, 1.0], arc(out, TOP, 0, 7))];
    let mut edges = Vec::new();
    if dia == 0.0 {
        faces.push(wall(3, r, 0.0, TOP));
        edges.push(edge(0, 3, r, TOP, PI));
    } else {
        faces.push(wall(1, rr, zs, TOP));
        let half = |id: usize, from: i32, to: i32| {
            let mut f = face(id, "plane", [0.0, 0.0, 1.0], arc(rr, zs, from, to));
            f.vertices.extend(arc(r, zs, from, to));
            f
        };
        let steps: Vec<(usize, f64)> = if split {
            faces.push(half(2, 0, 4));
            faces.push(half(5, 4, 8));
            vec![(2, PI / 2.0), (5, 1.5 * PI)]
        } else {
            faces.push(half(2, 0, 7));
            vec![(2, PI)]
        };
        faces.push(wall(3, r, 0.0, zs));
        edges.push(edge(0, 1, rr, TOP, PI));
        for (id, at) in steps {
            edges.push(edge(1, id, rr, zs, at));
            edges.push(edge(id, 3, r, zs, at));
        }
    }
    faces.push(face(4, "plane", [0.0, 0.0, -1.0], arc(out, 0.0, 0, 7)));
    edges.push(edge(3, 4, r, 0.0, PI));
    faces.sort_by_key(|f| f.id);
    Brep {
        volume: 1.0,
        faces,
        edges,
    }
}

/// The rules of both checks on the part: (MACH-CBORE, MACH-HOLE-SIZE) findings, by `what`.
fn both(b: &Brep) -> (Vec<String>, Vec<String>) {
    let r = rules().unwrap_or_else(|e| panic!("{e}"));
    let cb = cbore::check(&r, b, &[]).unwrap_or_else(|e| panic!("{e}"));
    let hs = holes::check(&r, b, &Mesh::from_brep(b), &Settings::default())
        .unwrap_or_else(|e| panic!("{e}"));
    let what = |h: &machinability::rules::Hit| h.finding.what.clone();
    (
        cb.iter().map(what).collect(),
        hs.iter()
            .filter(|h| h.finding.rule_id == "MACH-HOLE-SIZE")
            .map(what)
            .collect(),
    )
}

#[test]
fn a_counterbore_of_the_table_gives_no_note_of_either_rule() {
    // the issue's first example, and the M8 row
    for (hole, dia, depth) in [(6.4, 11.25, 6.5), (8.4, 14.25, 8.0)] {
        let (cb, size) = both(&part(hole, dia, depth, false));
        assert!(cb.is_empty(), "D{hole}/D{dia}: {cb:?}");
        assert!(size.is_empty(), "D{hole}/D{dia}: {size:?}");
    }
}

#[test]
fn the_wrong_counterbore_is_one_note_and_its_clearance_hole_none() {
    // D10 over D6.6: MACH-CBORE says D11.25 for M6; D6.6 is an M6 clearance hole
    let (cb, size) = both(&part(6.6, 10.0, 6.5, false));
    assert_eq!(cb.len(), 1, "{cb:?}");
    assert!(size.is_empty(), "{size:?}");
    // the shallow M8 counterbore: the depth is the note, not the sizes
    let (cb, size) = both(&part(8.4, 14.25, 3.0, false));
    assert_eq!(cb.len(), 1, "{cb:?}");
    assert!(size.is_empty(), "{size:?}");
}

#[test]
fn a_plain_hole_of_a_counterbore_size_is_still_an_odd_drill_size() {
    assert!(!holes::is_common_size(11.25));
    let (cb, size) = both(&part(11.25, 0.0, 0.0, false));
    assert!(cb.is_empty(), "{cb:?}");
    assert_eq!(size.len(), 1, "{size:?}");
}

#[test]
fn a_step_in_two_faces_is_one_counterbore() {
    let one = cbore::find(&part(6.6, 10.0, 5.0, false));
    let two = cbore::find(&part(6.6, 10.0, 5.0, true));
    assert_eq!(one.len(), 1, "{one:?}");
    assert_eq!(two.len(), 1, "{two:?}");
    assert!((two[0].depth - one[0].depth).abs() < 1e-9, "{two:?}");
    let mut faces = two[0].faces.clone();
    faces.sort_unstable();
    assert_eq!(faces, vec![1, 2, 5]);
    let (cb, _) = both(&part(6.6, 10.0, 5.0, true));
    assert_eq!(cb.len(), 1, "{cb:?}");
}
