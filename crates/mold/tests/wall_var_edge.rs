//! Provenance: our own regression for the review of CamCraftLabs#1035: a thick edge behind a taper
//! is a main wall, a length through a solid part beside a thin wall is not; and for
//! CamCraftLabs#1053: a very narrow thick edge behind a taper is a main wall at any sample
//! spacing.
use machinability::brep::{Brep, Face};
use machinability::geom::{V, cross, len, sub};
use mold::Settings;

/// A plate from `a` to `b` along Y, flat below at z 0, whose top goes through the (x, z) points.
/// Two points with the same x make a step.
fn plate(top: &[[f64; 2]], (a, b): (f64, f64)) -> Brep {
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
    let (l, r) = (top[0], top[top.len() - 1]);
    face(&[[
        [l[0], a, 0.0],
        [l[0], b, 0.0],
        [r[0], b, 0.0],
        [r[0], a, 0.0],
    ]]);
    for w in top.windows(2) {
        let (p, q) = (w[0], w[1]);
        face(&[[
            [p[0], a, p[1]],
            [q[0], a, q[1]],
            [q[0], b, q[1]],
            [p[0], b, p[1]],
        ]]);
    }
    face(&[[
        [l[0], a, 0.0],
        [l[0], a, l[1]],
        [l[0], b, l[1]],
        [l[0], b, 0.0],
    ]]);
    face(&[[
        [r[0], a, 0.0],
        [r[0], b, 0.0],
        [r[0], b, r[1]],
        [r[0], a, r[1]],
    ]]);
    let runs = || top.windows(2).filter(|w| w[0][0] < w[1][0]);
    let front: Vec<[V; 4]> = runs()
        .map(|w| (w[0], w[1]))
        .map(|(p, q)| {
            [
                [p[0], a, 0.0],
                [q[0], a, 0.0],
                [q[0], a, q[1]],
                [p[0], a, p[1]],
            ]
        })
        .collect();
    let rear: Vec<[V; 4]> = runs()
        .map(|w| (w[0], w[1]))
        .map(|(p, q)| {
            [
                [p[0], b, 0.0],
                [p[0], b, p[1]],
                [q[0], b, q[1]],
                [q[0], b, 0.0],
            ]
        })
        .collect();
    face(&front);
    face(&rear);
    Brep {
        volume: 1.0,
        faces,
        edges: Vec::new(),
    }
}

/// The measured texts of the MOLD-WALL-VAR findings of a plate 40 mm along Y.
fn findings(top: &[[f64; 2]], material: &str, spacing: f64) -> Vec<String> {
    measured(&plate(top, (-20.0, 20.0)), material, spacing)
}

fn measured(part: &Brep, material: &str, spacing: f64) -> Vec<String> {
    let s = Settings {
        material: material.into(),
        spacing,
        ..Settings::default()
    };
    let c = mold::check("part", part, &s).expect("check");
    let found = c.report.findings.iter();
    found
        .filter(|f| f.rule_id == "MOLD-WALL-VAR")
        .map(|f| f.why.measured.clone().unwrap_or_default())
        .collect()
}

#[test]
fn a_thick_edge_behind_a_taper_is_a_main_wall() {
    // 5 mm that tapers up to an edge 8 mm thick and 4 mm wide. The end face keeps the ball in the
    // edge below 90 % of 8 mm; under the taper beside it the ball is 7.75 mm.
    let top = [[-15.0, 5.0], [5.0, 5.0], [14.3, 8.0], [18.3, 8.0]];
    for m in ["pp", "abs"] {
        for spacing in [1.0, 0.5, 0.25] {
            let found = findings(&top, m, spacing);
            assert_eq!(found.len(), 1, "{m} at {spacing}: {found:?}");
            assert!(found[0].contains("5.00 to 8.00 mm"), "{m}: {found:?}");
        }
    }
}

