//! The least wall beside a hole (MACH-HOLE-EDGE, CamCraftLabs#1618 and #1620), on parts that go
//! through the plugin's own STEP reader: a round, a conical and a leaning side, the round end of a
//! slot, holes that are not parallel, countersinks and counterbores. Each wall is worked out by hand
//! in the comment of its test. Provenance: our own tests on our own parts.

mod holepart;
#[allow(dead_code)]
mod stepgen;

use findings::Severity;
use holepart::{Cut, Outside, part, plain};
use machinability::brep::{Brep, Edge, Face};
use machinability::{Analysis, Settings, analyze};
use machinability_web::step;
use std::collections::BTreeSet;
use stepgen::{X, Z};

const RULE: &str = "MACH-HOLE-EDGE";

/// The findings of the part, the same ones when it lies at an odd angle far from the origin and its
/// round walls are in two halves, as many CAD programs write them.
fn rated(outside: Outside, cuts: &[Cut]) -> Analysis {
    let mut brep = step::read(&part(outside, cuts)).expect("the part reads");
    assert!(brep.volume > 0.0);
    let rate = |b: &Brep| analyze("part", b, &Settings::default()).expect("the part is analysed");
    let here = rate(&brep);
    lay_askew(&mut brep);
    halve(&mut brep);
    let there = rate(&brep);
    let (a, b) = (thin(&here), thin(&there));
    assert_eq!(a.len(), b.len(), "at an angle: {a:?} {b:?}");
    let same = a.iter().zip(&b).all(|(x, y)| (x - y).abs() < 0.011);
    assert!(same, "at an angle: {a:?} {b:?}");
    assert_eq!(here.not_measured.len(), there.not_measured.len());
    here
}

/// Cuts each cone and each inside cylinder in two faces along its axis.
fn halve(b: &mut Brep) {
    let mean = |f: &Face, of: &[usize]| -> [f64; 3] {
        let sum = |k: usize| of.iter().map(|i| f.vertices[*i][k]).sum::<f64>();
        [0, 1, 2].map(|k| sum(k) / of.len() as f64)
    };
    for i in 0..b.faces.len() {
        let f = &b.faces[i];
        let bore = f.kind == "cylinder" && f.concave == Some(true);
        if f.kind != "cone" && !bore {
            continue;
        }
        // Across the axis: from the middle of the face to its first point, less the part along.
        let all: Vec<usize> = (0..f.vertices.len()).collect();
        let (middle, up) = (mean(f, &all), turn(if bore_is_level(f) { X } else { Z }));
        let to = [0, 1, 2].map(|k| f.vertices[0][k] - middle[k]);
        let dot = |a: [f64; 3], b: [f64; 3]| (0..3).map(|k| a[k] * b[k]).sum::<f64>();
        let to = [0, 1, 2].map(|k| to[k] - dot(to, up) * up[k]);
        let side = |t: &[usize; 3]| {
            let at = mean(f, t);
            dot([0, 1, 2].map(|k| at[k] - middle[k]), to) > 0.0
        };
        let (one, other): (Vec<[usize; 3]>, Vec<[usize; 3]>) =
            f.triangles.iter().copied().partition(|t| side(t));
        let new = b.faces.len();
        let mut second = f.clone();
        for (g, triangles) in [(&mut second, other), (&mut b.faces[i], one)] {
            let used: BTreeSet<usize> = triangles.iter().flatten().copied().collect();
            let place = |v: usize| used.iter().position(|u| *u == v).unwrap();
            g.triangles = triangles.iter().map(|t| t.map(place)).collect();
            g.vertices = used.iter().map(|v| g.vertices[*v]).collect();
            g.area /= 2.0;
        }
        second.id = new;
        b.faces.push(second);
        let both = b.edges.iter().filter(|e| e.faces.contains(&i));
        let both = both.map(|e| Edge {
            faces: e
                .faces
                .iter()
                .map(|x| if *x == i { new } else { *x })
                .collect(),
            ..e.clone()
        });
        let mut more: Vec<Edge> = both.collect();
        if let Some(seam) = more.first().cloned() {
            let faces = vec![i, new];
            more.push(Edge {
                faces,
                normals: None,
                ..seam
            });
        }
        b.edges.extend(more);
    }
}

