//! B-spline faces (CamCraftLabs#258): STEP parts whose faces are `B_SPLINE_SURFACE_WITH_KNOTS`,
//! plain and rational, are read, meshed and scored, and a face that cannot be meshed, or a
//! surface kind the reader does not take, is named by its kind (not "other"). The parts are
//! written by tests/stepgen, so their exact volume and areas are known.

// This file uses some of the stepgen writer but not the freeform reproductions or the B-spline
// curve helpers, which are dead code here (CamCraftLabs#1081).
#[allow(dead_code)]
mod stepgen;

use machinability::{Settings, analyze};
use std::f64::consts::PI;
use stepgen::quarter::rational_quarter_cylinder;
use stepgen::{bspline_pyramid, saddle_block};

/// Corner heights of the saddle: z0 + z2 differs from z1 + z3, so the patch is twisted (not a
/// plane); the mean height is 10, so the block's volume is 12000.
const TOP: [f64; 4] = [8.0, 12.0, 8.0, 12.0];

/// Height of the saddle patch over (x, y).
fn saddle_z(x: f64, y: f64) -> f64 {
    let (u, v) = (x / 40.0, y / 30.0);
    (1.0 - u) * (1.0 - v) * TOP[0]
        + u * (1.0 - v) * TOP[1]
        + u * v * TOP[2]
        + (1.0 - u) * v * TOP[3]
}

