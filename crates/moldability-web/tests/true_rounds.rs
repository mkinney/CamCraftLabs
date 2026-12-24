//! The radius of a round next to a tangent edge is its true one (CamCraftLabs#1081), through the
//! browser reader and the whole check: a torus has the radius of its tube from the file, a freeform
//! round is measured from the exact normals. The mesh next to such an edge can read far too large.
//! Provenance: our own test geometry, turned (tests/turned) or pulled (stepgen of
//! machinability-web's tests), and the stored cups.

// The STEP writer of machinability-web's tests; what this file does not use is dead code here.
#[allow(dead_code)]
#[path = "../../machinability-web/tests/stepgen/mod.rs"]
mod stepgen;
mod turned;

use findings::Finding;
use machinability::brep::Brep;
use machinability_web::step;
use mold::{Settings, check};
use stepgen::freeform::{Edge, extruded};
use turned::turned;

fn read(text: &str) -> Brep {
    step::read(text).expect("the solid")
}

fn found(b: &Brep, (process, material): (&str, &str), pull: [f64; 3], rule: &str) -> Vec<Finding> {
    let s = Settings {
        process: process.into(),
        material: material.into(),
        pull,
        ..Settings::default()
    };
    let all = check("part.step", b, &s).expect("check").report.findings;
    all.into_iter().filter(|f| f.rule_id == rule).collect()
}

const UP: [f64; 3] = [0.0, 0.0, 1.0];
const ROTO: (&str, &str) = ("rotational", "hdpe");
const PP: (&str, &str) = ("injection", "pp");
const CASTING: (&str, &str) = ("gravity-permanent", "aluminium-a356");
const RUBBER: (&str, &str) = ("rubber", "rubber");

/// A disc of radius `big`, 30 mm high, with both rims rounded by `r`.
fn disc(big: f64, r: f64) -> String {
    turned(&[
        ([0.0, 0.0], 0.0),
        ([big, 0.0], r),
        ([big, 30.0], r),
        ([0.0, 30.0], 0.0),
    ])
}

/// A cup of radius 30 with a wall of 3 mm: the round at the foot is `r` inside and `r + 3` outside.
fn cup(r: f64) -> String {
    turned(&[
        ([0.0, 0.0], 0.0),
        ([30.0, 0.0], r + 3.0),
        ([30.0, 30.0], 0.0),
        ([27.0, 30.0], 0.0),
        ([27.0, 3.0], r),
        ([0.0, 3.0], 0.0),
    ])
}

/// The text with the side of every face turned: the reader turns the part back.
fn flipped(text: &str) -> String {
    let turn = |l: &str| match (l.strip_suffix(".T.);"), l.strip_suffix(".F.);")) {
        (Some(h), _) if l.contains("ADVANCED_FACE(") => format!("{h}.F.);"),
        (_, Some(h)) if l.contains("ADVANCED_FACE(") => format!("{h}.T.);"),
        _ => l.to_string(),
    };
    text.lines().map(turn).collect::<Vec<_>>().join("\n")
}

#[test]
fn a_torus_carries_the_radius_of_its_tube_and_its_side() {
    for text in [cup(1.5), flipped(&cup(1.5))] {
        let b = read(&text);
        let mut tori: Vec<(f64, Option<bool>)> = (b.faces.iter())
            .filter(|f| f.kind == "torus")
            .map(|f| (f.radius.expect("a radius"), f.concave))
            .collect();
        tori.sort_by(|x, y| x.0.total_cmp(&y.0));
        let want = [(1.5, true), (1.5, true), (4.5, false), (4.5, false)];
        assert_eq!(tori.len(), want.len());
        for ((r, inside), (radius, concave)) in tori.into_iter().zip(want) {
            assert!((r - radius).abs() < 1e-9, "radius {r}, not {radius}");
            assert_eq!(inside, Some(concave), "the round of {radius} mm");
        }
    }
}

/// Discs whose rims the mesh reads as 5 mm or more: ROTO-CORNER (at least 4.76 mm) keeps them, with
/// the true radius. A rim over the limit has no finding.
#[test]
fn a_small_rim_of_a_turned_part_is_a_tight_corner_for_powder() {
    for (big, r) in [
        (40.0, 4.0),
        (40.0, 4.5),
        (50.0, 4.5),
        (59.0, 1.5),
        (100.0, 1.5),
    ] {
        let hits = found(&read(&disc(big, r)), ROTO, UP, "ROTO-CORNER");
        assert!(!hits.is_empty(), "R{big}: the rim of {r} mm is lost");
        let want = format!("{r:.2}");
        let said = hits.iter().any(|f| f.what.contains(&want));
        assert!(said, "R{big} r{r}: {:?}", hits[0].what);
    }
    let hits = found(&read(&disc(50.0, 10.0)), ROTO, UP, "ROTO-CORNER");
    assert!(hits.is_empty(), "{:?}", hits[0].what);
}

/// The inside round at the foot of a cup, a torus: under the limit it is an inside corner of its
/// true radius for a mold and for a casting, over the limit it is none.
#[test]
fn a_small_inside_ring_of_a_cup_is_an_inside_corner() {
    for (process, rule) in [(PP, "MOLD-CORNER"), (CASTING, "CAST-FILLET")] {
        let hits = found(&read(&cup(0.2)), process, UP, rule);
        let said = hits.iter().any(|f| f.what.contains("0.20"));
        assert!(said, "{rule}: the ring of 0.2 mm is lost");
        let hits = found(&read(&cup(4.0)), process, UP, rule);
        let inside: Vec<_> = hits.iter().filter(|f| f.what.contains("inside")).collect();
        assert!(inside.is_empty(), "{rule}: {}", inside[0].what);
    }
}

