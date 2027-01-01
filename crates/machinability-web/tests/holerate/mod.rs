//! Rates the parts of `holepart` for the tests of MACH-HOLE-EDGE and reads the walls that it names.
//! Provenance: our own tests.

use crate::holepart::{Cut, Outside, part};
use crate::stepgen::Z;
use findings::Severity;
use machinability::brep::{Brep, Edge, Face};
use machinability::{Analysis, Settings, analyze};
use machinability_web::step;
use std::collections::BTreeSet;

pub const RULE: &str = "MACH-HOLE-EDGE";

/// The findings of the part as it is.
pub fn plainly(outside: Outside, cuts: &[Cut]) -> Analysis {
    plain_text(&part(outside, cuts))
}

/// The same for a part that is STEP text already.
pub fn plain_text(text: &str) -> Analysis {
    let brep = step::read(text).expect("the part reads");
    assert!(brep.volume > 0.0);
    rate(&brep)
}

fn rate(b: &Brep) -> Analysis {
    analyze("part", b, &Settings::default()).expect("the part is analysed")
}

/// The findings of the part, the same ones when it lies at an odd angle far from the origin and its
/// round walls are in two halves, as many CAD programs write them.
pub fn rated(outside: Outside, cuts: &[Cut]) -> Analysis {
    rated_text(&part(outside, cuts))
}

pub fn rated_text(text: &str) -> Analysis {
    let [here, there] = both(text);
    let (a, b) = (thin(&here), thin(&there));
    assert_eq!(a.len(), b.len(), "at an angle: {a:?} {b:?}");
    let same = a.iter().zip(&b).all(|(x, y)| (x - y).abs() < 0.011);
    assert!(same, "at an angle: {a:?} {b:?}");
    assert_eq!(here.not_measured.len(), there.not_measured.len());
    here
}

/// The part as it is, and turned and in halves.
pub fn both(text: &str) -> [Analysis; 2] {
    let mut brep = step::read(text).expect("the part reads");
    assert!(brep.volume > 0.0);
    let here = rate(&brep);
    lay_askew(&mut brep);
    halve(&mut brep);
    [here, rate(&brep)]
}

/// The part as it is, turned and in halves, and both once more as seen in a mirror.
pub fn four_ways(text: &str) -> [Analysis; 4] {
    let mut brep = step::read(text).expect("the part reads");
    mirror(&mut brep);
    let there = rate(&brep);
    lay_askew(&mut brep);
    halve(&mut brep);
    let [a, b] = both(text);
    [a, b, there, rate(&brep)]
}

/// The part as seen in a mirror at x = 0.
fn mirror(b: &mut Brep) {
    let turned = |v: &mut [f64; 3]| v[0] = -v[0];
    for f in &mut b.faces {
        f.vertices.iter_mut().for_each(turned);
        f.triangles.iter_mut().for_each(|t| t.swap(1, 2));
        turned(&mut f.normal);
        f.axis.iter_mut().chain(&mut f.origin).for_each(turned);
    }
    for e in &mut b.edges {
        let ends = [&mut e.a, &mut e.b, &mut e.mid].into_iter();
        ends.chain(e.normals.iter_mut().flatten()).for_each(turned);
    }
}

