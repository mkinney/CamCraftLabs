//! Molded lettering (CamCraftLabs#620, MOLD-TEXT) on the plate of the issue: 60 x 40 x 3 mm
//! with four raised strokes 0.6 mm wide. 0.8 mm high with straight sides gives one MOLD-TEXT
//! note for the whole group and no draft or corner finding on its faces; 0.25 mm high with
//! sides sloped 30 deg gives no MOLD-TEXT note.

use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, cross, len, scale, sub};

const STROKE: f64 = 0.6;
const PLATE: [f64; 3] = [60.0, 40.0, 3.0];
/// The strokes' footprints: x of the left side of each, and the y span of all.
const XS: [f64; 4] = [10.0, 14.0, 18.0, 22.0];
const YS: [f64; 2] = [15.0, 21.0];

/// A flat face of one quad, its four corners counter-clockwise seen from outside.
fn quad(id: usize, q: [V; 4]) -> Face {
    let n = cross(sub(q[1], q[0]), sub(q[2], q[0]));
    Face {
        id,
        kind: "plane".into(),
        area: len(n),
        normal: scale(n, 1.0 / len(n)),
        origin: Some(q[0]),
        axis: None,
        radius: None,
        concave: None,
        vertices: q.to_vec(),
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    }
}

fn edge(a: usize, b: usize, p: V, q: V) -> Edge {
    Edge {
        faces: vec![a, b],
        line: true,
        a: p,
        b: q,
        mid: scale([p[0] + q[0], p[1] + q[1], p[2] + q[2]], 0.5),
    }
}

/// The rectangles of the strokes' footprints on the top: (x0, y0, x1, y1).
fn footprints(slope_deg: f64, height: f64) -> Vec<[f64; 4]> {
    let d = height * slope_deg.to_radians().tan();
    XS.iter()
        .map(|&x| [x, YS[0], x + STROKE + 2.0 * d, YS[1] + 2.0 * d])
        .collect()
}

/// The top face of the plate, around the footprints: a grid of the footprints' sides, with the
/// cells inside a footprint left out.
fn top(id: usize, feet: &[[f64; 4]]) -> Face {
    let z = PLATE[2];
    let mut gx = vec![0.0, PLATE[0]];
    let mut gy = vec![0.0, PLATE[1]];
    for f in feet {
        gx.extend([f[0], f[2]]);
        gy.extend([f[1], f[3]]);
    }
    for g in [&mut gx, &mut gy] {
        g.sort_by(f64::total_cmp);
        g.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    }
    let ny = gy.len();
    let vertices: Vec<V> = gx
        .iter()
        .flat_map(|&x| gy.iter().map(move |&y| [x, y, z]))
        .collect();
    let mut triangles = Vec::new();
    for i in 0..gx.len() - 1 {
        for j in 0..ny - 1 {
            let (cx, cy) = ((gx[i] + gx[i + 1]) / 2.0, (gy[j] + gy[j + 1]) / 2.0);
            if feet
                .iter()
                .any(|f| (f[0]..f[2]).contains(&cx) && (f[1]..f[3]).contains(&cy))
            {
                continue;
            }
            let (a, b, c, d) = (
                i * ny + j,
                (i + 1) * ny + j,
                (i + 1) * ny + j + 1,
                i * ny + j + 1,
            );
            triangles.extend([[a, b, c], [a, c, d]]);
        }
    }
    Face {
        id,
        kind: "plane".into(),
        area: 0.0,
        normal: [0.0, 0.0, 1.0],
        origin: Some([0.0, 0.0, z]),
        axis: None,
        radius: None,
        concave: None,
        vertices,
        triangles,
    }
}