/// The level hole of the part, along X; the others are upright.
fn bore_is_level(f: &Face) -> bool {
    let x = turn(X);
    let along: Option<f64> = f.axis.map(|a| (0..3).map(|k| a[k] * x[k]).sum());
    along.is_some_and(|c| c.abs() > 0.9)
}

/// Turned by 40 degrees about (1, 2, 2).
fn turn(v: [f64; 3]) -> [f64; 3] {
    let k = [1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0];
    let (sin, cos) = 40.0_f64.to_radians().sin_cos();
    let along: f64 = (0..3).map(|i| k[i] * v[i]).sum();
    [0, 1, 2].map(|i| {
        let (j, l) = ((i + 1) % 3, (i + 2) % 3);
        v[i] * cos + (k[j] * v[l] - k[l] * v[j]) * sin + k[i] * along * (1.0 - cos)
    })
}

/// Turns the part by 40 degrees about (1, 2, 2) and moves it.
fn lay_askew(b: &mut Brep) {
    let place = |v: [f64; 3]| {
        let v = turn(v);
        [v[0] + 300.0, v[1] - 200.0, v[2] + 50.0]
    };
    for f in &mut b.faces {
        f.normal = turn(f.normal);
        f.axis = f.axis.map(turn);
        f.origin = f.origin.map(place);
        f.vertices.iter_mut().for_each(|v| *v = place(*v));
    }
    for e in &mut b.edges {
        [e.a, e.b, e.mid] = [e.a, e.b, e.mid].map(place);
        e.normals = e.normals.map(|n| n.map(turn));
    }
}

/// The walls that the findings of the rule name, the costly ones only.
fn thin(a: &Analysis) -> Vec<f64> {
    let all = a.report.findings.iter();
    all.filter(|f| f.rule_id == RULE && f.severity == Severity::Costly)
        .map(|f| {
            let text = f.why.measured.as_deref().expect("measured");
            let number = text.trim_start_matches("web ").trim_end_matches(" mm");
            number.parse().expect("a number")
        })
        .collect()
}

/// One thin wall of `want` mm, and no other finding of the rule.
fn one(at: &str, a: &Analysis, want: f64) {
    let walls = thin(a);
    assert_eq!(walls.len(), 1, "{at}: {:?}", a.report.findings);
    assert!((walls[0] - want).abs() < 0.02, "{at}: {walls:?} for {want}");
    let all = a.report.findings.iter().filter(|f| f.rule_id == RULE);
    assert_eq!(all.count(), 1, "{at}");
    assert!(a.score < 100.0, "{at}");
}

fn none(at: &str, a: &Analysis) {
    assert_eq!(thin(a), Vec::<f64>::new(), "{at}: {:?}", a.report.findings);
}

fn block(l: f64, w: f64, h: f64) -> Outside {
    let size = [l, w, h];
    Outside::Block { size, lean: 0.0 }
}

#[test]
fn the_wall_to_a_round_side() {
    let bar = |r| Outside::Round {
        r: [r, r],
        high: 10.0,
    };
    // D6 in a D30 bar: 15 - 11.5 - 3 = 0.50, and in each direction from the middle.
    for turn in [0.0_f64, 0.1, 0.4, 1.0, 2.0, 3.0, 4.5] {
        let at = [11.5 * turn.cos(), 11.5 * turn.sin()];
        one("0.50", &rated(bar(15.0), &[plain(at, 6.0, 10.0)]), 0.5);
    }
    // 15 - 11.02 - 3 = 0.98 and 15 - 10.98 - 3 = 1.02, on the two sides of the limit.
    one(
        "0.98",
        &rated(bar(15.0), &[plain([0.0, 11.02], 6.0, 10.0)]),
        0.98,
    );
    none("1.02", &rated(bar(15.0), &[plain([0.0, 10.98], 6.0, 10.0)]));
    none("4.00", &rated(bar(15.0), &[plain([8.0, 0.0], 6.0, 10.0)]));
    // 20 - 16.2 - 3 = 0.80.
    one(
        "0.80",
        &rated(bar(20.0), &[plain([16.2, 0.0], 6.0, 10.0)]),
        0.8,
    );
}

