//! The air that a silicone mold traps (CamCraftLabs#961, RESIN-AIR), on the example parts of
//! CamCraftLabs#970 and on synthetic parts, each with an answer worked by hand.
//! Provenance: our own parts and sums.

mod common;
#[path = "support/cut_box.rs"]
mod cut_box;

use common::data;
use cut_box::{P, UP, brep, cut_box, face};
use machinability::brep::Brep;
use mold::air::{Air, AirSettings, Pocket, RULE, air, pressed};
use std::f64::consts::PI;

const DOWN: P = [0.0, 0.0, -1.0];

fn check(b: &Brep, silicone_up: P, fill_up: Option<P>) -> Air {
    let s = AirSettings {
        silicone_up,
        fill_up,
        ..AirSettings::default()
    };
    air(&mold::rules::rules().expect("rules"), b, &s).expect("air")
}

fn example(name: &str) -> Brep {
    machinability::reader::load(&data(&format!("examples/{name}.brep.json"))).expect("part")
}

/// One pocket of `cm3` (within one per cent) and `mm` high.
fn assert_one(pockets: &[Pocket], cm3: f64, mm: f64) {
    assert_eq!(pockets.len(), 1, "{pockets:?}");
    let p = &pockets[0];
    assert!((p.volume_cm3 / cm3 - 1.0).abs() < 0.01, "{p:?}, not {cm3}");
    assert!((p.height_mm - mm).abs() < 0.03, "{p:?}, not {mm} mm");
}

/// A bowl upside down: a half ball of radius `r` cut out of one of radius `r + 2`, on z = 0.
fn dome(r: f64) -> Brep {
    let (around, up) = (180usize, 60usize);
    let ball = |radius: f64, k: usize, i: usize| {
        let a = 2.0 * PI * (i % around) as f64 / around as f64;
        let b = PI / 2.0 * k as f64 / up as f64;
        if k == up {
            [0.0, 0.0, radius]
        } else {
            [
                radius * b.cos() * a.cos(),
                radius * b.cos() * a.sin(),
                radius * b.sin(),
            ]
        }
    };
    let mut faces = Vec::new();
    for (id, radius, inner) in [(0, r + 2.0, false), (1, r, true)] {
        let (mut v, mut t) = (Vec::new(), Vec::new());
        for k in 0..up {
            for i in 0..around {
                let n = v.len();
                let q = [(k, i), (k, i + 1), (k + 1, i + 1), (k + 1, i)];
                v.extend(q.map(|(k, i)| ball(radius, k, i)));
                for mut tri in [[n, n + 1, n + 2], [n, n + 2, n + 3]] {
                    if inner {
                        tri.reverse();
                    }
                    t.push(tri);
                }
            }
        }
        faces.push(face(id, v, t));
    }
    let (mut v, mut t) = (Vec::new(), Vec::new());
    for i in 0..around {
        let n = v.len();
        v.extend([
            ball(r, 0, i),
            ball(r, 0, i + 1),
            ball(r + 2.0, 0, i + 1),
            ball(r + 2.0, 0, i),
        ]);
        t.extend([[n, n + 1, n + 2], [n, n + 2, n + 3]]);
    }
    faces.push(face(2, v, t));
    brep(faces)
}

#[test]
fn a_blind_pocket_facing_down_holds_its_whole_volume() {
    // CamCraftLabs#970: 20 x 15 x 12 mm = 3.6 cm3, and nothing when the pocket faces up.
    let b = example("blind-pocket");
    let a = check(&b, UP, None);
    assert_one(&a.silicone.pockets, 3.6, 12.0);
    assert!(a.fill.pockets.is_empty(), "{:?}", a.fill);
    let a = check(&b, DOWN, None);
    assert!(a.silicone.pockets.is_empty(), "{:?}", a.silicone);
    assert!(a.fill.pockets.is_empty(), "{:?}", a.fill);
}

#[test]
fn a_hole_in_the_side_lets_the_air_out_down_to_its_top() {
    // The 56 x 36 mm room is 18 mm high; the top of the 8 mm hole is at 14 mm: 4 mm stay.
    let a = check(&example("housing-side-hole"), UP, None);
    assert_one(&a.silicone.pockets, 56.0 * 36.0 * 4.0 / 1000.0, 4.0);
}

