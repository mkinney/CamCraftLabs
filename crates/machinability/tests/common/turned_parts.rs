//! Parts for the turned-pocket tests (CamCraftLabs#1253): a plate with a turned pocket or slot,
//! and a disc with a flat and a slot, as B-rep facts with a mesh. All sizes in mm; every part
//! stands on z = 0. Provenance: our own geometry.
#![allow(dead_code)]

use machinability::brep::{Brep, Edge, Face};
use machinability::geom::V;

type P = [f64; 2];

/// A face from triangles given as coordinate triples: the vertices deduplicated in order, the
/// triangles as indices into them, the degenerate ones dropped, and the area summed.
fn face_from_tris(id: usize, normal: V, tris: Vec<[V; 3]>) -> Face {
    let mut vertices: Vec<V> = Vec::new();
    let mut triangles: Vec<[usize; 3]> = Vec::new();
    let mut area = 0.0;
    let at = |vs: &mut Vec<V>, v: V| -> usize {
        match vs.iter().position(|w| {
            (w[0] - v[0]).abs() < 1e-9 && (w[1] - v[1]).abs() < 1e-9 && (w[2] - v[2]).abs() < 1e-9
        }) {
            Some(i) => i,
            None => {
                vs.push(v);
                vs.len() - 1
            }
        }
    };
    for t in tris {
        let cross = [
            (t[1][1] - t[0][1]) * (t[2][2] - t[0][2]) - (t[1][2] - t[0][2]) * (t[2][1] - t[0][1]),
            (t[1][2] - t[0][2]) * (t[2][0] - t[0][0]) - (t[1][0] - t[0][0]) * (t[2][2] - t[0][2]),
            (t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[1][1] - t[0][1]) * (t[2][0] - t[0][0]),
        ];
        let twice_area = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
        if twice_area > 1e-9 {
            area += twice_area / 2.0;
            triangles.push([
                at(&mut vertices, t[0]),
                at(&mut vertices, t[1]),
                at(&mut vertices, t[2]),
            ]);
        }
    }
    Face {
        tolerance: 0.0,
        id,
        kind: "plane".to_string(),
        area,
        normal,
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        vertices,
        triangles,
    }
}

/// An edge between two faces, from `a` to `b`.
fn edge(faces: [usize; 2], a: V, b: V) -> Edge {
    Edge {
        faces: faces.to_vec(),
        line: true,
        a,
        b,
        mid: [
            (a[0] + b[0]) / 2.0,
            (a[1] + b[1]) / 2.0,
            (a[2] + b[2]) / 2.0,
        ],
        normals: None,
    }
}

/// The corners of a rectangle `long` by `wide` about the origin, its long side along X, turned
/// `turn` degrees counterclockwise.
fn rect_corners(long: f64, wide: f64, turn: f64) -> Vec<P> {
    let (s, c) = turn.to_radians().sin_cos();
    let (h, w) = (long / 2.0, wide / 2.0);
    [[-h, -w], [h, -w], [h, w], [-h, w]]
        .map(|p| [c * p[0] - s * p[1], s * p[0] + c * p[1]])
        .to_vec()
}

