//! The fixtures of `gate_place.rs` (CamCraftLabs#578): boxes and plates built face by face, and
//! the checks that the tests share.

use machinability::brep::{Brep, Face};
use mold::gate_place::Input;
use mold::make::Made;

pub type P = [f64; 3];

pub fn quad(id: usize, normal: P, q: [P; 4]) -> Face {
    Face {
        tolerance: 0.0,
        id,
        kind: "plane".into(),
        area: 0.0,
        normal,
        origin: Some(q[0]),
        axis: None,
        radius: None,
        concave: None,
        vertices: q.to_vec(),
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    }
}

/// A closed box from `lo` to `hi`, six flat faces numbered from `id`.
pub fn box_faces(lo: P, hi: P, id: usize) -> Vec<Face> {
    let ([x0, y0, z0], [x1, y1, z1]) = (lo, hi);
    vec![
        quad(
            id,
            [0.0, 0.0, -1.0],
            [[x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]],
        ),
        quad(
            id + 1,
            [0.0, 0.0, 1.0],
            [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
        ),
        quad(
            id + 2,
            [-1.0, 0.0, 0.0],
            [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
        ),
        quad(
            id + 3,
            [1.0, 0.0, 0.0],
            [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]],
        ),
        quad(
            id + 4,
            [0.0, -1.0, 0.0],
            [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
        ),
        quad(
            id + 5,
            [0.0, 1.0, 0.0],
            [[x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]],
        ),
    ]
}

/// A 60 x 40 mm plate, 2 mm thick on its -X half and 6 mm thick on its +X half.
pub fn stepped() -> Brep {
    let mut faces = box_faces([-30.0, -20.0, 0.0], [0.0, 20.0, 2.0], 0);
    faces.extend(box_faces([0.0, -20.0, 0.0], [30.0, 20.0, 6.0], 6));
    Brep {
        volume: 30.0 * 40.0 * 2.0 + 30.0 * 40.0 * 6.0,
        faces,
        edges: Vec::new(),
    }
}

pub fn gate_box(m: &Made) -> (P, P) {
    m.plan
        .cuts
        .iter()
        .find(|c| c.rule == "MOLD-GATE")
        .map(|c| c.shape.bounds())
        .expect("a gate cut")
}

pub fn input<'a>(
    b: &'a Brep,
    tris: &'a [[P; 3]],
    limit: Option<f64>,
    cosmetic: &'a [usize],
) -> Input<'a> {
    Input {
        brep: b,
        tris,
        parting: 0.0,
        depth: 1.0,
        wall: 2.0,
        flow_limit: limit,
        cosmetic,
        choice: None,
    }
}

/// The id of the side face of `b` whose points all have coordinate `k` near `x` (the stored
/// plate's sides have a little draft).
pub fn face_at(b: &Brep, k: usize, x: f64) -> usize {
    b.faces
        .iter()
        .find(|f| f.vertices.iter().all(|v| (v[k] - x).abs() < 0.2))
        .map(|f| f.id)
        .expect("face")
}
/// The 60 x 40 mm plate, 2 mm thick on its -X half, with a 6 mm thick block on its +X half that
/// is only 20 mm wide: the flow path from -X is the shorter one, the wall at +X is the thicker.
pub fn narrow_block() -> Brep {
    let mut faces = box_faces([-30.0, -20.0, 0.0], [0.0, 20.0, 2.0], 0);
    faces.extend(box_faces([0.0, -10.0, 0.0], [30.0, 10.0, 6.0], 6));
    Brep {
        volume: 30.0 * 40.0 * 2.0 + 30.0 * 20.0 * 6.0,
        faces,
        edges: Vec::new(),
    }
}

/// Every sprue, runner, well and gate cut of `m` stands inside its block (x and y).
pub fn block_holds_the_feed(m: &Made) {
    let (lo, hi) = (m.plan.block_min, m.plan.block_max);
    let mut seen = 0;
    for c in m.plan.cuts.iter().filter(|c| {
        ["MOLD-SPRUE", "MOLD-RUNNER", "MOLD-COLD-SLUG"].contains(&c.rule.as_str())
            || c.rule.starts_with("MOLD-GATE")
    }) {
        let (a, b) = c.shape.bounds();
        for k in 0..2 {
            assert!(
                a[k] >= lo[k] - 1e-6 && b[k] <= hi[k] + 1e-6,
                "{} {k}: {a:?} {b:?} outside {lo:?} {hi:?}",
                c.rule
            );
        }
        seen += 1;
    }
    assert!(seen >= 3, "only {seen} feed cuts");
}
