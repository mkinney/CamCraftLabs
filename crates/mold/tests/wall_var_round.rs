//! MOLD-WALL-VAR (CamCraftLabs#1068): a taper with roundings at its ends still leads up to a main
//! wall, a small flat after a bevel does not make a lip one, and a flat flange is a wall. How wide a
//! land, a wide face and the floor of a notch are (CamCraftLabs#1100).
//! Provenance: our own test geometry, after the ruling on CamCraftLabs#1080 at 1c085261.
#[allow(dead_code)] // The cups are for `wall_var_rim.rs`.
mod rim_parts;

use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, len, sub};
use mold::Settings;
use rim_parts::rimmed_box;

/// The MOLD-WALL-VAR findings of a part: the measured text and all its texts.
fn findings(part: &Brep, material: &str, spacing: f64) -> Vec<(String, String)> {
    let s = Settings {
        material: material.into(),
        spacing,
        ..Settings::default()
    };
    let c = mold::check("part", part, &s).expect("check");
    let found = c.report.findings.iter();
    found
        .filter(|f| f.rule_id == "MOLD-WALL-VAR")
        .map(|f| (f.why.measured.clone().unwrap_or_default(), format!("{f:?}")))
        .collect()
}

fn measured(part: &Brep, material: &str, spacing: f64) -> Vec<String> {
    let found = findings(part, material, spacing);
    found.into_iter().map(|f| f.0).collect()
}

/// A plate 40 mm along Y, flat below at z 0. Each run of (x, z) points is one face of its top and
/// starts where the run before it ends.
fn plate(runs: &[Vec<[f64; 2]>]) -> Brep {
    let (a, b) = (-20.0, 20.0);
    let mut faces: Vec<Face> = Vec::new();
    let mut face = |quads: &[[V; 4]]| {
        let mut f = Face {
            id: faces.len(),
            kind: "plane".into(),
            area: 0.0,
            normal: [0.0, 0.0, 1.0],
            origin: None,
            axis: None,
            radius: None,
            concave: None,
            tolerance: 0.0,
            vertices: Vec::new(),
            triangles: Vec::new(),
        };
        for q in quads {
            let at = f.vertices.len();
            f.vertices.extend(q);
            f.triangles.push([at, at + 1, at + 2]);
            f.triangles.push([at, at + 2, at + 3]);
            f.area += len(cross(sub(q[2], q[0]), sub(q[3], q[1]))) / 2.0;
        }
        faces.push(f);
    };
    // The quads of the top, and of the front and the rear under them.
    let mut front: Vec<[V; 4]> = Vec::new();
    let mut rear: Vec<[V; 4]> = Vec::new();
    for run in runs {
        let mut quads: Vec<[V; 4]> = Vec::new();
        for w in run.windows(2) {
            let ([x0, z0], [x1, z1]) = (w[0], w[1]);
            quads.push([[x0, a, z0], [x1, a, z1], [x1, b, z1], [x0, b, z0]]);
            if x0 < x1 {
                front.push([[x0, a, 0.0], [x1, a, 0.0], [x1, a, z1], [x0, a, z0]]);
                rear.push([[x0, b, 0.0], [x0, b, z0], [x1, b, z1], [x1, b, 0.0]]);
            }
        }
        face(&quads);
    }
    let last = &runs[runs.len() - 1];
    let ([l, lz], [r, rz]) = (runs[0][0], last[last.len() - 1]);
    face(&[[[l, a, 0.0], [l, b, 0.0], [r, b, 0.0], [r, a, 0.0]]]);
    face(&[[[l, a, 0.0], [l, a, lz], [l, b, lz], [l, b, 0.0]]]);
    face(&[[[r, a, 0.0], [r, b, 0.0], [r, b, rz], [r, a, rz]]]);
    face(&front);
    face(&rear);
    Brep {
        volume: 1.0,
        faces,
        edges: Vec::new(),
    }
}

/// A plate whose top has one face between each two points.
fn sharp(top: &[[f64; 2]]) -> Brep {
    let runs: Vec<Vec<[f64; 2]>> = top.windows(2).map(|w| w.to_vec()).collect();
    plate(&runs)
}