/// A plate 60 x 60 x `thick` with a pocket `long` x `wide` in the top, `deep` deep, turned `turn`
/// degrees (0 to 45) in the plate. Only the pocket turns; the plate lies along the axes of the
/// file.
pub fn plate_with_pocket(turn: f64, long: f64, wide: f64, deep: f64, thick: f64) -> Brep {
    let (high, floor) = (thick, thick - deep);
    let up = |p: P, z: f64| [p[0], p[1], z];
    let outer: Vec<P> = vec![[-30.0, -30.0], [30.0, -30.0], [30.0, 30.0], [-30.0, 30.0]];
    let hole = rect_corners(long, wide, turn);

    // The top: a ring of triangles between the plate square and the turned pocket rectangle.
    let oc: Vec<V> = outer
        .iter()
        .map(|p| up(*p, high))
        .chain([up(outer[0], high)])
        .collect();
    let ic: Vec<V> = hole
        .iter()
        .map(|p| up(*p, high))
        .chain([up(hole[0], high)])
        .collect();
    let mut top: Vec<[V; 3]> = Vec::new();
    for k in 1..oc.len() {
        top.push([oc[k - 1], oc[k], ic[k - 1]]);
        top.push([oc[k], ic[k], ic[k - 1]]);
    }

    // The pocket walls: one quad per side of the turned rectangle, the normal into the pocket.
    let mut wall_tris: Vec<Vec<[V; 3]>> = Vec::new();
    let mut wall_normals: Vec<V> = Vec::new();
    for k in 0..4 {
        let a = up(hole[k], floor);
        let b = up(hole[(k + 1) % 4], floor);
        let at = up(hole[k], high);
        let ab = up(hole[(k + 1) % 4], high);
        wall_tris.push(vec![[b, a, at], [b, at, ab]]);
        let (dx, dy) = (
            hole[(k + 1) % 4][0] - hole[k][0],
            hole[(k + 1) % 4][1] - hole[k][1],
        );
        let l = (dx * dx + dy * dy).sqrt();
        wall_normals.push([-dy / l, dx / l, 0.0]);
    }

    // The floor of the pocket, and the plate around it.
    let floor_face = face_from_tris(
        6,
        [0.0, 0.0, 1.0],
        vec![
            [up(hole[0], floor), up(hole[1], floor), up(hole[2], floor)],
            [up(hole[0], floor), up(hole[2], floor), up(hole[3], floor)],
        ],
    );
    let bottom = face_from_tris(
        0,
        [0.0, 0.0, -1.0],
        vec![
            [up(outer[0], 0.0), up(outer[2], 0.0), up(outer[1], 0.0)],
            [up(outer[0], 0.0), up(outer[3], 0.0), up(outer[2], 0.0)],
        ],
    );
    let mut sides: Vec<Face> = Vec::new();
    for k in 0..4 {
        let (a, b) = (outer[k], outer[(k + 1) % 4]);
        let tris = vec![
            [up(a, 0.0), up(b, 0.0), up(b, high)],
            [up(a, 0.0), up(b, high), up(a, high)],
        ];
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = (dx * dx + dy * dy).sqrt();
        sides.push(face_from_tris(7 + k, [dy / l, -dx / l, 0.0], tris));
    }

    let mut faces: Vec<Face> = vec![bottom, face_from_tris(1, [0.0, 0.0, 1.0], top)];
    for (k, tris) in wall_tris.iter().enumerate() {
        faces.push(face_from_tris(2 + k, wall_normals[k], tris.clone()));
    }
    faces.push(floor_face);
    faces.extend(sides);
    let mut edges: Vec<Edge> = Vec::new();
    for k in 0..4 {
        // the floor against each wall, and each wall against the next
        edges.push(edge(
            [6, 2 + k],
            up(hole[k], floor),
            up(hole[(k + 1) % 4], floor),
        ));
        edges.push(edge(
            [2 + k, 2 + (k + 1) % 4],
            up(hole[(k + 1) % 4], floor),
            up(hole[(k + 1) % 4], high),
        ));
    }
    Brep {
        volume: 60.0 * 60.0 * thick - long * wide * deep,
        faces,
        edges,
    }
}

/// Points on the circle of radius `r` from `from` to `to` degrees counterclockwise, the ends
/// exact and each step at most 7.5 degrees.
fn arc(r: f64, from: f64, to: f64) -> Vec<P> {
    let n = ((to - from) / 7.5).ceil().max(1.0) as usize;
    (0..=n)
        .map(|i| {
            let t = (from + (to - from) * i as f64 / n as f64).to_radians();
            [r * t.cos(), r * t.sin()]
        })
        .collect()
}

/// The part of the closed polygon where `n . p >= c`: a half-plane clip, the polygon convex.
fn clip(poly: &[P], n: P, c: f64) -> Vec<P> {
    let side = |p: P| n[0] * p[0] + n[1] * p[1] - c;
    let mut out: Vec<P> = Vec::new();
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (sa, sb) = (side(a), side(b));
        if sa >= 0.0 {
            out.push(a);
        }
        if (sa > 0.0 && sb < 0.0) || (sa < 0.0 && sb > 0.0) {
            let t = sa / (sa - sb);
            out.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]);
        }
    }
    out
}

