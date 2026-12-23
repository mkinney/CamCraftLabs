//! Provenance: our own regression for the review of CamCraftLabs#1035: a thick edge behind a taper
//! is a main wall, a length through a solid part beside a thin wall is not.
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
fn a_small_tapered_edge_is_a_wall_at_every_spacing() {
    // CamCraftLabs#1068: a plate 0.5 mm thick with a tapered edge 0.75 mm thick. The land of the
    // edge is too small for the 5 % share and the ball never quite fills the ray across the taper,
    // so the region is kept by the pair of its skins and the taper behind it, at every spacing.
    let top = [[0.0, 0.5], [2.0, 0.5], [2.775, 0.75], [3.0, 0.75]];
    let want = "variation 50.0 % (0.50 to 0.75 mm, nominal wall 0.50 mm)".to_string();
    for m in ["pp", "abs", "pa66-gf"] {
        for spacing in [2.0, 1.0, 0.5, 0.25] {
            let found = measured(&plate(&top, (-20.0 / 3.0, 20.0 / 3.0)), m, spacing);
            assert_eq!(found, vec![want.clone()], "{m} at {spacing}");
        }
    }
}

#[test]
fn a_taper_far_away_does_not_make_a_lip_a_wall() {
    // A plate 2 mm thick with a lip 1.8 mm wide and 3 mm high at one end, and a small taper up to
    // 2.2 mm 30 mm away at the other (review of CamCraftLabs#1080 at 1a49ec17). The taper's rays
    // meet the bottom at about 3 mm too, but it leads no wall up to the lip: 3 mm is the height of
    // the lip, as with the 2.01 mm peak, and the plate gives nothing.
    for peak in [2.2, 2.01] {
        let top = [
            [-20.0, 2.0],
            [-19.75, peak],
            [-19.75, 2.0],
            [10.0, 2.0],
            [10.0, 3.0],
            [11.8, 3.0],
        ];
        for m in ["pp", "abs"] {
            for spacing in [1.0, 0.5, 0.25] {
                let found = findings(&top, m, spacing);
                assert!(found.is_empty(), "{peak}, {m} at {spacing}: {found:?}");
            }
        }
    }
}

#[test]
fn a_bevel_that_slopes_away_from_a_lip_does_not_make_it_a_wall() {
    // A plate 2 mm thick with a lip 1.5 mm wide and 3 mm high, and a bevel on the outside of the
    // lip down to 2.9 mm (review of CamCraftLabs#1080 at fd60e8eb). The bevel leans and meets the
    // bottom at about 3 mm, but it slopes away from the lip to the end of the part: it does not
    // join the lip to the plate under it, so 3 mm is still the height of the lip, as on main.
    let top = [
        [-20.0, 2.0],
        [10.0, 2.0],
        [10.0, 3.0],
        [11.5, 3.0],
        [11.8, 2.9],
    ];
    // A short flat after the bevel is a narrow end of the part, not the thinner wall that a taper
    // rises from (the same review at 1c085261).
    let flat = [&top[..], &[[12.0, 2.9]]].concat();
    for m in ["pp", "abs"] {
        for spacing in [1.0, 0.5, 0.25] {
            for top in [&top[..], &flat] {
                let found = findings(top, m, spacing);
                assert!(found.is_empty(), "{m} at {spacing}: {found:?}");
            }
        }
    }
}

#[test]
fn a_steep_tapered_edge_is_a_wall() {
    // A plate 5 mm thick that rises at 45 degrees to an edge 6 mm thick and 4 mm wide: narrower
    // than the nominal wall, and the taper's rays meet the bottom too far off opposite to be a
    // wall measure. Main reports 20.0 % (5.00 to 6.00 mm) for pp; the first rim rule took the edge
    // for a ledge (review of CamCraftLabs#1080).
    let top = [[-20.0, 5.0], [5.0, 5.0], [6.0, 6.0], [10.0, 6.0]];
    let want = "variation 20.0 % (5.00 to 6.00 mm, nominal wall 5.00 mm)".to_string();
    // The same wall with the taper cut into two faces of one plane, with a taper of two slopes, and
    // with the plate and the land each cut in two (the same review at 1c085261).
    let slope = |x: f64, z: f64| [[-20.0, 5.0], [5.0, 5.0], [x, z], [6.0, 6.0], [10.0, 6.0]];
    let (cut, kinked) = (slope(5.5, 5.5), slope(5.5, 5.4));
    let halves = [
        [-20.0, 5.0],
        [2.0, 5.0],
        [5.0, 5.0],
        [6.0, 6.0],
        [8.0, 6.0],
        [10.0, 6.0],
    ];
    for spacing in [1.0, 0.5, 0.25] {
        for top in [&top[..], &cut, &kinked, &halves] {
            let found = findings(top, "pp", spacing);
            assert_eq!(found, vec![want.clone()], "{top:?} at {spacing}");
        }
    }
}

