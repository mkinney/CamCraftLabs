//! Turned-solid fixtures for CamCraftLabs#638; provenance: our own sampled circles and triangles.

use machinability::brep::{Brep, Edge, Face};
use std::f64::consts::{PI, TAU};

// A closed turned solid, with a full-diameter wall from z=0 down to -depth,
// then an optional smaller pilot/cone. All surfaces and adjacency are generated here.
pub fn part(d: f64, depth: f64, relief: f64, cone: bool, through: bool) -> Brep {
    let mut b = Brep {
        volume: 1.0,
        faces: vec![],
        edges: vec![],
    };
    let r = d / 2.0;
    let outer = r + 5.0;
    let bottom = if through {
        -depth
    } else {
        -depth - relief - 2.0
    };
    let removed = PI * r * r * depth
        + if through {
            0.0
        } else if cone {
            PI * r * r * relief / 3.0
        } else {
            PI * (r - 1.0).powi(2) * relief
        };
    b.volume = PI * outer * outer * -bottom - removed;
    surface(&mut b, "cylinder", outer, 0.0, outer, bottom, false);
    let top = surface(&mut b, "plane", outer, 0.0, r, 0.0, false);
    let wall = surface(&mut b, "cylinder", r, 0.0, r, -depth, true);
    edge(&mut b, top, wall, r, 0.0);
    if through {
        let back = surface(&mut b, "plane", outer, -depth, r, -depth, false);
        b.faces[back].normal = [0.0, 0.0, -1.0];
        for t in &mut b.faces[back].triangles {
            t.swap(1, 2);
        }
        edge(&mut b, wall, back, r, -depth);
    } else {
        let back = surface(&mut b, "plane", outer, bottom, 0.0, bottom, false);
        b.faces[back].normal = [0.0, 0.0, -1.0];
        for t in &mut b.faces[back].triangles {
            t.swap(1, 2);
        }
        if cone {
            let floor = surface(&mut b, "cone", r, -depth, 0.0, -depth - relief, true);
            edge(&mut b, wall, floor, r, -depth);
        } else if relief > 0.0 {
            let pilot_r = r - 1.0;
            let step = surface(&mut b, "plane", r, -depth, pilot_r, -depth, false);
            let pilot = surface(
                &mut b,
                "cylinder",
                pilot_r,
                -depth,
                pilot_r,
                -depth - relief,
                true,
            );
            let floor = surface(
                &mut b,
                "plane",
                pilot_r,
                -depth - relief,
                0.0,
                -depth - relief,
                false,
            );
            edge(&mut b, wall, step, r, -depth);
            edge(&mut b, step, pilot, pilot_r, -depth);
            edge(&mut b, pilot, floor, pilot_r, -depth - relief);
        } else {
            let floor = surface(&mut b, "plane", r, -depth, 0.0, -depth, false);
            edge(&mut b, wall, floor, r, -depth);
        }
    }
    b
}

/// A turned solid with a full-diameter wall from z=0 down to -depth, a shoulder, and a
/// smaller pilot that runs on to the open bottom of the part: a counterbore over a
/// through hole (CamCraftLabs#1640). `below` is the pilot's length under the shoulder.
pub fn part_cbore_through(d: f64, pilot_d: f64, depth: f64, below: f64) -> Brep {
    let mut b = Brep {
        volume: 1.0,
        faces: vec![],
        edges: vec![],
    };
    let r = d / 2.0;
    let pr = pilot_d / 2.0;
    let outer = r + 5.0;
    let bottom = -depth - below;
    b.volume = PI * outer * outer * (depth + below) - PI * r * r * depth - PI * pr * pr * below;
    surface(&mut b, "cylinder", outer, 0.0, outer, bottom, false);
    let top = surface(&mut b, "plane", outer, 0.0, r, 0.0, false);
    let wall = surface(&mut b, "cylinder", r, 0.0, r, -depth, true);
    edge(&mut b, top, wall, r, 0.0);
    let shoulder = surface(&mut b, "plane", r, -depth, pr, -depth, false);
    let pilot = surface(&mut b, "cylinder", pr, -depth, pr, bottom, true);
    edge(&mut b, wall, shoulder, r, -depth);
    edge(&mut b, shoulder, pilot, pr, -depth);
    let foot = surface(&mut b, "plane", outer, bottom, pr, bottom, false);
    b.faces[foot].normal = [0.0, 0.0, -1.0];
    for t in &mut b.faces[foot].triangles {
        t.swap(1, 2);
    }
    edge(&mut b, pilot, foot, pr, bottom);
    b
}

fn surface(b: &mut Brep, kind: &str, r0: f64, z0: f64, r1: f64, z1: f64, inside: bool) -> usize {
    let id = b.faces.len();
    let mut vertices = Vec::new();
    for (r, z) in [(r0, z0), (r1, z1)] {
        for i in 0..32 {
            let a = TAU * i as f64 / 32.0;
            vertices.push([r * a.cos(), r * a.sin(), z]);
        }
    }
    let mut triangles = Vec::new();
    for i in 0..32 {
        let j = (i + 1) % 32;
        for mut t in [[i, j, 32 + j], [i, 32 + j, 32 + i]] {
            if kind != "plane" && !inside {
                t.swap(1, 2);
            }
            triangles.push(t);
        }
    }
    b.faces.push(Face {
        tolerance: 0.0,
        id,
        kind: kind.into(),
        area: if kind == "plane" {
            PI * (r0 * r0 - r1 * r1)
        } else {
            TAU * r0 * (z1 - z0).abs()
        },
        normal: [0.0, 0.0, 1.0],
        origin: Some([0.0, 0.0, z0]),
        axis: (kind != "plane").then_some([0.0, 0.0, 1.0]),
        radius: (kind == "cylinder").then_some(r0),
        concave: (kind == "cylinder").then_some(inside),
        vertices,
        triangles,
    });
    id
}

fn edge(b: &mut Brep, a: usize, c: usize, r: f64, z: f64) {
    b.edges.push(Edge {
        faces: vec![a, c],
        line: false,
        a: [r, 0.0, z],
        b: [-r, 0.0, z],
        mid: [0.0, r, z],
        normals: None,
    });
}