#[test]
fn the_wall_to_a_conical_side() {
    // R16 at the bottom and R15 at the top, 10 high: least at the top, 15 - 11.5 - 3 = 0.50.
    let r = [16.0, 15.0];
    let cone = Outside::Round { r, high: 10.0 };
    one("0.50", &rated(cone, &[plain([11.5, 0.0], 6.0, 10.0)]), 0.5);
    none("1.50", &rated(cone, &[plain([10.5, 0.0], 6.0, 10.0)]));
}

#[test]
fn the_wall_to_a_leaning_side() {
    // The side leans 10 degrees over 20 mm: 20 tan 10 = 3.527 at the top. There the wall across the
    // hole is 7.2 - 3.527 - 3 = 0.673; at 7.6 it is 1.073.
    let lean = 20.0 * 10.0_f64.to_radians().tan();
    let size = [60.0, 40.0, 20.0];
    let part = |x| {
        rated(
            Outside::Block { size, lean },
            &[plain([x, 20.0], 6.0, 20.0)],
        )
    };
    one("0.67", &part(7.2), 0.673);
    none("1.07", &part(7.6));
    none("6.47", &part(13.0));
}

#[test]
fn the_wall_at_the_end_of_a_slot() {
    // The middle of the end is 5.8 from the side, its radius 5: 0.80. At 6.02 it is 1.02.
    let slot = |x| {
        let cut = Cut::Slot {
            x: [x, 25.8],
            y: 20.0,
            r: 5.0,
        };
        rated(block(60.0, 40.0, 20.0), &[cut])
    };
    let a = slot(5.8);
    one("0.80", &a, 0.8);
    let what = &a
        .report
        .findings
        .iter()
        .find(|f| f.rule_id == RULE)
        .unwrap()
        .what;
    assert!(what.contains(": rounded slot or cut D10.0"), "{what}");
    none("1.02", &slot(6.02));
    // Beside a round side of R30: 30 - 24.2 - 5 = 0.80.
    let r = [30.0, 30.0];
    let cut = Cut::Slot {
        x: [0.0, 24.2],
        y: 0.0,
        r: 5.0,
    };
    one(
        "round",
        &rated(Outside::Round { r, high: 20.0 }, &[cut]),
        0.8,
    );
}

#[test]
fn a_slot_along_a_side_is_not_told_twice() {
    // Its flat wall is 0.80 from the side y = 0, which is MACH-THIN-WALL's; the ends add nothing.
    let cut = Cut::Slot {
        x: [20.0, 40.0],
        y: 5.8,
        r: 5.0,
    };
    let a = rated(block(60.0, 40.0, 20.0), &[cut]);
    none("0.80", &a);
    let wall = a
        .report
        .findings
        .iter()
        .any(|f| f.rule_id == "MACH-THIN-WALL");
    assert!(wall, "{:?}", a.report.findings);
}

#[test]
fn the_wall_between_the_end_of_a_slot_and_a_hole() {
    // The slot ends at 30 + 5 = 35, the hole starts at 38.6 - 3 = 35.6: 0.60, told once.
    let cut = Cut::Slot {
        x: [15.0, 30.0],
        y: 20.0,
        r: 5.0,
    };
    let with = |x| {
        rated(
            block(60.0, 40.0, 20.0),
            &[cut.clone(), plain([x, 20.0], 6.0, 20.0)],
        )
    };
    one("0.60", &with(38.6), 0.6);
    none("2.00", &with(40.0));
}

#[test]
fn the_wall_between_two_holes_that_are_not_parallel() {
    // The axes are 26.5 - 20 = 6.5 apart, both D6: 0.50. At 27.02 it is 1.02.
    let holes = |y| {
        let level = Cut::Level { y, z: 15.0, r: 3.0 };
        rated(
            block(60.0, 40.0, 30.0),
            &[plain([30.0, 20.0], 6.0, 30.0), level],
        )
    };
    let a = holes(26.5);
    one("0.50", &a, 0.5);
    let what = &a
        .report
        .findings
        .iter()
        .find(|f| f.rule_id == RULE)
        .unwrap()
        .what;
    assert!(what.contains("between them"), "{what}");
    none("1.02", &holes(27.02));
}