#[test]
fn the_fluted_cup_traps_no_air_poured_with_its_mouth_up_and_cast_mouth_down() {
    let a = check(&example("fluted-cup"), UP, None);
    assert!(a.silicone.pockets.is_empty(), "{:?}", a.silicone);
    assert!(a.fill.pockets.is_empty(), "{:?}", a.fill);
    assert!(a.silicone.small.is_empty() && a.fill.small.is_empty());
    assert!(a.report.findings.is_empty());
}

#[test]
fn a_raised_center_under_the_rim_traps_air_in_the_casting() {
    // The medallion, rim up in the mold: the center (12 mm radius, 1.6 mm high, its edge rounded
    // by 1 mm) ends below the rim, which is at the opening.
    let round = PI * 2.0 * (1.0 - PI / 4.0) * (12.0 - 0.223);
    let center = (PI * 144.0 * 1.6 - round) / 1000.0;
    let a = check(&example("medallion"), DOWN, None);
    assert_one(&a.fill.pockets, center, 1.6);
}

#[test]
fn air_slips_past_the_lip_of_the_bottle() {
    // Only the rim of the overhang is high there, and nothing of the part is above it.
    let a = check(&example("bottle-shape"), UP, None);
    assert!(a.silicone.pockets.is_empty(), "{:?}", a.silicone);
    assert!(a.silicone.small.is_empty(), "{:?}", a.silicone);
}

#[test]
fn a_dome_holds_a_half_ball_of_air() {
    let b = dome(10.0);
    let a = check(&b, UP, Some(UP));
    assert_one(&a.silicone.pockets, 2.0 / 3.0 * PI, 10.0);
    // Filled crown up, the crown is the opening and the shell rises to it.
    assert!(a.fill.pockets.is_empty(), "{:?}", a.fill);
}

#[test]
fn a_wall_thinner_than_the_grid_still_parts_two_rooms() {
    // Two rooms of 30 x 30 x 20 mm open downward, 0.2 mm of wall between them; the grid's step is
    // 0.5 mm. The right room has a hole through the top, the left one none.
    let left = ([10.0, 10.0, 0.0], [40.0, 40.0, 20.0]);
    let right = ([40.2, 10.0, 0.0], [70.2, 40.0, 20.0]);
    let hole = ([50.0, 20.0, 20.0], [55.0, 25.0, 30.0]);
    let a = check(
        &cut_box([100.0, 50.0, 30.0], &[left, right, hole]),
        UP,
        None,
    );
    assert_one(&a.silicone.pockets, 18.0, 20.0);
    assert!(a.silicone.pockets[0].at[0] <= 40.0);
    assert_eq!(a.silicone.step_mm, 0.5);
    // The wall ends 5 mm above the mouth: below that the left room's air passes under it to the
    // right one and its hole, so 15 mm of it stay.
    let gap = ([40.0, 10.0, 0.0], [40.2, 40.0, 5.0]);
    let b = cut_box([100.0, 50.0, 30.0], &[left, right, hole, gap]);
    assert_one(&check(&b, UP, None).silicone.pockets, 13.5, 15.0);
    // A gap at the top of the wall lets the left room's air over into the right one.
    let gap = ([40.0, 10.0, 15.0], [40.2, 40.0, 20.0]);
    let b = cut_box([100.0, 50.0, 30.0], &[left, right, hole, gap]);
    let a = check(&b, UP, None);
    assert!(a.silicone.pockets.is_empty(), "{:?}", a.silicone);
}

/// A plate 200 x 60 x 5 mm with a rib across it from `x` on, `rib` thick and 25 mm high, and a
/// boss 20 x 20 mm, 20 mm high, `gap` beside the rib.
fn rib_and_boss(x: f64, rib: f64, gap: f64) -> Brep {
    let (a, b) = (x + rib + gap, x + rib + gap + 20.0);
    let mut cuts = vec![
        ([0.0, 0.0, 5.0], [x, 60.0, 25.0]),
        ([b, 0.0, 5.0], [200.0, 60.0, 25.0]),
        ([a, 0.0, 5.0], [b, 20.0, 25.0]),
        ([a, 40.0, 5.0], [b, 60.0, 25.0]),
        ([a, 20.0, 20.0], [b, 40.0, 25.0]),
    ];
    if gap > 0.0 {
        cuts.push(([x + rib, 0.0, 5.0], [a, 60.0, 25.0]));
    }
    cut_box([200.0, 60.0, 25.0], &cuts)
}