/// The profile (x, z) through `corners`, each with its radius: a round is the cubic Bezier that
/// CAD writes for a quarter arc, or with `g2` a quintic that starts and ends without a bend. All
/// corners are square.
fn pulled(corners: &[([f64; 2], f64)], g2: bool) -> String {
    let n = corners.len();
    let towards = |a: [f64; 2], b: [f64; 2], t: f64| {
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        [
            a[0] + (b[0] - a[0]) / l * t,
            0.0,
            a[1] + (b[1] - a[1]) / l * t,
        ]
    };
    // The way from the corner to each control point, as a share of the radius.
    let shares: &[f64] = if g2 {
        &[1.0, 0.65, 0.25]
    } else {
        &[1.0, 0.447_715_25]
    };
    let mut edges = Vec::new();
    for (i, &(p, r)) in corners.iter().enumerate() {
        let (before, (after, next)) = (corners[(i + n - 1) % n].0, corners[(i + 1) % n]);
        if r > 0.0 {
            let mut c: Vec<_> = shares.iter().map(|k| towards(p, before, k * r)).collect();
            c.extend(shares.iter().rev().map(|k| towards(p, after, k * r)));
            edges.push(Edge::Curve(c));
        }
        edges.push(Edge::Line(towards(p, after, r), towards(after, p, next)));
    }
    extruded(-15.0, 15.0, &edges)
}

/// An L of 8 mm walls along y, its inside corner rounded by `r`.
fn ell(r: f64, g2: bool) -> String {
    let c = [
        [0.0, 0.0],
        [40.0, 0.0],
        [40.0, 8.0],
        [8.0, 8.0],
        [8.0, 30.0],
        [0.0, 30.0],
    ];
    let corners: Vec<_> = (c.iter().enumerate())
        .map(|(i, p)| (*p, if i == 3 { r } else { 0.0 }))
        .collect();
    pulled(&corners, g2)
}

const ALONG_Y: [f64; 3] = [0.0, 1.0, 0.0];

/// The inside corner of an L casting is a hot spot also when its round is a freeform face. The
/// quintic lies nearer to the corner than an arc of the same ends, so the cut starts at the face
/// itself and not at the mean circle.
#[test]
fn a_freeform_round_is_a_junction_of_a_casting() {
    for (r, g2) in [(1.0, false), (2.5, false), (1.5, true), (4.0, true)] {
        let hits = found(&read(&ell(r, g2)), CASTING, ALONG_Y, "CAST-JUNCTION");
        assert_eq!(hits.len(), 1, "r{r} g2 {g2}");
    }
}

/// The outside corners along the pull of a rubber block (better at least 1.27 mm).
#[test]
fn a_small_freeform_round_of_a_rubber_part_is_found() {
    let block = |r: f64| {
        let c = [[-30.0, 0.0], [30.0, 0.0], [30.0, 20.0], [-30.0, 20.0]];
        pulled(&c.map(|p| (p, r)), false)
    };
    let hits = found(&read(&block(0.4)), RUBBER, ALONG_Y, "RUBBER-CORNER");
    let said = hits.iter().any(|f| f.what.contains("0.4"));
    assert!(said, "the round of 0.4 mm is lost: {}", hits.len());
    let hits = found(&read(&block(2.5)), RUBBER, ALONG_Y, "RUBBER-CORNER");
    assert!(hits.is_empty(), "{:?}", hits[0].what);
}

/// The fluted cup: the walls along it are 5.53 to 5.79 mm with the required draft taken out and the
/// floor is 6.00 mm, by the exact surfaces. The way from a flute to the R4 round at the foot of
/// the inside (up to 7.4 mm) is the corner of the two and no main wall, at any mesh size.
#[test]
fn the_foot_of_the_fluted_cup_is_no_thicker_wall() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/mold/parts/cup.step"
    );
    let text = std::fs::read_to_string(path).expect("the cup");
    for deflection in [None, Some(0.07), Some(0.03)] {
        let b = match deflection {
            None => step::read(&text),
            Some(d) => step::read_within(&text, d),
        };
        let hits = found(&b.expect("the cup"), PP, UP, "MOLD-WALL-VAR");
        assert!(hits.is_empty(), "{deflection:?}: {:?}", hits[0].what);
    }
}

/// A cup whose side wall is 5 mm and whose floor is 3 mm varies by more than the limit, with a
/// round at the foot or without: only the way to the round is left out.
#[test]
fn a_cup_with_a_thicker_side_still_varies() {
    for r in [0.0, 1.5] {
        let text = turned(&[
            ([0.0, 0.0], 0.0),
            ([30.0, 0.0], 0.0),
            ([30.0, 30.0], 0.0),
            ([25.0, 30.0], 0.0),
            ([25.0, 3.0], r),
            ([0.0, 3.0], 0.0),
        ]);
        let hits = found(&read(&text), PP, UP, "MOLD-WALL-VAR");
        assert_eq!(hits.len(), 1, "round {r}");
    }
}