#[test]
fn a_thin_wall_beside_a_lip_does_not_make_its_height_a_wall() {
    // An L: a plate 5 mm thick with a lip 5 mm wide and 9 mm high at its end. Every wall is 5 mm;
    // 9 mm is the height of the lip. The ball fills the plate beside it, but not the 9 mm.
    let top = [[-20.0, 5.0], [10.0, 5.0], [10.0, 9.0], [15.0, 9.0]];
    for m in ["pp", "abs"] {
        for spacing in [1.0, 0.5] {
            let found = findings(&top, m, spacing);
            assert!(found.is_empty(), "{m} at {spacing}: {found:?}");
        }
    }
}

#[test]
fn a_part_about_as_wide_as_it_is_thick_varies_wherever_it_is() {
    // The ball fills the thick end only under the middle of the width, where less than 2 % of the
    // samples are (reviews of CamCraftLabs#1035 at b4ee6b2c): a step from 2 to 2.8 mm in a strip
    // 3 mm wide, and a taper from 5 to 7 mm in a strip 7 mm wide.
    let step = [[-20.0, 2.0], [5.0, 2.0], [5.0, 2.8], [20.0, 2.8]];
    let taper = [[-20.0, 5.0], [5.0, 5.0], [11.4, 7.0], [15.4, 7.0]];
    for (top, wide) in [(step, 3.0), (taper, 7.0)] {
        for m in ["pp", "abs"] {
            for spacing in [1.0, 0.5, 0.25] {
                for y in [0.0, 0.25, 0.5, 0.75] {
                    let found = measured(&plate(&top, (y, y + wide)), m, spacing);
                    assert_eq!(found.len(), 1, "{wide}, {m} at {spacing}, y {y}: {found:?}");
                }
            }
        }
    }
}

#[test]
fn a_thick_bar_near_a_lip_does_not_make_its_height_a_wall() {
    // A lip 2 mm wide and 3 mm high, 1 mm beside a bar 4 mm thick. With 1 mm samples the ball
    // under the bar, 1.9 mm away, passed for one beside the lip (review of CamCraftLabs#1035 at
    // b6a9fa32); its own radius is 1.5 mm.
    let top = [
        [-12.0, 2.0],
        [0.0, 2.0],
        [0.0, 4.0],
        [4.0, 4.0],
        [4.0, 2.0],
        [5.0, 2.0],
        [5.0, 3.0],
        [7.0, 3.0],
    ];
    for m in ["pp", "abs"] {
        for spacing in [1.0, 0.5, 0.25] {
            let found = findings(&top, m, spacing);
            assert!(found.is_empty(), "{m} at {spacing}: {found:?}");
        }
    }
}

#[test]
fn a_very_narrow_thick_edge_behind_a_taper_is_a_main_wall_at_any_spacing() {
    // The example of CamCraftLabs#1053: 2 mm rising to 3.2 mm at 3.1:1, with an edge 0.96 mm
    // wide -- at most half as wide as it is thick, and the largest ball inside is 91 to 97 % of
    // the edge thickness. The earlier rule found it at 1.0 mm spacing but lost most of it at
    // 0.5 and 0.25 mm; the same answer comes back at every spacing, and at any offset along Y.
    let top = [[0.0, 2.0], [8.0, 2.0], [11.72, 3.2], [12.68, 3.2]];
    for m in ["pp", "abs"] {
        for spacing in [1.0, 0.5, 0.25] {
            let found = findings(&top, m, spacing);
            assert_eq!(
                found,
                vec!["variation 60.0 % (2.00 to 3.20 mm, nominal wall 2.00 mm)".to_string()],
                "{m} at {spacing}: {found:?}"
            );
        }
    }
    // The same edge on a 3 mm strip at offsets along Y: the sample grid moves with the plate,
    // and the nominal wall (the median of the wall measures) shifts with it.
    for m in ["pp", "abs"] {
        for spacing in [1.0, 0.5, 0.25] {
            for y in [0.0, 0.25, 0.5, 0.75] {
                let found = measured(&plate(&top, (y, y + 3.0)), m, spacing);
                assert_eq!(found.len(), 1, "{m} at {spacing}, y {y}: {found:?}");
                assert!(
                    found[0].contains("2.00 to 3.20 mm"),
                    "{m} at y {y}: {found:?}"
                );
            }
        }
    }
}