/// A plate 3 mm thick that rises over 3 mm to an edge 4.5 mm thick with a flat land 2.4 mm wide.
/// `foot` and `land` are the radii of the roundings at the two ends of the taper (0: sharp).
fn tapered_edge(foot: f64, land: f64) -> Brep {
    let lean = 0.5_f64.atan();
    // A rounding with its middle at (x, z): from the angle `from` (off the Z axis) to `to`.
    let arc = |[x, z]: [f64; 2], r: f64, from: f64, to: f64| -> Vec<[f64; 2]> {
        (0..=12)
            .map(|k| from + (to - from) * f64::from(k) / 12.0)
            .map(|t| [x + r * t.sin(), z + r * t.cos()])
            .collect()
    };
    // From the corner to the ends of its rounding.
    let cut = |r: f64| r * (lean / 2.0).tan();
    let low = arc([5.0 - cut(foot), 3.0 + foot], -foot, 0.0, -lean);
    let high = arc([8.0 + cut(land), 4.5 - land], land, -lean, 0.0);
    let mut runs = vec![vec![[-20.0, 3.0], low[0]]];
    if foot > 0.0 {
        runs.push(low.clone());
    }
    runs.push(vec![low[12], high[0]]);
    if land > 0.0 {
        runs.push(high.clone());
    }
    runs.push(vec![high[12], [high[12][0] + 2.4, 4.5]]);
    plate(&runs)
}

#[test]
fn a_taper_with_rounded_ends_leads_to_a_main_wall() {
    // Main gives 50.0 % (3.00 to 4.50 mm). A rounding between the taper and the land kept the taper
    // from touching the land, and the edge was taken for a ledge.
    for (foot, land) in [(0.0, 0.0), (0.0, 0.75), (0.75, 0.0), (0.75, 0.75)] {
        let part = tapered_edge(foot, land);
        for m in ["pp", "abs"] {
            for spacing in [1.0, 0.5] {
                let found = measured(&part, m, spacing);
                let run = format!("{foot}, {land}, {m} at {spacing}: {found:?}");
                assert_eq!(found.len(), 1, "{run}");
                assert!(found[0].contains("50.0 % (3.00 to 4.50 mm"), "{run}");
            }
        }
    }
}

#[test]
fn a_bevel_and_a_flat_do_not_make_a_lip_a_wall() {
    // A lip 1.5 mm wide and 3 mm high on a plate 2 mm thick, a bevel down to 2.9 mm and a flat
    // after it. The flat is about as thick as the lip: no thinner wall that the lip rises from.
    for flat in [0.2, 0.5, 1.0] {
        let part = sharp(&[
            [-20.0, 2.0],
            [10.0, 2.0],
            [10.0, 3.0],
            [11.5, 3.0],
            [11.8, 2.9],
            [11.8 + flat, 2.9],
        ]);
        for m in ["pp", "abs"] {
            for spacing in [1.0, 0.5, 0.25] {
                let found = measured(&part, m, spacing);
                assert!(found.is_empty(), "{flat}, {m} at {spacing}: {found:?}");
            }
        }
    }
}

#[test]
fn a_land_is_as_wide_as_the_faces_it_goes_on_over() {
    // CamCraftLabs#1100: a land 3 mm wide on a plate 2 mm thick, cut into two faces of one plane, and
    // a land 1.5 mm wide that goes on past a bevel of 6 degrees over a flat 2.9 mm high, 3.5 mm in
    // all. The width of one face alone is under the nominal wall, and the thick end was taken for a
    // ledge.
    let cut = [
        [-20.0, 2.0],
        [10.0, 2.0],
        [10.0, 3.0],
        [11.5, 3.0],
        [13.0, 3.0],
    ];
    let bevel = [&cut[..4], &[[12.5, 2.9], [13.5, 2.9]]].concat();
    // The same land and bevel with no flat, 1.9 mm in all: still a ledge.
    let short = [&cut[..3], &[[11.4, 3.0], [11.9, 2.95]]].concat();
    for m in ["pp", "abs"] {
        for spacing in [1.0, 0.5, 0.25] {
            for (top, want) in [(&cut[..], "(2.00 to 3.00 mm"), (&bevel, "(2.00 to 3.01 mm")] {
                let found = measured(&sharp(top), m, spacing);
                assert_eq!(found.len(), 1, "{m} at {spacing}: {found:?}");
                assert!(found[0].contains(want), "{m} at {spacing}: {found:?}");
            }
            let found = measured(&sharp(&short), m, spacing);
            assert!(found.is_empty(), "short, {m} at {spacing}: {found:?}");
        }
    }
}

