//! Molded lettering (CamCraftLabs#620, MOLD-TEXT) on the plate of the issue: 60 x 40 x 3 mm
//! with four raised strokes 0.6 mm wide. 0.8 mm high with straight sides gives one MOLD-TEXT
//! note for the whole group and no draft or corner finding on its faces; 0.25 mm high with
//! sides sloped 30 deg gives no MOLD-TEXT note.

use findings::Severity;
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
        tolerance: 0.0,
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
        normals: None,
    }
}

/// Strokes on the plate's top: the x of each one's left side, the width and length of its cap
/// (raised) or floor (sunk), its height (below 0: sunk) and its side walls' slope from the pull.
struct Strokes<'a> {
    xs: &'a [f64],
    width: f64,
    length: f64,
    height: f64,
    slope_deg: f64,
}

impl Strokes<'_> {
    /// How far a wall leans out over its height.
    fn lean(&self) -> f64 {
        self.height.abs() * self.slope_deg.to_radians().tan()
    }

    /// The rectangles of the footprints on the top: (x0, y0, x1, y1).
    fn footprints(&self) -> Vec<[f64; 4]> {
        let d = self.lean();
        self.xs
            .iter()
            .map(|&x| {
                [
                    x,
                    YS[0],
                    x + self.width + 2.0 * d,
                    YS[0] + self.length + 2.0 * d,
                ]
            })
            .collect()
    }
}

/// The lettering of the issue: four strokes 0.6 mm wide and 6 mm long.
fn letters(height: f64, slope_deg: f64) -> Strokes<'static> {
    Strokes {
        xs: &XS,
        width: STROKE,
        length: YS[1] - YS[0],
        height,
        slope_deg,
    }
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
        tolerance: 0.0,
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

/// The plate with the lettering of the issue, `height` mm high (below 0: sunk), side walls
/// sloped `slope_deg` from the pull.
fn plate(height: f64, slope_deg: f64) -> Brep {
    plate_with(&letters(height, slope_deg))
}

/// The plate with strokes. Faces: 0 bottom, 1 top, 2-5 sides, then each stroke's cap (or
/// floor) and its four walls.
fn plate_with(s: &Strokes) -> Brep {
    let [w, l, t] = PLATE;
    let p = |x: f64, y: f64, z: f64| [x, y, z];
    let low = [
        p(0.0, 0.0, 0.0),
        p(w, 0.0, 0.0),
        p(w, l, 0.0),
        p(0.0, l, 0.0),
    ];
    let high = low.map(|v| [v[0], v[1], t]);
    let feet = s.footprints();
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
    let d = s.lean();
    for f in &feet {
        let base = [
            p(f[0], f[1], t),
            p(f[2], f[1], t),
            p(f[2], f[3], t),
            p(f[0], f[3], t),
        ];
        let (zc, (x0, y0, x1, y1)) = (t + s.height, (f[0] + d, f[1] + d, f[2] - d, f[3] - d));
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
    // The straight walls have no draft and the strokes' feet are sharp inside corners: the note
    // stands for both and keeps their severity.
    let why = &text[0].why.text;
    // Two MOLD-DRAFT: the walls that face out (cavity) and in (core) are judged apart.
    assert!(
        why.contains("2 MOLD-DRAFT and 1 MOLD-CORNER finding(s)"),
        "{why}"
    );
    assert!(why.contains("worst costly"), "{why}");
    // The score is the one without MOLD-TEXT.
    assert_eq!(c.rating.text, check(&without_text(&b)).rating.text);
    assert_eq!(text[0].severity, Severity::Costly);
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

/// The same part with the lettering hidden from the finder (its caps not flat faces), as the
/// check would see it without MOLD-TEXT.
fn without_text(b: &Brep) -> Brep {
    let mut b = b.clone();
    let caps: Vec<usize> = (6..b.faces.len()).step_by(5).collect();
    for c in caps {
        b.faces[c].kind = "other".into();
    }
    assert!(mold::text_find::find(&b).is_empty());
    b
}

fn worst(c: &mold::Check) -> Option<Severity> {
    c.report.findings.iter().map(|f| f.severity).min()
}

#[test]
fn small_pads_without_draft_keep_their_severity_and_score() {
    // Four pads 2.4 x 6 mm, 1.5 mm high, straight sides: within the finder's levels, so they
    // are one group, but their draft and corner findings must not get milder for it.
    let pads = Strokes {
        xs: &[10.0, 16.0, 22.0, 28.0],
        width: 2.4,
        length: 6.0,
        height: 1.5,
        slope_deg: 0.0,
    };
    let b = plate_with(&pads);
    assert_eq!(mold::text_find::find(&b).len(), 1);
    let with = check(&b);
    let off = check(&without_text(&b));
    assert!(
        off.report
            .findings
            .iter()
            .any(|f| f.rule_id == "MOLD-DRAFT"),
        "{}",
        listing(&off)
    );
    assert_eq!(worst(&with), worst(&off), "{}", listing(&with));
    assert_eq!(with.rating.text, off.rating.text, "{}", listing(&with));
    let text: Vec<_> = with
        .report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MOLD-TEXT")
        .collect();
    assert_eq!(text.len(), 1, "{}", listing(&with));
    assert_eq!(text[0].severity, Severity::Costly);
}

#[test]
fn sunk_lettering_with_straight_sides_is_one_note() {
    let b = plate(-0.8, 0.0);
    let found = mold::text_find::find(&b);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(!found[0].raised);
    let c = check(&b);
    let text: Vec<_> = c
        .report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MOLD-TEXT")
        .collect();
    assert_eq!(text.len(), 1, "{}", listing(&c));
    assert!(
        text[0].what.contains("sunk lettering of 4 strokes"),
        "{}",
        text[0].what
    );
    assert_eq!(worst(&c), worst(&check(&without_text(&b))));
}

#[test]
fn a_single_stroke_is_not_lettering() {
    let one = Strokes {
        xs: &[10.0],
        ..letters(0.8, 0.0)
    };
    let b = plate_with(&one);
    assert!(mold::text_find::find(&b).is_empty());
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