/// A disc 80 across and 20 high with one flat taking 14 degrees off the rim, the flat lying at
/// `flat_deg` on the rim, and a slot 30 x 3 x 14 along X in the top, 14 deep. The slot lies along
/// the axes of the file at every flat angle; only the flat turns.
pub fn disc_with_flat_and_slot(flat_deg: f64) -> Brep {
    let (r, h) = (40.0, 20.0);
    let (hx, hy, deep) = (15.0, 1.5, 14.0);
    let floor = h - deep;
    let up = |p: P, z: f64| [p[0], p[1], z];
    // The rim from flat_deg + 7 to flat_deg + 353; the chord between the ends is the flat.
    let outline = arc(r, flat_deg + 7.0, flat_deg + 353.0);
    let n = outline.len();

    // The bottom: the outline, clockwise from above so the normal points down.
    let mut bottom: Vec<[V; 3]> = Vec::new();
    for i in 1..n - 2 {
        bottom.push([
            up(outline[0], 0.0),
            up(outline[i + 1], 0.0),
            up(outline[i], 0.0),
        ]);
    }

    // The rim: one cylindrical face, a quad per step of the arc, the normal out of the disc.
    let mut rim: Vec<[V; 3]> = Vec::new();
    for i in 0..n - 1 {
        let (a, b) = (up(outline[i], 0.0), up(outline[i + 1], 0.0));
        let (at, ab) = (up(outline[i], h), up(outline[i + 1], h));
        rim.push([a, b, ab]);
        rim.push([a, ab, at]);
    }

    // The flat: the chord between the ends of the arc, the normal out along the flat's angle.
    let (end, start) = (up(outline[n - 1], 0.0), up(outline[0], 0.0));
    let (end_h, start_h) = (up(outline[n - 1], h), up(outline[0], h));
    let (s, c) = flat_deg.to_radians().sin_cos();

    // The top: the outline less the slot, in four convex bands (north, south, east, west).
    let bands = [
        clip(&outline, [0.0, 1.0], hy),
        clip(&outline, [0.0, -1.0], hy),
        clip(
            &clip(&clip(&outline, [1.0, 0.0], hx), [0.0, 1.0], -hy),
            [0.0, -1.0],
            -hy,
        ),
        clip(
            &clip(&clip(&outline, [-1.0, 0.0], hx), [0.0, 1.0], -hy),
            [0.0, -1.0],
            -hy,
        ),
    ];
    let mut top: Vec<[V; 3]> = Vec::new();
    for band in bands {
        for i in 1..band.len() - 1 {
            top.push([up(band[0], h), up(band[i], h), up(band[i + 1], h)]);
        }
    }

    // The slot: four walls (north, south, east, west) and the floor, the normals into the slot.
    let walls = [
        (
            [
                up([-hx, hy], floor),
                up([hx, hy], floor),
                up([hx, hy], h),
                up([-hx, hy], h),
            ],
            [0.0, -1.0, 0.0],
        ),
        (
            [
                up([hx, -hy], floor),
                up([-hx, -hy], floor),
                up([-hx, -hy], h),
                up([hx, -hy], h),
            ],
            [0.0, 1.0, 0.0],
        ),
        (
            [
                up([hx, hy], floor),
                up([hx, -hy], floor),
                up([hx, -hy], h),
                up([hx, hy], h),
            ],
            [-1.0, 0.0, 0.0],
        ),
        (
            [
                up([-hx, -hy], floor),
                up([-hx, hy], floor),
                up([-hx, hy], h),
                up([-hx, -hy], h),
            ],
            [1.0, 0.0, 0.0],
        ),
    ];

    let mut faces: Vec<Face> = vec![
        face_from_tris(0, [0.0, 0.0, -1.0], bottom),
        rim_face(1, r, rim),
        face_from_tris(
            2,
            [c, s, 0.0],
            vec![[end, start, start_h], [end, start_h, end_h]],
        ),
        face_from_tris(3, [0.0, 0.0, 1.0], top),
    ];
    for (k, (q, normal)) in walls.iter().enumerate() {
        faces.push(face_from_tris(
            4 + k,
            *normal,
            vec![[q[0], q[1], q[2]], [q[0], q[2], q[3]]],
        ));
    }
    faces.push(face_from_tris(
        8,
        [0.0, 0.0, 1.0],
        vec![
            [
                up([-hx, -hy], floor),
                up([hx, -hy], floor),
                up([hx, hy], floor),
            ],
            [
                up([-hx, -hy], floor),
                up([hx, hy], floor),
                up([-hx, hy], floor),
            ],
        ],
    ));

    // The edges of the slot: the floor against each wall, and each wall against the next.
    let floor_edge = |a: P, b: P, wall: usize| edge([8, wall], up(a, floor), up(b, floor));
    let corner_edge = |p: P, a: usize, b: usize| edge([a, b], up(p, floor), up(p, h));
    let edges = vec![
        floor_edge([-hx, hy], [hx, hy], 4),
        floor_edge([hx, -hy], [-hx, -hy], 5),
        floor_edge([hx, hy], [hx, -hy], 6),
        floor_edge([-hx, -hy], [-hx, hy], 7),
        corner_edge([hx, hy], 4, 6),
        corner_edge([hx, -hy], 6, 5),
        corner_edge([-hx, -hy], 5, 7),
        corner_edge([-hx, hy], 7, 4),
    ];
    Brep {
        volume: std::f64::consts::PI * r * r * h - 30.0 * 3.0 * 14.0,
        faces,
        edges,
    }
}

/// The rim of the disc: one cylindrical face of radius `r` about the Z axis.
fn rim_face(id: usize, r: f64, tris: Vec<[V; 3]>) -> Face {
    let mut f = face_from_tris(id, [1.0, 0.0, 0.0], tris);
    f.kind = "cylinder".to_string();
    f.origin = Some([0.0, 0.0, 0.0]);
    f.axis = Some([0.0, 0.0, 1.0]);
    f.radius = Some(r);
    f.concave = Some(false);
    f
}