/// The plate with its raised strokes `height` mm high, side walls sloped `slope_deg` from the
/// pull. Faces: 0 bottom, 1 top, 2-5 sides, then each stroke's cap and its four walls.
fn plate(height: f64, slope_deg: f64) -> Brep {
    let [w, l, t] = PLATE;
    let p = |x: f64, y: f64, z: f64| [x, y, z];
    let low = [
        p(0.0, 0.0, 0.0),
        p(w, 0.0, 0.0),
        p(w, l, 0.0),
        p(0.0, l, 0.0),
    ];
    let high = low.map(|v| [v[0], v[1], t]);
    let feet = footprints(slope_deg, height);
    let mut faces = vec![quad(0, [low[0], low[3], low[2], low[1]]), top(1, &feet)];
    let mut edges = Vec::new();
    for k in 0..4 {
        let k1 = (k + 1) % 4;
        let id = 2 + k;
        faces.push(quad(id, [low[k], low[k1], high[k1], high[k]]));
        edges.push(edge(0, id, low[k], low[k1]));
        edges.push(edge(1, id, high[k], high[k1]));
        edges.push(edge(id, 2 + k1, low[k1], high[k1]));
    }
    let d = height * slope_deg.to_radians().tan();
    for f in &feet {
        let base = [
            p(f[0], f[1], t),
            p(f[2], f[1], t),
            p(f[2], f[3], t),
            p(f[0], f[3], t),
        ];
        let (zc, (x0, y0, x1, y1)) = (t + height, (f[0] + d, f[1] + d, f[2] - d, f[3] - d));
        let cap = [p(x0, y0, zc), p(x1, y0, zc), p(x1, y1, zc), p(x0, y1, zc)];
        let c = faces.len();
        faces.push(quad(c, cap));
        for k in 0..4 {
            let k1 = (k + 1) % 4;
            let wall = c + 1 + k;
            faces.push(quad(wall, [base[k], base[k1], cap[k1], cap[k]]));
            edges.push(edge(1, wall, base[k], base[k1]));
            edges.push(edge(c, wall, cap[k], cap[k1]));
            edges.push(edge(wall, c + 1 + k1, base[k1], cap[k1]));
        }
    }
    Brep {
        volume: w * l * t,
        faces,
        edges,
    }
}

/// The faces of the strokes (caps and walls): every face from 6 on.
fn letter_faces(b: &Brep) -> Vec<usize> {
    (6..b.faces.len()).collect()
}

fn check(b: &Brep) -> mold::Check {
    mold::check("plate-with-text", b, &mold::Settings::default()).expect("check")
}

fn listing(c: &mold::Check) -> String {
    c.report
        .findings
        .iter()
        .map(|f| format!("{}: {}", f.rule_id, f.what))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_finder_sees_the_four_strokes_as_one_piece_of_lettering() {
    let b = plate(0.8, 0.0);
    let found = mold::text_find::find(&b);
    assert_eq!(found.len(), 1, "{found:?}");
    let g = &found[0];
    assert_eq!(g.islands.len(), 4);
    assert!(g.raised);
    assert_eq!(g.base, 1);
    assert!((g.height - 0.8).abs() < 1e-6, "{}", g.height);
    assert!((g.stroke - STROKE).abs() < 1e-6, "{}", g.stroke);
    assert!(g.wall_deg.abs() < 1e-6, "{}", g.wall_deg);
    assert_eq!(g.faces(), letter_faces(&b));
}

#[test]
fn tall_lettering_with_straight_sides_is_one_note_that_stands_for_draft_and_corners() {
    let b = plate(0.8, 0.0);
    let c = check(&b);
    let text: Vec<_> = c
        .report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MOLD-TEXT")
        .collect();
    assert_eq!(text.len(), 1, "{}", listing(&c));
    let what = &text[0].what;
    assert!(what.contains("raised lettering of 4 strokes"), "{what}");
    assert!(what.contains("0.80 mm high, over 0.25 mm"), "{what}");
    assert!(what.contains("under 2 x the height"), "{what}");
    assert!(what.contains("side walls 0.0 deg"), "{what}");
    assert!(text[0].why.text.contains("MOLD-DRAFT and MOLD-CORNER"));
    let letters = letter_faces(&b);
    for m in &c.marks {
        if m.rule_id == "MOLD-DRAFT" || m.rule_id == "MOLD-CORNER" {
            assert!(
                !m.faces.iter().any(|f| letters.contains(f)),
                "{} on a letter face: {:?}\n{}",
                m.rule_id,
                m.faces,
                listing(&c)
            );
        }
    }
}

#[test]
fn shallow_lettering_with_sloped_sides_gives_no_note() {
    let b = plate(0.25, 30.0);
    let found = mold::text_find::find(&b);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!((found[0].wall_deg - 30.0).abs() < 1e-6);
    let c = check(&b);
    assert!(
        c.report.findings.iter().all(|f| f.rule_id != "MOLD-TEXT"),
        "{}",
        listing(&c)
    );
}

#[test]
fn a_plate_without_lettering_finds_none() {
    let mut b = plate(0.8, 0.0);
    b.faces.truncate(6);
    b.edges.retain(|e| e.faces.iter().all(|&f| f < 6));
    b.faces[1] = top(1, &[]);
    assert!(mold::text_find::find(&b).is_empty());
}