/// The part turned and in halves only.
pub fn askew_text(text: &str) -> Analysis {
    let mut brep = step::read(text).expect("the part reads");
    assert!(brep.volume > 0.0);
    lay_askew(&mut brep);
    halve(&mut brep);
    rate(&brep)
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
        let (middle, up) = (mean(f, &all), f.axis.unwrap_or(turn(Z)));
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
        let far = |a: [f64; 3], b: [f64; 3]| {
            dot(
                [0, 1, 2].map(|k| a[k] - b[k]),
                [0, 1, 2].map(|k| a[k] - b[k]),
            )
        };
        // The middle of an edge has to lie on the half that the edge bounds.
        let moved = |e: &Edge, f: &Face| {
            // On the edge: as deep along the axis as its middle, where the half has such a point.
            let deep = |p: &[f64; 3]| (dot(*p, up) - dot(e.mid, up)).abs() < 1e-6;
            let level: Vec<[f64; 3]> = f.vertices.iter().copied().filter(deep).collect();
            let on = if level.is_empty() {
                f.vertices.clone()
            } else {
                level
            }
            .into_iter();
            let near = on.min_by(|p, q| far(*p, e.mid).total_cmp(&far(*q, e.mid)));
            near.filter(|p| far(*p, e.mid) > 1e-6)
        };
        let mut more: Vec<Edge> = Vec::new();
        for e in b.edges.iter_mut().filter(|e| e.faces.contains(&i)) {
            let faces = e.faces.iter().map(|x| if *x == i { new } else { *x });
            let mut other = Edge {
                faces: faces.collect(),
                ..e.clone()
            };
            for (e, f) in [(&mut other, &b.faces[new]), (&mut *e, &b.faces[i])] {
                if let Some(mid) = moved(e, f) {
                    (e.mid, e.normals) = (mid, None);
                }
            }
            more.push(other);
        }
        // The seam runs between the two points of both halves that are farthest apart along the axis.
        let shared = b.faces[i].vertices.iter().copied();
        let shared: Vec<[f64; 3]> = shared
            .filter(|p| b.faces[new].vertices.iter().any(|q| far(*p, *q) < 1e-12))
            .collect();
        let up = |p: &[f64; 3]| dot(*p, up);
        let low = shared
            .iter()
            .copied()
            .min_by(|p, q| up(p).total_cmp(&up(q)));
        let high = shared
            .iter()
            .copied()
            .max_by(|p, q| up(p).total_cmp(&up(q)));
        if let (Some(low), Some(high)) = (low, high) {
            more.push(Edge {
                faces: vec![i, new],
                line: true,
                a: low,
                b: high,
                mid: [0, 1, 2].map(|k| (low[k] + high[k]) / 2.0),
                normals: None,
            });
        }
        b.edges.extend(more);
    }
    // An edge that was given to both halves of both its faces: only halves that meet keep it.
    let faces = &b.faces;
    let meet = |x: usize, y: usize| {
        let near = |p: &[f64; 3], q: &[f64; 3]| (0..3).all(|k| (p[k] - q[k]).abs() < 1e-6);
        let on = |p: &&[f64; 3]| faces[y].vertices.iter().any(|q| near(p, q));
        x == y || faces[x].vertices.iter().filter(on).take(2).count() == 2
    };
    b.edges.retain(|e| match e.faces[..] {
        [x, y] => meet(x, y),
        _ => true,
    });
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
pub fn thin(a: &Analysis) -> Vec<f64> {
    let all = a.report.findings.iter();
    all.filter(|f| f.rule_id == RULE && f.severity == Severity::Costly)
        .map(|f| {
            let text = f.why.measured.as_deref().expect("measured");
            let number = text.trim_start_matches("web ").trim_end_matches(" mm");
            number.parse().expect("a number")
        })
        .collect()
}

/// The numbers in the sentences about walls that are not measured.
pub fn numbers(a: &Analysis) -> Vec<f64> {
    let number = |text: &String| {
        let about = text.split("about ").nth(1).expect("about how much");
        let first = about.split(' ').next().expect("a number");
        first.parse().expect("a number")
    };
    a.not_measured.iter().map(number).collect()
}

/// One thin wall of `want` mm, and no other finding of the rule.
pub fn one(at: &str, a: &Analysis, want: f64) {
    let walls = thin(a);
    assert_eq!(walls.len(), 1, "{at}: {:?}", a.report.findings);
    assert!((walls[0] - want).abs() < 0.02, "{at}: {walls:?} for {want}");
    let all = a.report.findings.iter().filter(|f| f.rule_id == RULE);
    assert_eq!(all.count(), 1, "{at}");
    assert!(a.score < 100.0, "{at}");
}

pub fn none(at: &str, a: &Analysis) {
    assert_eq!(thin(a), Vec::<f64>::new(), "{at}: {:?}", a.report.findings);
}

pub fn block(l: f64, w: f64, h: f64) -> Outside {
    let size = [l, w, h];
    Outside::Block { size, lean: 0.0 }
}

pub fn bar(r: f64, high: f64) -> Outside {
    Outside::Round { r: [r, r], high }
}
