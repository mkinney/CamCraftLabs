//! Corner relief (CamCraftLabs#1285) on the made-up parts of the issue: a pocket with its square
//! key, an open slot, a pocket near an outside wall, two pockets back to back, a part turned on
//! the table, one that leans, and one in inches. The changed parts are SolidCraft's own
//! (data/machinability/relief/, stored by tools/solidcraft-parts/relief/relief.py, which measures
//! the gap with SolidCraft too); here every CI plans the reliefs again, checks the changed part as
//! the plugin does and measures the gap of the square part with rays.

mod relief_parts;

use machinability::Settings;
use machinability::brep::Brep;
use machinability::cornerwall;
use machinability::fix::{SHARP_CORNER, Target};
use machinability::geom::{Mesh, V, add, dot, scale};
use machinability::relief::{self, Options, Plan, Shape, Wall};
use machinability_plugin::relieve;
use relief_parts::{plan, settings, start, step, targets};
use serde_json::{Value, json};

/// The parts and how many sharp corners each has.
const PARTS: [(&str, usize); 7] = [
    ("back_to_back", 8),
    ("inch", 4),
    ("leaning", 4),
    ("near_wall", 4),
    ("open_slot", 2),
    ("square_key", 4),
    ("turned", 4),
];
const SHAPES: [Shape; 2] = [Shape::Diagonal, Shape::Side];
/// How much smaller the square part is on each side, mm.
const GAP: f64 = 0.05;

/// The body of `brep` that is cut, without a key that stands in its pocket: the largest one.
fn block(brep: &Brep) -> Mesh {
    let all = machinability::bodies::bodies(brep);
    let largest = (0..all.count)
        .map(|k| machinability::bodies::part(brep, &all, k).0)
        .max_by(|a, b| a.volume.total_cmp(&b.volume))
        .expect("a body");
    Mesh::from_brep(&largest)
}

/// The least distance from the sides of the square part, near its corner at `t`, to the walls
/// of the changed part; `None` when the part would stand in the material.
fn gap(before: &Brep, after: &Mesh, t: &Target, up: V) -> Option<f64> {
    let [a, b] = [t.faces[0], t.faces[1]].map(|f| before.faces[f].normal);
    let corner = add(t.at, scale(add(a, b), GAP));
    let mut least = f64::MAX;
    // Along both sides of the square part, from its corner on.
    for (side, along) in [(a, b), (b, a)] {
        for k in 0..=36 {
            let p = add(corner, scale(along, 0.25 * f64::from(k)));
            if after.blocked(p, up) {
                return None;
            }
            for j in 0..=90 {
                // From square to the side to along it, both ways: at the corner that is round it.
                let turn = (f64::from(j) * 2.0 - 90.0).to_radians();
                let w = add(scale(side, -turn.cos()), scale(along, turn.sin()));
                if let Some((d, _)) = after.hit(p, w) {
                    least = least.min(d);
                }
            }
        }
    }
    Some(least)
}

#[test]
fn a_square_part_fits_every_relieved_pocket_with_its_gap() {
    for (name, corners) in PARTS {
        let p = start(name);
        for shape in SHAPES {
            let got = plan(&p, Options::new(shape));
            assert!(got.left.is_empty(), "{name} {shape:?}: {:?}", got.left);
            assert_eq!(got.reliefs.len(), corners, "{name} {shape:?}");
            let text = step(&format!("{name}-{}", shape.id()));
            // Fine enough that the flats of the rounds do not come into the gap.
            let after = machinability_web::step::read_within(&text, 1e-3).expect("after");
            let o = relieve::check(&p, &got.reliefs, &text).expect("the check passes");
            let sharp = o.gone.iter().filter(|g| g.rule_id == SHARP_CORNER).count();
            assert_eq!((o.corners, sharp), (corners, corners), "{name} {shape:?}");
            // A key that stands in the pocket hides the new round walls from the tool; the check
            // itself judges the cut body alone.
            let has_key = matches!(name, "inch" | "square_key");
            assert!(o.new.is_empty() || has_key, "{name} {shape:?}: {:?}", o.new);
            let mesh = block(&after);
            for t in targets(&p) {
                let up = got.reliefs[0].axis;
                let least = gap(&p.brep, &mesh, &t, up)
                    .unwrap_or_else(|| panic!("{name} {shape:?}: overlap at {:?}", t.at));
                assert!(
                    (least - GAP).abs() < 2e-3,
                    "{name} {shape:?}: gap {least} at {:?}",
                    t.at
                );
            }
        }
    }
}