/// Area of the saddle patch over 40 x 30, by a fine midpoint sum.
fn saddle_area() -> f64 {
    let n = 400;
    let (mut a, h) = (0.0, 1.0 / n as f64);
    for i in 0..n {
        for j in 0..n {
            let (u, v) = ((i as f64 + 0.5) * h, (j as f64 + 0.5) * h);
            let zu = (1.0 - v) * (TOP[1] - TOP[0]) + v * (TOP[2] - TOP[3]);
            let zv = (1.0 - u) * (TOP[3] - TOP[0]) + u * (TOP[2] - TOP[1]);
            // |(40, 0, zu) x (0, 30, zv)|
            let c = [-30.0 * zu, -40.0 * zv, 1200.0];
            a += (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt() * h * h;
        }
    }
    a
}

#[test]
fn a_part_with_a_bspline_face_is_read_and_scored() {
    let text = saddle_block(TOP, 0.0);
    assert!(text.contains("B_SPLINE_SURFACE_WITH_KNOTS('',1,1,"));
    let b = machinability_web::step::read(&text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(b.faces.len(), 6);
    // The mesh volume: within the 0.1 mm deflection over the 1200 mm2 top.
    assert!(
        (b.volume - 12000.0).abs() < 0.1 * 1200.0,
        "volume {}",
        b.volume
    );
    // The B-spline face keeps the kind the OpenCascade reader gives it ("other"), so the
    // analysis and the stored reader output agree.
    let top = &b.faces[0];
    assert_eq!(top.kind, "other");
    let want = saddle_area();
    assert!(
        (top.area - want).abs() < 2e-3 * want,
        "saddle area {} vs {want}",
        top.area
    );
    assert!(top.normal[2] > 0.9, "the saddle faces up: {:?}", top.normal);
    // The mesh follows the twist within the 0.1 mm deflection: every triangle's centre is that
    // close to the patch (its edges are straight, so only interior points can do this).
    assert!(top.triangles.len() > 2, "{} triangles", top.triangles.len());
    for t in &top.triangles {
        let c: Vec<f64> = (0..3)
            .map(|k| t.iter().map(|&i| top.vertices[i][k]).sum::<f64>() / 3.0)
            .collect();
        let off = (c[2] - saddle_z(c[0], c[1])).abs();
        assert!(off <= 0.1, "triangle centre {c:?} is {off} from the patch");
    }
    let a = analyze("saddle", &b, &Settings::default()).expect("analysis");
    assert!(a.score > 0.0 && a.score <= 100.0, "score {}", a.score);
    assert!(!a.verdict.is_empty());
}

/// The reader before #258 already read this part (a review of PR #284 found it passes on main):
/// it pins behaviour that must stay, not the change. The rational pyramid below pins the change.
#[test]
fn a_part_with_a_rational_bspline_face_is_read_and_scored() {
    let text = rational_quarter_cylinder();
    assert!(text.contains("RATIONAL_B_SPLINE_SURFACE"));
    let b = machinability_web::step::read(&text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(b.faces.len(), 5);
    // The volume comes from the mesh (arcs as chords within 0.1 mm), as for every part.
    let vol = 500.0 * PI;
    assert!((b.volume - vol).abs() < 0.02 * vol, "volume {}", b.volume);
    let round = &b.faces[0];
    assert_eq!(round.kind, "other");
    assert!(
        (round.area - 100.0 * PI).abs() < 2e-3 * 100.0 * PI,
        "round face area {}",
        round.area
    );
    // Every mesh point of the round face is within the 0.1 mm deflection of the cylinder of
    // radius 10 (boundary points on the chords of the arc edges, the others on the surface).
    for v in &round.vertices {
        let d = (v[0] * v[0] + v[2] * v[2]).sqrt();
        assert!((d - 10.0).abs() <= 0.1, "point {v:?} at radius {d}");
    }
    // The outward normal of the round face points away from the axis (into +x and +z).
    assert!(
        round.normal[0] > 0.0 && round.normal[2] > 0.0,
        "{:?}",
        round.normal
    );
    let a = analyze("quarter", &b, &Settings::default()).expect("analysis");
    assert!(a.score > 0.0 && a.score <= 100.0, "score {}", a.score);
}

#[test]
fn three_sided_bspline_faces_with_a_pole_are_read() {
    // Before #258 this part failed with "face 0 (other): a boundary point is not on its
    // surface": the nearest-point search does not converge at the apex, where the surface's
    // u derivative is zero.
    check_pyramid(&bspline_pyramid(None));
}

#[test]
fn three_sided_rational_bspline_faces_with_a_pole_are_read() {
    // The same pyramid with RATIONAL_B_SPLINE_SURFACE sides (weights not all 1). The rational
    // quarter cylinder above is read by the reader before #258 as well; this part is not: it
    // failed there as the plain pyramid did. So this pins the change for rational faces.
    let text = bspline_pyramid(Some([[1.0, 2.5], [0.5, 1.5]]));
    assert!(
        text.contains("RATIONAL_B_SPLINE_SURFACE(((1.0"),
        "weights written"
    );
    check_pyramid(&text);
}

/// Reads the pyramid of `stepgen::bspline_pyramid` and checks its volume, sides and score.
fn check_pyramid(text: &str) {
    let b = machinability_web::step::read(text).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(b.faces.len(), 5);
    assert!(
        (b.volume - 16000.0).abs() < 0.01 * 16000.0,
        "volume {}",
        b.volume
    );
    // Each side is a flat triangle: base 40, slant height sqrt(20^2 + 30^2).
    let side = 20.0 * (20.0f64 * 20.0 + 30.0 * 30.0).sqrt();
    for f in &b.faces[..4] {
        assert_eq!(f.kind, "other");
        assert!((f.area - side).abs() < 2e-3 * side, "side area {}", f.area);
        assert!(f.normal[2] > 0.0, "the sides face up: {:?}", f.normal);
    }
    let a = analyze("pyramid", &b, &Settings::default()).expect("analysis");
    assert!(a.score > 0.0 && a.score <= 100.0, "score {}", a.score);
}

#[test]
fn a_bspline_face_that_cannot_be_meshed_is_named_by_its_kind() {
    // The top vertices sit 3 mm above the patch: the boundary is not on its surface.
    let e = machinability_web::step::read(&saddle_block(TOP, 3.0)).expect_err("a broken face");
    assert!(e.starts_with("face 0 (B-spline surface): "), "{e}");
    assert!(!e.contains("(other)"), "{e}");
}

#[test]
fn a_surface_kind_that_is_not_read_yet_is_named() {
    // The saddle's surface entity becomes an offset of the bottom plane.
    let text = saddle_block(TOP, 0.0);
    let id_of = |what: &str| {
        text.lines()
            .find(|l| l.contains(what))
            .and_then(|l| l.split('=').next())
            .map(|s| s.to_string())
            .expect(what)
    };
    let (bs, plane) = (id_of("=B_SPLINE_SURFACE_WITH_KNOTS("), id_of("=PLANE("));
    let text: String = text
        .lines()
        .map(|l| {
            if l.starts_with(&format!("{bs}=")) {
                format!("{bs}=OFFSET_SURFACE('',{plane},10.0,.F.);")
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let e = machinability_web::step::read(&text).expect_err("an offset surface");
    assert!(
        e.starts_with("face 0: offset surface (OFFSET_SURFACE) is not supported yet"),
        "{e}"
    );
}

#[test]
fn every_unread_surface_kind_has_a_name_in_words() {
    for (entity, words) in machinability_web::surfaces::UNREAD_SURFACES {
        assert!(
            entity.ends_with("SURFACE") || entity.ends_with("REPLICA"),
            "{entity}"
        );
        assert!(!words.is_empty() && words != "other", "{entity}");
    }
}
