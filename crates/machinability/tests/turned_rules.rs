//! A finding that lies exactly on a bound of its rule keeps its place when the part is turned
//! about the vertical axis of its setup (CamCraftLabs#1255): the two corner radii of the
//! snap-root parts, exactly at the reach of one cluster, stay two findings at every turn, and
//! the shelf of a hexagon plate under its pocket keeps its MACH-THIN-WALL at every turn.
//! Provenance: our own geometry over the stored B-reps of `data/mold/test-parts` and a plate
//! built here, against the crate's own analysis.

mod common;
#[path = "common/shapes.rs"]
mod shapes;

use common::data;
use machinability::brep::Brep;
use machinability::geom::V;
use machinability::settings::{six_axes, top_only};
use machinability::{Analysis, Settings, analyze, reader};
use shapes::{P, Shape, closed, down, pocket, walls};

/// The point or direction `v` turned `deg` degrees about the Z axis of the file.
fn about_z(v: V, deg: f64) -> V {
    let (c, s) = (deg.to_radians().cos(), deg.to_radians().sin());
    [c * v[0] - s * v[1], s * v[0] + c * v[1], v[2]]
}

/// The part turned `deg` degrees about the Z axis of the file: every point, normal and axis of
/// the B-rep turned with it.
fn turn(b: &Brep, deg: f64) -> Brep {
    let point = |v: V| about_z(v, deg);
    let mut out = b.clone();
    for face in &mut out.faces {
        face.vertices = face.vertices.iter().map(|v| point(*v)).collect();
        face.normal = point(face.normal);
        face.origin = face.origin.map(point);
        face.axis = face.axis.map(point);
    }
    for e in &mut out.edges {
        (e.a, e.b, e.mid) = (point(e.a), point(e.b), point(e.mid));
        e.normals = e.normals.map(|ns| [point(ns[0]), point(ns[1])]);
    }
    out
}

/// The findings of one rule as a sorted list of severity and text: the rule, its grade and its
/// measured words, without the order the checks produced them in.
fn findings(a: &Analysis, rule: &str) -> Vec<(u8, String)> {
    let mut out: Vec<(u8, String)> = a
        .report
        .findings
        .iter()
        .filter(|f| f.rule_id == rule)
        .map(|f| (f.severity as u8, f.what.clone()))
        .collect();
    out.sort();
    out
}

fn rated(b: &Brep, directions: &[V]) -> Analysis {
    let s = Settings {
        directions: directions.to_vec(),
        ..Settings::default()
    };
    analyze("part", b, &s).expect("analyze")
}

/// The two inside corner radii of each snap-root part lie exactly at the reach of one cluster of
/// the other (3.0 mm apart at r 0.5): they are two findings of each rule at every turn, as they
/// are straight. Before the fix a turn of 17 or 62 degrees merged one pair into one finding.
#[test]
fn the_snap_root_corner_radii_keep_their_place_at_every_turn() {
    for name in ["snap_root_ok", "snap_root_sink", "snap_root_thick"] {
        let path = data(&format!("../mold/test-parts/{name}.brep.json"));
        let b = reader::load(&path).expect("load");
        let up = &top_only();
        let base = rated(&b, up);
        for rule in ["MACH-DEEP-RADIUS", "MACH-SMALL-RADIUS"] {
            let want = findings(&base, rule);
            assert_eq!(want.len(), 2, "{name}: {rule}: {want:?}");
            for deg in [17.0, 30.0, 45.0, 62.0] {
                let got = findings(&rated(&turn(&b, deg), up), rule);
                assert_eq!(got, want, "{name}: {rule} at {deg} deg");
            }
        }
    }
}

/// The outline of a regular hexagon `wide` across its corners, a corner at 30, 90, ... degrees.
fn hex(wide: f64) -> Vec<P> {
    (0..6)
        .map(|k| {
            let (s, c) = (30.0 + 60.0 * k as f64).to_radians().sin_cos();
            [wide / 2.0 * c, wide / 2.0 * s]
        })
        .collect()
}

/// A plate 20 thick with the hexagon `outline` round the origin, a pocket 14 deep in the top (the
/// outline times 0.6) and a foot 5 high under it (the outline times 0.15): the shelf of the plate
/// over the foot is 6.00 mm thick under the pocket and 86.6 mm wide, exactly on the bound of the
/// tall-wall ratio at the median probe of its face.
fn hex_plate() -> Brep {
    let outline = hex(100.0);
    let times = |k: f64| -> Vec<P> { outline.iter().map(|p| p.map(|x| k * x)).collect() };
    let below = [0.0, 0.0, -1.0];
    let foot = times(0.15);
    let mut s = Shape::default();
    s.plane(below, vec![down(&foot, 0.0)]);
    walls(&mut s, &outline, &outline, 5.0, 25.0);
    walls(&mut s, &foot, &foot, 0.0, 5.0);
    let (o, i) = (closed(&outline), closed(&foot));
    let ring = (1..o.len()).map(|k| down(&[o[k - 1], o[k], i[k], i[k - 1]], 5.0));
    s.plane(below, ring.collect());
    pocket(&mut s, &outline, &times(0.6), 25.0, 14.0);
    s.done()
}

/// The shelf of the hexagon plate keeps its MACH-THIN-WALL at every turn. Before the fix the
/// sample grid of the shelf respaced with the rounding of a turn (a side of 50.0 mm is exactly 50
/// spacings), the median probe of the face moved from the 6.00 mm pocket floor to the 20 mm top,
/// and a turn of -1e-12 degrees lost the finding.
#[test]
fn the_hexagon_shelf_keeps_its_thin_wall_at_every_turn() {
    let b = hex_plate();
    let sides = &six_axes()[2..];
    let turned = |deg: f64| -> Vec<V> { sides.iter().map(|d| about_z(*d, deg)).collect() };
    let base = findings(&rated(&b, &turned(0.0)), "MACH-THIN-WALL");
    assert_eq!(base.len(), 1, "{base:?}");
    assert!(base[0].1.contains("6.00 mm thick"), "{:?}", base[0]);
    for deg in [-1e-12, 7.0, 17.0, 45.0, 73.0] {
        let got = findings(&rated(&turn(&b, deg), &turned(deg)), "MACH-THIN-WALL");
        assert_eq!(got, base, "at {deg} deg");
    }
}