/// What the relief is for: the round of the first fix holds the same square part off.
#[test]
fn the_same_square_part_does_not_fit_a_rounded_pocket() {
    let read = |rel: &str| {
        let p = format!(
            "{}/../../data/machinability/{rel}/sharp_corner.step",
            env!("CARGO_MANIFEST_DIR")
        );
        std::fs::read_to_string(p).expect("read")
    };
    let p = relieve::start(&read("solidcraft"), &settings(""), &[]).expect("start");
    let sharp = block(&p.brep);
    let round = block(&machinability_web::step::read(&read("fixed")).expect("fixed"));
    for t in targets(&p) {
        let as_drawn = gap(&p.brep, &sharp, &t, [0.0, 0.0, 1.0]).expect("no overlap");
        assert!((as_drawn - GAP).abs() < 1e-6);
        assert_eq!(gap(&p.brep, &round, &t, [0.0, 0.0, 1.0]), None);
    }
}

/// Each relief goes through the corner point, as deep as the pocket; to one side, one wall of the
/// corner stays whole, and a square pocket is cut in two opposite walls.
#[test]
fn a_relief_goes_through_the_corner_point() {
    let p = start("turned");
    for shape in SHAPES {
        let got = plan(&p, Options::new(shape));
        let mut cut = Vec::new();
        for r in &got.reliefs {
            assert!((r.radius - 3.9).abs() < 1e-9 && (r.depth - 8.0).abs() < 1e-6);
            let c = relief::corner_point(&p.brep, r).expect("corner");
            let d = machinability::geom::sub(c, r.base);
            let flat = machinability::geom::sub(d, scale(r.axis, dot(d, r.axis)));
            assert!((machinability::geom::len(flat) - r.radius).abs() < 1e-6);
            if shape == Shape::Side {
                // The whole wall only touches the round: it is a tangent at the corner.
                assert!(dot(flat, p.brep.faces[r.walls[0]].normal).abs() < 1e-6);
                cut.push(r.walls[0]);
            }
        }
        cut.sort_unstable();
        cut.dedup();
        assert_eq!(cut.len(), if shape == Shape::Side { 2 } else { 0 });
    }
}

fn whys(plan: &Plan) -> String {
    let all: Vec<&str> = plan.left.iter().map(|l| l.why.as_str()).collect();
    all.join("\n")
}

#[test]
fn a_relief_without_room_is_left_with_its_reason() {
    let side = |wall, radius| Options {
        wall,
        radius,
        ..Options::new(Shape::Side)
    };
    // Into the wall towards the outside, or towards the other pocket: 4 and 5 mm of material.
    let near = start("near_wall");
    let got = plan(&near, side(Wall::Long, None));
    assert_eq!((got.reliefs.len(), got.left.len()), (2, 2));
    assert!(
        whys(&got).contains("would leave 0.10 mm of wall"),
        "{}",
        whys(&got)
    );
    let got = plan(&near, side(Wall::Long, Some(4.5)));
    assert_eq!(got.left.len(), 2);
    assert!(
        whys(&got).contains("would open the pocket"),
        "{}",
        whys(&got)
    );
    // Each alone would leave 1.1 mm; two that look at each other leave nothing.
    let back = start("back_to_back");
    let got = plan(&back, side(Wall::Long, None));
    assert_eq!((got.reliefs.len(), got.left.len()), (4, 4));
    assert!(whys(&got).contains("of wall, below the thin-wall limits"));
    // Two reliefs of R4.9 on a wall 20 mm wide leave no 1 mm of it between them.
    let slot = start("open_slot");
    let got = plan(&slot, side(Wall::Short, Some(4.9)));
    assert!(got.reliefs.is_empty());
    assert!(
        whys(&got).contains("1 mm must stay; R4.75 or less fits"),
        "{}",
        whys(&got)
    );
    // The largest radius that the reason names does fit.
    assert_eq!(plan(&slot, side(Wall::Short, Some(4.75))).reliefs.len(), 2);
    let huge = plan(
        &slot,
        Options {
            radius: Some(25.0),
            ..Options::new(Shape::Diagonal)
        },
    );
    assert!(huge.reliefs.is_empty());
}