#[test]
fn a_thin_rib_opens_only_what_it_joins() {
    // The grid's step is 1 mm. The rib is the opening, and the boss beside it is joined to it by
    // the plate only: its 20 x 20 x 15 mm stay, wherever the rib lies between the grid lines.
    for (rib, gap) in [(0.8, 1.0), (0.5, 0.6), (0.3, 0.2)] {
        for k in 0..10 {
            let x = 60.0 + 0.1 * f64::from(k);
            let a = check(&rib_and_boss(x, rib, gap), UP, Some(UP));
            assert_one(&a.fill.pockets, 6.0, 15.0);
            assert!(a.fill.small.is_empty(), "{x} {rib} {gap}: {:?}", a.fill);
            // A boss that touches the rib lets its air out through it.
            let a = check(&rib_and_boss(x, rib, 0.0), UP, Some(UP));
            assert!(a.fill.pockets.is_empty(), "{x} {rib}: {:?}", a.fill);
        }
    }
}

/// A plate 60 x 30 x 5 mm with two round-topped ribs along Y, radius 10 and 6 mm, both 15 mm
/// high, their half circles in `facets` flat pieces.
fn two_crests(facets: [usize; 2]) -> Brep {
    let mut line = vec![[0.0, 5.0]];
    for (x, r, n) in [(15.0, 10.0, facets[0]), (45.0, 6.0, facets[1])] {
        line.push([x - r, 5.0]);
        line.extend((0..=n).map(|i| {
            let a = PI * i as f64 / n as f64;
            [x - r * a.cos(), 15.0 - r + r * a.sin()]
        }));
        line.push([x + r, 5.0]);
    }
    line.push([60.0, 5.0]);
    let mut faces = Vec::new();
    let mut quad = |q: [P; 4]| {
        faces.push(face(faces.len(), q.to_vec(), vec![[0, 1, 2], [0, 2, 3]]));
    };
    for w in line.windows(2) {
        let ([x0, z0], [x1, z1]) = (w[0], w[1]);
        if (x0, z0) == (x1, z1) {
            continue;
        }
        let at = |x: f64, y: f64, z: f64| [x, y, z];
        quad([
            at(x0, 0.0, z0),
            at(x1, 0.0, z1),
            at(x1, 30.0, z1),
            at(x0, 30.0, z0),
        ]);
        if x1 - x0 > 1e-9 {
            quad([
                at(x0, 0.0, 0.0),
                at(x0, 30.0, 0.0),
                at(x1, 30.0, 0.0),
                at(x1, 0.0, 0.0),
            ]);
            // The two ends, cut at the plate's top so that their edges meet those next to them.
            for [a, b, c, d] in [[0.0, 0.0, 5.0, 5.0], [5.0, 5.0, z1, z0]] {
                quad([
                    at(x0, 0.0, a),
                    at(x1, 0.0, b),
                    at(x1, 0.0, c),
                    at(x0, 0.0, d),
                ]);
                quad([
                    at(x0, 30.0, d),
                    at(x1, 30.0, c),
                    at(x1, 30.0, b),
                    at(x0, 30.0, a),
                ]);
            }
        }
    }
    for (x, out) in [(0.0, false), (60.0, true)] {
        let mut q = [[x, 0.0, 0.0], [x, 0.0, 5.0], [x, 30.0, 5.0], [x, 30.0, 0.0]];
        if out {
            q.reverse();
        }
        quad(q);
    }
    brep(faces)
}

#[test]
fn two_crests_of_one_height_are_both_the_opening() {
    // An odd number of facets leaves the crest short: 0.033 mm for 15 of them on 6 mm.
    for facets in [[16, 16], [16, 15], [15, 16], [17, 12], [24, 11]] {
        let a = check(&two_crests(facets), UP, Some(UP));
        assert!(a.fill.pockets.is_empty(), "{facets:?}: {:?}", a.fill);
    }
}

