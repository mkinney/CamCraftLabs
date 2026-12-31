//! The findings of CamCraftLabs#1255 keep their place when the part is turned about the vertical
//! axis of its setup: the two corner radii of the snap-root parts, exactly at the cluster reach of
//! the other pair, stay two findings of each rule at every turn; the shelf of a hexagon plate
//! under its pocket keeps its MACH-THIN-WALL; the whole rating of each of them, and of the kite
//! whose sides lean further than a draft, is the same at every turn as straight.
//! Provenance: our own geometry over the stored B-reps of `data/mold/test-parts` and plates built
//! here, against the crate's own analysis.

mod common;
#[path = "common/plates.rs"]
mod plates;
#[path = "common/shapes.rs"]
mod shapes;
#[path = "common/turned.rs"]
mod turned;

use common::data;
use machinability::brep::Brep;
use machinability::settings::{six_axes, top_only};
use machinability::{Analysis, reader};
use plates::plate;
use shapes::{P, Shape, closed, down, pocket, walls};
use turned::{compare, rated, signature};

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

/// The MACH-ODD-ANGLE findings as a sorted list of their words.
fn odd_angles(a: &Analysis) -> Vec<String> {
    let mut out: Vec<String> = a
        .report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MACH-ODD-ANGLE")
        .map(|f| f.what.clone())
        .collect();
    out.sort();
    out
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
        let base = rated(&b, up, 0.0);
        for rule in ["MACH-DEEP-RADIUS", "MACH-SMALL-RADIUS"] {
            let want = findings(&base, rule);
            assert_eq!(want.len(), 2, "{name}: {rule}: {want:?}");
            for deg in [17.0, 30.0, 45.0, 62.0] {
                let got = findings(&rated(&b, up, deg), rule);
                assert_eq!(got, want, "{name}: {rule} at {deg} deg");
            }
        }
    }
}

/// The whole rating of each snap-root part — every rule, its severity, and the score — is the
/// same at every turn, not only the two radius rules (CamCraftLabs#1255).
#[test]
fn the_snap_root_parts_keep_their_whole_rating_at_every_turn() {
    for name in ["snap_root_ok", "snap_root_sink", "snap_root_thick"] {
        let path = data(&format!("../mold/test-parts/{name}.brep.json"));
        let b = reader::load(&path).expect("load");
        let up = &top_only();
        let base = signature(&rated(&b, up, 0.0));
        for deg in [17.0, 30.0, 45.0, 62.0] {
            if let Some(why) = compare(&base, &signature(&rated(&b, up, deg)), deg) {
                panic!("{name}: {why}");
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
    let base = findings(&rated(&b, sides, 0.0), "MACH-THIN-WALL");
    assert_eq!(base.len(), 1, "{base:?}");
    assert!(base[0].1.contains("6.00 mm thick"), "{:?}", base[0]);
    for deg in [-1e-12, 7.0, 17.0, 45.0, 73.0] {
        let got = findings(&rated(&b, sides, deg), "MACH-THIN-WALL");
        assert_eq!(got, base, "at {deg} deg");
    }
}

/// The whole rating of the hexagon plate — every rule, its severity, and the score — is the same
/// at every turn, not only the shelf's thin wall (CamCraftLabs#1255).
#[test]
fn the_hexagon_plate_keeps_its_whole_rating_at_every_turn() {
    let b = hex_plate();
    let sides = &six_axes()[2..];
    let base = signature(&rated(&b, sides, 0.0));
    for deg in [-1e-12, 7.0, 17.0, 45.0, 73.0] {
        if let Some(why) = compare(&base, &signature(&rated(&b, sides, deg)), deg) {
            panic!("{why}");
        }
    }
}

/// The kite of CamCraftLabs#1255: its four sides lean 18.0 and 29.6 degrees off its long axis,
/// further than the 15 degrees a draft may lean. The side of a tool from the top cuts them all
/// (CamCraftLabs#1639); a tool from a side cuts none unless the part is rotated. The frame follows
/// the axis, not one of its sides, so with the tool from the sides the plate shows the two 18.0 degree angles of its long sides at every rotation, as it
/// does straight; the 29.6 degree sides are the other side of a 60 degree cutter face and carry
/// no note. Before the fix the frame followed one of the sides and the part showed three notes
/// (42.4, 36.0 and 11.6 degrees) instead.
#[test]
fn the_kite_is_measured_from_its_axis_at_every_turn() {
    let outline: Vec<P> = vec![[-20.0, 0.0], [0.0, -11.37], [35.0, 0.0], [0.0, 11.37]];
    let b = plate(&outline, false);
    for deg in [0.0, 17.0, 45.0, 73.0] {
        let got = odd_angles(&rated(&b, &top_only(), deg));
        assert!(got.is_empty(), "from the top at {deg} deg: {got:?}");
    }
    let sides = &six_axes()[2..];
    let base = rated(&b, sides, 0.0);
    let want = odd_angles(&base);
    assert_eq!(want.len(), 2, "{want:?}");
    assert!(want.iter().all(|w| w.contains("18.0")), "{want:?}");
    for deg in [17.0, 45.0, 73.0] {
        let got = rated(&b, sides, deg);
        assert_eq!(odd_angles(&got), want, "at {deg} deg");
        if let Some(why) = compare(&signature(&base), &signature(&got), deg) {
            panic!("kite: {why}");
        }
    }
}