#[test]
fn a_relief_that_does_not_suit_the_corner_is_left_with_its_reason() {
    let p = start("turned");
    let all = targets(&p);
    let o = Options::new(Shape::Diagonal);
    // A corner of 100 degrees.
    let mut open = all.clone();
    open[0].angle = 100_f64.to_radians();
    let got = relief::plan_targets(&p.brep, &open, &o, &p.s).expect("plan");
    assert_eq!(got.reliefs.len(), 3);
    assert!(whys(&got).contains("100.0 deg"), "{}", whys(&got));
    // The floor seals: every corner of the pocket ends on it.
    let floor = p
        .brep
        .faces
        .iter()
        .find(|f| f.normal[2] > 0.9 && f.vertices.iter().all(|v| (v[2] - 12.0).abs() < 1e-6))
        .expect("floor")
        .id;
    let s = Settings {
        seal_faces: vec![floor],
        ..p.s.clone()
    };
    let got = relief::plan_targets(&p.brep, &all, &o, &s).expect("plan");
    assert_eq!(got.left.len(), 4);
    assert!(whys(&got).contains(&format!("face {floor} seals")));
    // A face that is no wall of the corner, and a tool that comes from below only.
    let wall = Options {
        wall: Wall::Face(floor),
        ..Options::new(Shape::Side)
    };
    assert!(whys(&plan(&p, wall)).contains("is not a wall of this corner"));
    let below = Settings {
        directions: vec![[0.0, 0.0, -1.0]],
        ..p.s.clone()
    };
    let got = relief::plan_targets(&p.brep, &all, &o, &below).expect("plan");
    assert!(
        whys(&got).contains("stands over the relief"),
        "{}",
        whys(&got)
    );
}

/// The check takes no part that is not relieved as planned.
#[test]
fn a_change_that_is_not_the_relief_is_refused() {
    let p = start("turned");
    let got = plan(&p, Options::new(Shape::Diagonal));
    let same = relieve::check(&p, &got.reliefs, &step("turned"));
    assert!(
        same.err()
            .is_some_and(|e| e.contains("still finds sharp corners"))
    );
    // The other shape takes more away.
    let other = relieve::check(&p, &got.reliefs, &step("turned-side"));
    assert!(other.err().is_some_and(|e| e.contains("of the reliefs")));
}

/// The names of SolidCraft say which faces seal.
#[test]
fn a_face_named_as_a_seal_gets_no_relief() {
    let p = start("turned");
    let face = |i: usize, name: &str| {
        let f = &p.brep.faces[i];
        json!({"index": i, "name": name, "surface_type": "plane", "area": f.area,
               "centroid": machinability_plugin::faces::centroid(f), "plane_normal": f.normal})
    };
    let floor = targets(&p)[0].faces[0];
    for (name, sealed) in [
        ("O-Ring land", true),
        ("Gasket face", true),
        ("Wall", false),
    ] {
        let faces: Vec<Value> = (0..p.brep.faces.len())
            .map(|i| face(i, if i == floor { name } else { "" }))
            .collect();
        let again =
            relieve::start(&step("turned"), &p.s, &[json!({ "faces": faces })]).expect("start");
        assert_eq!(
            again.s.seal_faces,
            if sealed { vec![floor] } else { vec![] },
            "{name}"
        );
        let left = plan(&again, Options::new(Shape::Diagonal)).left.len();
        assert_eq!(left, if sealed { 2 } else { 0 }, "{name}");
    }
}

/// A deep pocket is offered the relief first only when it is closed (squarefit.rs).
#[test]
fn an_open_slot_is_no_closed_pocket() {
    for (name, corners) in [("turned", Some(4)), ("open_slot", None)] {
        let p = start(name);
        let t = &targets(&p)[0];
        let edge = cornerwall::edge_at(&p.brep, &t.faces, t.at).expect("edge");
        let all = cornerwall::closed_alike(&p.brep, edge);
        assert_eq!(all.map(|c| c.len()), corners, "{name}");
    }
}
