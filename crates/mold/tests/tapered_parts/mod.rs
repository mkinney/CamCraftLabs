//! Turned parts and plates whose wall goes from one thickness to another over a taper
//! (CamCraftLabs#1170): discs, tubes and plates.
//! Provenance: our own test geometry; the sizes of the parts are those of the issue.
use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, dot, len, sub};

/// The number of sides of the polygon of a round face.
const K: usize = 96;

/// A face of convex polygons, each wound to look out of the part. A flat face whose triangles turn
/// from its normal is a mistake of the test: the check finds no wall in a part inside out.
fn face(id: usize, kind: &str, normal: V, polygons: &[Vec<V>]) -> Face {
    let mut f = Face {
        id,
        kind: kind.into(),
        area: 0.0,
        normal,
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        vertices: Vec::new(),
        triangles: Vec::new(),
    };
    for q in polygons {
        let at = f.vertices.len();
        f.vertices.extend(q);
        for k in 2..q.len() {
            f.triangles.push([at, at + k - 1, at + k]);
            let n = cross(sub(q[k - 1], q[0]), sub(q[k], q[0]));
            let flat = len(normal) > 0.5;
            assert!(
                !flat || dot(n, normal) > 0.0,
                "face {id} turns from its normal"
            );
            f.area += len(n) / 2.0;
        }
    }
    f
}

fn part(faces: Vec<Face>) -> Brep {
    Brep {
        volume: 1.0,
        faces,
        edges: Vec::new(),
    }
}

/// The part that the closed outline of (radius, height) points makes round the Z axis; the outline
/// runs counterclockwise with the radius to the right, one face for each of its lines.
pub fn turned(outline: &[[f64; 2]]) -> Brep {
    let mut faces = Vec::new();
    for (k, &[r0, z0]) in outline.iter().enumerate() {
        let [r1, z1] = outline[(k + 1) % outline.len()];
        if r0 == 0.0 && r1 == 0.0 {
            continue;
        }
        let at = |r: f64, z: f64, i: usize| {
            let a = (i % K) as f64 * std::f64::consts::TAU / K as f64;
            [r * a.cos(), r * a.sin(), z]
        };
        let polygons: Vec<Vec<V>> = (0..K)
            .map(|i| {
                let mut q = vec![at(r0, z0, i)];
                if r0 > 0.0 {
                    q.push(at(r0, z0, i + 1));
                }
                if r1 > 0.0 {
                    q.push(at(r1, z1, i + 1));
                }
                q.push(at(r1, z1, i));
                q
            })
            .collect();
        let flat = z0 == z1;
        let kind = match (flat, r0 == r1) {
            (true, _) => "plane",
            (false, true) => "cylinder",
            (false, false) => "cone",
        };
        let up = if flat { (r0 - r1).signum() } else { 0.0 };
        let mut f = face(faces.len(), kind, [0.0, 0.0, up], &polygons);
        if !flat {
            f.origin = Some([0.0, 0.0, z0]);
            f.axis = Some([0.0, 0.0, 1.0]);
            f.radius = (r0 == r1).then_some(r0);
            f.concave = Some(z1 < z0);
        }
        faces.push(f);
    }
    part(faces)
}

/// A solid disc of radius `out`, flat below: `thick` up to the radius `middle`, then a cone of
/// `taper` mm along for each mm of height down to `thin`.
pub fn disc([out, middle]: [f64; 2], [thick, thin]: [f64; 2], taper: f64) -> Brep {
    let foot = middle + taper * (thick - thin);
    turned(&[
        [0.0, 0.0],
        [out, 0.0],
        [out, thin],
        [foot, thin],
        [middle, thick],
        [0.0, thick],
    ])
}

/// A round tube of inside radius `inside`: `thick` for `low` mm of its height, then a cone outside,
/// then `thin` for `high` mm.
pub fn tube(inside: f64, [thick, thin]: [f64; 2], taper: f64, [low, high]: [f64; 2]) -> Brep {
    let foot = low + taper * (thick - thin);
    turned(&[
        [inside, 0.0],
        [inside + thick, 0.0],
        [inside + thick, low],
        [inside + thin, foot],
        [inside + thin, foot + high],
        [inside, foot + high],
    ])
}

/// A plate `x` by `y`, flat below: `thick`, then a ramp of `taper` mm along for each mm of height
/// with its middle at `ramp`, then `thin`.
pub fn plate([x, y]: [f64; 2], [thick, thin]: [f64; 2], taper: f64, ramp: f64) -> Brep {
    let half = taper * (thick - thin) / 2.0;
    let (top, foot) = (ramp - half, ramp + half);
    let outline = [
        [0.0, 0.0],
        [x, 0.0],
        [x, thin],
        [foot, thin],
        [top, thick],
        [0.0, thick],
    ];
    let mut faces = Vec::new();
    for (k, &[x0, z0]) in outline.iter().enumerate() {
        let [x1, z1] = outline[(k + 1) % outline.len()];
        let l = (x1 - x0).hypot(z1 - z0);
        let normal = [(z1 - z0) / l, 0.0, (x0 - x1) / l];
        let q = vec![[x0, 0.0, z0], [x0, y, z0], [x1, y, z1], [x1, 0.0, z1]];
        faces.push(face(faces.len(), "plane", normal, &[q]));
    }
    // The two sides, in one convex piece for each of the thick half, the ramp and the thin half.
    let pieces = [
        [[0.0, thick], [top, thick]],
        [[top, thick], [foot, thin]],
        [[foot, thin], [x, thin]],
    ];
    for (y, up) in [(0.0, -1.0), (y, 1.0)] {
        let quads: Vec<Vec<V>> = pieces
            .iter()
            .map(|&[[a, za], [b, zb]]| {
                let mut q = vec![[a, y, 0.0], [b, y, 0.0], [b, y, zb], [a, y, za]];
                if up > 0.0 {
                    q.reverse();
                }
                q
            })
            .collect();
        faces.push(face(faces.len(), "plane", [0.0, up, 0.0], &quads));
    }
    part(faces)
}