#[test]
fn a_foot_on_a_lip_does_not_make_its_height_a_wall() {
    // A plate 2 mm thick with a lip 2 mm wide and 3 mm high, and a thin foot on the outside of
    // the lip. The ball that fills 3 mm has a radius of 1.35 mm: at the foot its centre is past
    // the far skin, in free air, where it meets nothing (reviews of CamCraftLabs#1063). The
    // foot itself may count as a wall where it has enough samples; the height never does.
    for (wide, foot) in [(2.0, [0.4, 0.4]), (2.0, [0.8, 0.4]), (1.6, [0.4, 0.8])] {
        let top = [
            [-10.0, 2.0],
            [0.0, 2.0],
            [0.0, 3.0],
            [wide, 3.0],
            [wide, foot[1]],
            [wide + foot[0], foot[1]],
        ];
        for m in ["pp", "abs"] {
            for spacing in [1.0, 0.5, 0.25] {
                let found = measured(&plate(&top, (-10.0, 10.0)), m, spacing);
                assert!(
                    found.iter().all(|f| !f.contains("to 3.00 mm")),
                    "{wide}, {foot:?}, {m} at {spacing}: {found:?}"
                );
            }
        }
    }
}

#[test]
fn a_gate_at_an_edge_of_the_thinner_wall_is_named() {
    // Near an edge the ball of the field does not measure the wall, the mesh does: the advice
    // to fill from thick to thin must stay there (reviews of CamCraftLabs#1063).
    let top = [[-15.0, 5.0], [5.0, 5.0], [14.3, 8.0], [18.3, 8.0]];
    let part = plate(&top, (-20.0, 20.0));
    let named = |gate: V, spacing: f64| {
        let s = Settings {
            material: "pp".into(),
            spacing,
            gates: vec![gate],
            ..Settings::default()
        };
        let c = mold::check("part", &part, &s).expect("check");
        let mut found = c.report.findings.iter();
        let f = found.find(|f| f.rule_id == "MOLD-WALL-VAR").expect("found");
        f.why.text.contains("thinner wall (5.00 mm)")
    };
    for spacing in [1.0, 0.5] {
        for x in [-15.0, -14.7, -5.0] {
            for y in [-20.0, -19.7, 0.0] {
                for z in [0.0, 5.0] {
                    assert!(named([x, y, z], spacing), "{x}, {y}, {z} at {spacing}");
                }
            }
        }
        assert!(!named([17.0, 0.0, 8.0], spacing), "thick edge at {spacing}");
    }
}

#[test]
fn edges_at_most_half_as_wide_as_they_are_thick_are_main_walls() {
    // The class of CamCraftLabs#1053: edges at 0.3, 0.5 and 0.6 times their thickness behind
    // the same 3.1:1 taper. The audit of the issue found every one of them on `main`; the
    // narrow ones were lost at #1035 at wide sample spacings.
    for width in [0.96, 1.6, 1.92] {
        let top = [[0.0, 2.0], [8.0, 2.0], [11.72, 3.2], [11.72 + width, 3.2]];
        for m in ["pp", "abs"] {
            for spacing in [1.0, 0.5, 0.25] {
                let found = findings(&top, m, spacing);
                assert_eq!(found.len(), 1, "w {width}, {m} at {spacing}: {found:?}");
                assert!(found[0].contains("2.00 to 3.20 mm"), "w {width}: {found:?}");
            }
        }
    }
}