/// A stored part of the machinability tests.
fn stored(name: &str) -> Brep {
    let dir = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/machinability/parts"
    );
    let text = std::fs::read_to_string(format!("{dir}/{name}.brep.json")).expect("the part reads");
    Brep::from_json(&text).expect("the part parses")
}

#[test]
fn a_small_hole_does_not_make_a_wide_face_narrow() {
    // CamCraftLabs#1100: a block 40 x 40 x 30 mm with a hole 4 mm across and 24 deep. A chord from a
    // side of its top to the hole is under the 30 mm of the nominal wall; the top beside the hole was
    // taken for a ledge, which left so few wall measures that the 6 mm under the hole passed the 5 %
    // share: 40.2 % (6.00 to 18.07 mm).
    let block = stored("deep_hole");
    for m in ["pp", "abs"] {
        for spacing in [2.0, 1.0, 0.5] {
            let found = measured(&block, m, spacing);
            assert!(found.is_empty(), "{m} at {spacing}: {found:?}");
        }
    }
}

#[test]
fn the_floor_of_a_notch_is_a_wall() {
    // CamCraftLabs#1100: a block with two notches in its sides whose floors are 8 mm thick and 8 mm
    // wide. The part ends past the open side of a floor, as past a rim, but goes on past the other
    // three.
    let block = stored("three_setups");
    for m in ["pp", "abs"] {
        for spacing in [2.0, 1.0, 0.5] {
            let found = measured(&block, m, spacing);
            assert_eq!(found.len(), 1, "{m} at {spacing}: {found:?}");
            let want = "(8.00 to 22.00 mm";
            assert!(found[0].contains(want), "{m} at {spacing}: {found:?}");
        }
    }
}

#[test]
fn a_flat_thin_flange_is_a_wall() {
    // A box with walls and a floor of 3 mm and a flange 1 mm thick and 2.5 mm wide: narrower than
    // the wall, but 2.5 times as wide as it is thick. Main gives 66.7 %. The same flange at the end
    // of a plate, stepped and tapered down to.
    let parts = [
        ("box", rimmed_box(30.0, 15.0, 3.0, 3.0, 2.5, 1.0)),
        (
            "step",
            sharp(&[[-20.0, 3.0], [5.0, 3.0], [5.0, 1.0], [7.5, 1.0]]),
        ),
        (
            "taper",
            sharp(&[[-20.0, 3.0], [5.0, 3.0], [7.0, 1.0], [9.5, 1.0]]),
        ),
    ];
    for (name, part) in &parts {
        for m in ["pp", "abs"] {
            for spacing in [1.0, 0.5, 0.25] {
                let found = measured(part, m, spacing);
                let run = format!("{name}, {m} at {spacing}: {found:?}");
                assert_eq!(found.len(), 1, "{run}");
                assert!(found[0].contains("66.7 % (1.00 to 3.00 mm"), "{run}");
            }
        }
    }
    // A rim as wide as the flange, but at most 1.5 times as wide as it is high, is still a rim.
    let rim = rimmed_box(30.0, 15.0, 3.0, 3.0, 2.5, 1.8);
    for spacing in [1.0, 0.5] {
        let found = measured(&rim, "pp", spacing);
        assert!(found.is_empty(), "{spacing}: {found:?}");
    }
}

#[test]
fn the_finding_says_that_the_end_behind_a_taper_has_no_least_area() {
    // The thick edge has 2.4 % of the wall area, under the 5 % of the text, and is reported.
    let part = sharp(&[[-60.0, 2.0], [5.0, 2.0], [6.0, 3.0], [7.6, 3.0]]);
    let found = findings(&part, "pp", 1.0);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].0.contains("2.00 to 3.00 mm"), "{found:?}");
    let want =
        "under 5 % of the wall area (our own choice), except the end of a wall behind a taper.";
    assert!(found[0].1.contains(want), "{found:?}");
}