#[test]
fn a_gentle_taper_to_a_narrow_edge_keeps_the_edge() {
    // A plate 2 mm thick that rises at 11 degrees to an edge 2.4 mm thick and 1 mm wide. The taper
    // is nearly parallel to the bottom, so it does not lean, and the edge was taken for a ledge;
    // main reports 20.0 %. A gentle bevel on the outside of a lip still makes it no wall.
    let top = [[-20.0, 2.0], [10.0, 2.0], [12.0, 2.4], [13.0, 2.4]];
    let want = "variation 20.0 % (2.00 to 2.40 mm, nominal wall 2.00 mm)".to_string();
    let lip = [
        [-20.0, 2.0],
        [10.0, 2.0],
        [10.0, 3.0],
        [11.2, 3.0],
        [11.8, 2.9],
    ];
    for spacing in [1.0, 0.5, 0.25] {
        let found = findings(&top, "pp", spacing);
        assert_eq!(found, vec![want.clone()], "{spacing}");
        let found = findings(&lip, "pp", spacing);
        assert!(found.is_empty(), "lip at {spacing}: {found:?}");
    }
}

#[test]
fn a_pad_with_sloped_sides_is_no_main_wall() {
    // A plate 2 mm thick with a pad 3 mm thick in its middle whose sides slope: a ridge 40 mm
    // along Y, and a square pad 5 x 5 mm on top, 8 x 8 mm at its foot. The pad is under the 5 %
    // share and is the end of no wall; main gives nothing (review of CamCraftLabs#1080 at
    // fd60e8eb).
    let ridge = [
        [-40.0, 2.0],
        [0.0, 2.0],
        [1.5, 3.0],
        [4.0, 3.0],
        [5.5, 2.0],
        [40.0, 2.0],
    ];
    for m in ["pp", "abs"] {
        for spacing in [1.0, 0.5, 0.25] {
            let found = findings(&ridge, m, spacing);
            assert!(found.is_empty(), "ridge, {m} at {spacing}: {found:?}");
        }
        for spacing in [2.0, 1.0, 0.5] {
            let found = measured(&square_pad(), m, spacing);
            assert!(found.is_empty(), "pad, {m} at {spacing}: {found:?}");
        }
    }
}

/// A plate 60 x 60 x 2 mm with a pad 3 mm thick in its middle, 5 x 5 mm on top and 8 x 8 mm at its
/// foot: a frustum with four sloped sides.
fn square_pad() -> Brep {
    let (h, a, b, z) = (30.0, 4.0, 2.5, 2.0);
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
    // Bottom, seen from below.
    face(&[[[-h, -h, 0.0], [-h, h, 0.0], [h, h, 0.0], [h, -h, 0.0]]]);
    // The top of the plate round the pad's foot, four quads.
    face(&[
        [[-h, -h, z], [h, -h, z], [h, -a, z], [-h, -a, z]],
        [[-h, a, z], [h, a, z], [h, h, z], [-h, h, z]],
        [[-h, -a, z], [-a, -a, z], [-a, a, z], [-h, a, z]],
        [[a, -a, z], [h, -a, z], [h, a, z], [a, a, z]],
    ]);
    // The pad's top and its four sloped sides.
    let t = z + 1.0;
    face(&[[[-b, -b, t], [b, -b, t], [b, b, t], [-b, b, t]]]);
    face(&[[[-a, -a, z], [a, -a, z], [b, -b, t], [-b, -b, t]]]);
    face(&[[[a, -a, z], [a, a, z], [b, b, t], [b, -b, t]]]);
    face(&[[[a, a, z], [-a, a, z], [-b, b, t], [b, b, t]]]);
    face(&[[[-a, a, z], [-a, -a, z], [-b, -b, t], [-b, b, t]]]);
    // The four sides of the plate.
    face(&[[[-h, -h, 0.0], [h, -h, 0.0], [h, -h, z], [-h, -h, z]]]);
    face(&[[[h, -h, 0.0], [h, h, 0.0], [h, h, z], [h, -h, z]]]);
    face(&[[[h, h, 0.0], [-h, h, 0.0], [-h, h, z], [h, h, z]]]);
    face(&[[[-h, h, 0.0], [-h, -h, 0.0], [-h, -h, z], [-h, h, z]]]);
    Brep {
        volume: 1.0,
        faces,
        edges: Vec::new(),
    }
}

#[test]
fn a_narrow_edge_in_several_groups_is_a_wall_at_every_spacing() {
    // CamCraftLabs#1068: a plate 0.7 mm thick with an edge 1.05 mm thick; at 0.25 mm the edge
    // falls into groups each under the 5 % share. The nominal is the median of the wall measures
    // whose skins face each other nearly parallel, so the taper transition does not pull it off
    // the 0.7 mm the part is built of (it measured 0.74 mm at 1 mm samples on main).
    let top = [[0.0, 0.7], [2.8, 0.7], [3.885, 1.05], [4.2, 1.05]];
    let want = "variation 50.0 % (0.70 to 1.05 mm, nominal wall 0.70 mm)".to_string();
    for m in ["pp", "abs", "pa66-gf"] {
        for spacing in [1.0, 0.5, 0.25] {
            let found = findings(&top, m, spacing);
            assert_eq!(found, vec![want.clone()], "{m} at {spacing}");
        }
    }
}