/// A D5 hole through 10 mm at `x`, 15, that widens to `wide` over the last `deep` mm: a countersink,
/// or a counterbore.
fn widened(x: f64, wide: f64, deep: f64, sunk: bool) -> Cut {
    let mut outline = vec![[0.0, 2.5], [10.0 - deep, 2.5]];
    if !sunk {
        outline.push([10.0 - deep, wide / 2.0]);
    }
    outline.push([10.0, wide / 2.0]);
    Cut::Hole {
        at: [x, 15.0],
        outline,
    }
}

#[test]
fn the_rim_of_a_countersink_beside_a_side() {
    // A 90 degree countersink D10: the rim is 5.5 - 5 = 0.50 from the side, the bore 3.00.
    let at = |x| rated(block(30.0, 30.0, 10.0), &[widened(x, 10.0, 2.5, true)]);
    one("0.50", &at(5.5), 0.5);
    one("0.98", &at(5.98), 0.98);
    none("1.02", &at(6.02));
}

#[test]
fn the_wide_end_of_a_tapered_hole_beside_a_side() {
    // From D6 at the bottom to D10 at the top, 5.5 from the side: 5.5 - 5 = 0.50 at the top.
    let at = |x| {
        let outline = vec![[0.0, 3.0], [10.0, 5.0]];
        let at = [x, 15.0];
        rated(block(30.0, 30.0, 10.0), &[Cut::Hole { at, outline }])
    };
    one("0.50", &at(5.5), 0.5);
    none("1.02", &at(6.02));
}

#[test]
fn the_wall_of_a_counterbore_beside_a_side() {
    let at = |x| rated(block(30.0, 30.0, 10.0), &[widened(x, 10.0, 4.0, false)]);
    one("0.50", &at(5.5), 0.5);
    one("0.98", &at(5.98), 0.98);
    none("1.02", &at(6.02));
    // In a round bar of R15: 15 - 9.5 - 5 = 0.50 at the counterbore, 3.00 at the bore.
    let Cut::Hole { outline, .. } = widened(0.0, 10.0, 4.0, false) else {
        panic!("a hole");
    };
    let bar = Outside::Round {
        r: [15.0, 15.0],
        high: 10.0,
    };
    let cut = Cut::Hole {
        at: [9.5, 0.0],
        outline,
    };
    one("round", &rated(bar, &[cut]), 0.5);
}

#[test]
fn the_rims_of_two_holes() {
    // Two countersinks D10: 10.5 apart 0.50 between the rims, 11.02 apart 1.02; the bores 5.5.
    // A countersink and a counterbore meet at the top: the same numbers.
    for other in [true, false] {
        let pair = |apart: f64| {
            let cuts = [
                widened(12.0, 10.0, 2.5, true),
                widened(12.0 + apart, 10.0, 2.5, other),
            ];
            rated(block(40.0, 30.0, 10.0), &cuts)
        };
        one("0.50", &pair(10.5), 0.5);
        one("0.98", &pair(10.98), 0.98);
        none("1.02", &pair(11.02));
    }
}

#[test]
fn a_wall_that_cannot_be_measured_is_said() {
    let size = [60.0, 40.0, 10.0];
    let at = |x| rated(Outside::FreeSide { size }, &[plain([x, 20.0], 6.0, 10.0)]);
    let a = at(3.5);
    none("free", &a);
    assert_eq!(a.not_measured.len(), 1, "{:?}", a.not_measured);
    let said = &a.not_measured[0];
    assert!(said.contains("D6.0") && said.contains("0.50 mm"), "{said}");
    assert!(a.summary.contains(said.as_str()), "{}", a.summary);
    // Far from it there is nothing to say; a measured side is no such place.
    assert!(at(30.0).not_measured.is_empty());
    let flat = rated(block(60.0, 40.0, 10.0), &[plain([3.5, 20.0], 6.0, 10.0)]);
    assert!(flat.not_measured.is_empty(), "{:?}", flat.not_measured);
}