#[test]
fn a_part_turned_with_its_pour_keeps_its_pocket() {
    let b = example("blind-pocket");
    // Turned about X, then about Y.
    let (s, c) = 0.4f64.sin_cos();
    let (s2, c2) = 0.7f64.sin_cos();
    let turn = |p: P| {
        let q = [p[0], c * p[1] - s * p[2], s * p[1] + c * p[2]];
        [c2 * q[0] + s2 * q[2], q[1], c2 * q[2] - s2 * q[0]]
    };
    let mut t = b.clone();
    for v in t.faces.iter_mut().flat_map(|f| f.vertices.iter_mut()) {
        *v = turn(*v);
    }
    let a = check(&t, turn(UP), None);
    let flat = check(&b, UP, None);
    assert_eq!(a.silicone.pockets.len(), 1, "{:?}", a.silicone);
    let (p, q) = (&a.silicone.pockets[0], &flat.silicone.pockets[0]);
    assert!((p.volume_cm3 - 3.6).abs() < 0.08, "{p:?}");
    assert!((p.height_mm - 12.0).abs() < 1e-6, "{p:?}");
    assert_eq!(p.faces, q.faces);
    assert!(a.fill.pockets.is_empty(), "{:?}", a.fill);
}

#[test]
fn what_cannot_be_measured_is_said() {
    // A slot 0.1 mm wide between two columns of the grid (step 0.5 mm).
    let slot = ([20.05, 10.0, 0.0], [20.15, 40.0, 20.0]);
    let a = check(&cut_box([100.0, 50.0, 30.0], &[slot]), UP, None);
    assert!(a.silicone.pockets.is_empty(), "{:?}", a.silicone);
    assert_eq!(a.silicone.small.len(), 1, "{:?}", a.silicone);
    // A closed void of 1 cm3 is no pocket: no silicone comes near it.
    let void = ([10.0, 10.0, 10.0], [20.0, 20.0, 20.0]);
    let a = check(&cut_box([40.0, 40.0, 30.0], &[void]), UP, None);
    assert!(a.silicone.pockets.is_empty(), "{:?}", a.silicone);
    assert!((a.silicone.closed_cm3 - 1.0).abs() < 0.03);
    // Without its top and bottom the box has no surface on any column: refused, not "no air".
    let mut open = cut_box([40.0, 40.0, 30.0], &[]);
    open.faces.truncate(4);
    let rules = mold::rules::rules().expect("rules");
    let e = air(&rules, &open, &AirSettings::default()).expect_err("an open mesh");
    assert!(e.contains("not one closed surface"), "{e}");
}

#[test]
fn pressure_shrinks_the_air_and_never_removes_it() {
    // At one atmosphere over the atmosphere the volume is half.
    assert!((pressed(3.6, 1.01325) - 1.8).abs() < 1e-12);
    assert_eq!(pressed(3.6, 0.0), 3.6);
}

#[test]
fn the_command_prints_both_pours_and_the_finding() {
    let run = |args: &[&str]| {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        mold::air_cli::run(&args)
    };
    let part = data("examples/blind-pocket.brep.json");
    let text = run(&[&part, "--pressure", "4"]).expect("text");
    for want in [
        "silicone over the master, +Z up: 1 pocket(s), 3.60 cm3",
        "filling the mold, -Z up: 0 pocket(s), 0.00 cm3",
        "[RESIN-AIR]",
        "pocket 12.0 mm high, 3.60 cm3",
        // 3.6 x 1.01325 / 5.01325
        "shrinks to 0.73 cm3",
    ] {
        assert!(text.contains(want), "{want}: {text}");
    }
    assert!(!text.contains('{'), "{text}");
    // The tips of the cup's flutes, cast on a slant: tiny, and not shown as 0.00 cm3.
    let cup = data("examples/fluted-cup.brep.json");
    let text = run(&[&cup, "--silicone-up", "0.3,0.5,0.8"]).expect("text");
    assert!(text.contains("keeps less than 0.01 cm3 of air"), "{text}");
    let json = run(&[&part, "--format", "json"]).expect("json");
    let v: serde_json::Value = serde_json::from_str(&json).expect("JSON");
    assert_eq!(v["silicone"]["pockets"][0]["faces"], serde_json::json!([8]));
    assert_eq!(v["report"]["findings"][0]["rule_id"], RULE);
    for f in check(&example("blind-pocket"), UP, None).report.findings {
        f.validate().expect("a whole finding");
    }
    for (args, want) in [
        (&["--nope"][..], "unknown argument --nope"),
        (&[&part, "--pressure", "-1"], "0 or more"),
        (&[&part, "--silicone-up", "q"], "pull 'q'"),
        (&[&part, "--fill-up"], "--fill-up needs a value"),
        (&[&part, "--format", "xml"], "xml"),
        (&[], "mold air <part"),
    ] {
        let e = run(args).expect_err("refused");
        assert!(e.contains(want), "{args:?}: {e}");
    }
}