#[test]
fn the_width_of_a_low_rim_is_not_a_main_wall() {
    // A plate 2 mm thick whose end rises by 0.2 or 0.35 mm over a short width. The end face of the
    // plate holds a ball as wide as the rim, but below the rim, with the whole plate behind it
    // (reviews of CamCraftLabs#1063). The plate varies by 10 or 17.5 %, never down to the width.
    // A width close to the 2 mm must not join the region of the plate either.
    let near = [(1.85, 0.2), (1.9, 0.2), (2.4, 0.2)];
    for (wide, high) in [(1.6, 0.2), (1.2, 0.2), (1.6, 0.35)]
        .into_iter()
        .chain(near)
    {
        let top = [
            [0.0, 2.0],
            [15.0, 2.0],
            [15.0, 2.0 + high],
            [15.0 + wide, 2.0 + high],
        ];
        for long in [6.0, 20.0, 40.0] {
            for m in ["pp", "abs"] {
                for spacing in [1.0, 0.5, 0.25] {
                    let found = measured(&plate(&top, (-long / 2.0, long / 2.0)), m, spacing);
                    let width = format!("({wide:.2} to");
                    assert!(
                        found.iter().all(|f| !f.contains(&width)),
                        "{wide} x {high}, {long} long, {m} at {spacing}: {found:?}"
                    );
                    if high < 0.3 {
                        assert!(
                            found.is_empty(),
                            "{wide}, {long}, {m}, {spacing}: {found:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn a_step_on_a_low_rim_does_not_make_its_width_a_wall() {
    // The ball starts at the small step on the rim, where the part is narrow, and slides down
    // into the plate, where it touches no second skin (reviews of CamCraftLabs#1063).
    for (from, wide, steps) in [
        (6.0, 1.2, [[0.0, 0.3], [0.3, 0.4]]),
        (6.0, 0.9, [[0.0, 0.1], [0.18, 0.4]]),
        (15.0, 1.2, [[0.0, 0.1], [0.24, 0.4]]),
    ] {
        let mut top = vec![[0.0, 2.0], [from, 2.0]];
        for (k, [x, h]) in steps.into_iter().enumerate() {
            top.push([from + x, 2.0 + h]);
            top.push([from + steps.get(k + 1).map_or(wide, |s| s[0]), 2.0 + h]);
        }
        for m in ["pp", "abs"] {
            for spacing in [1.0, 0.5, 0.25] {
                let found = measured(&plate(&top, (-5.0, 5.0)), m, spacing);
                assert!(
                    found.iter().all(|f| !f.contains(&format!("({wide:.2} to"))),
                    "{wide} at {from}, {m} at {spacing}: {found:?}"
                );
            }
        }
    }
}

#[test]
fn the_width_of_a_low_rib_is_not_a_main_wall() {
    // The two sides of a low rib carry its width back to each other. Close to the 2 mm of the
    // plate it joined the region of the plate; at 0.25 mm the sides of a rib 0.6 mm high had
    // enough samples to be a region (reviews of CamCraftLabs#1063).
    let near = [(1.85, 0.2, 10.0), (1.9, 0.2, 10.0), (2.4, 0.2, 10.0)];
    let high = [(1.1, 0.6, 5.0), (0.9, 0.6, 10.0), (1.3, 0.6, 10.0)];
    for (wide, h, side) in near.into_iter().chain(high) {
        let (l, r) = (side, side + wide);
        let top = [
            [0.0, 2.0],
            [l, 2.0],
            [l, 2.0 + h],
            [r, 2.0 + h],
            [r, 2.0],
            [r + side, 2.0],
        ];
        // At wider samples a rib 0.6 mm high may still count, as before CamCraftLabs#1053.
        let spacings: &[f64] = if h > 0.2 { &[0.25] } else { &[1.0, 0.5, 0.25] };
        for m in ["pp", "abs"] {
            for &spacing in spacings {
                let found = measured(&plate(&top, (-10.0, 10.0)), m, spacing);
                assert!(
                    found.iter().all(|f| !f.contains(&format!("({wide:.2} to"))),
                    "{wide} x {h}, {m} at {spacing}: {found:?}"
                );
                // 2.0 to 2.2 mm is 10 %, below both limits.
                assert!(h > 0.2 || found.is_empty(), "{wide}, {m}: {found:?}");
            }
        }
    }
}
