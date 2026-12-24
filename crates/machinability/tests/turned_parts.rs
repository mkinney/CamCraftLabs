//! The rating does not depend on how a part is turned about the vertical axis of its setup
//! (CamCraftLabs#1212): the same rules, severities and scores, with every place where the part
//! has it. Before, the stock block, the sides of the tool and the angles of the faces lay along the
//! axes of the file, and a part drawn at an angle could get a false "cannot be made".

#[path = "common/cells.rs"]
mod cells;
mod common;
#[path = "common/shapes.rs"]
mod shapes;

use cells::{at, joined};
use common::{data, six_sides, transform};
use machinability::brep::Brep;
use machinability::geom::{V, len, sub};
use machinability::rules::p3;
use machinability::{Analysis, Settings, analyze, holefix, reader};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Every part of data/machinability and data/mold that is stored as the reader's JSON.
fn stored() -> Vec<PathBuf> {
    let mut folders = vec![PathBuf::from(data("")), PathBuf::from(data("../mold"))];
    let mut out = Vec::new();
    while let Some(folder) = folders.pop() {
        for e in std::fs::read_dir(&folder).expect("a folder of data") {
            let path = e.expect("entry").path();
            if path.is_dir() {
                folders.push(path);
            } else if path.to_string_lossy().ends_with(".brep.json") {
                out.push(path);
            }
        }
    }
    out.sort();
    assert!(out.len() > 150, "{}", out.len());
    out
}

fn load(path: &Path) -> Brep {
    reader::load(&path.to_string_lossy()).expect("load")
}

/// A turn about the axis `axis` (0 to 2).
fn turn(axis: usize, degrees: f64) -> impl Fn(V) -> V + Copy {
    let (s, c) = degrees.to_radians().sin_cos();
    let (i, j) = ((axis + 1) % 3, (axis + 2) % 3);
    move |v: V| {
        let mut out = v;
        out[i] = v[i] * c - v[j] * s;
        out[j] = v[i] * s + v[j] * c;
        out
    }
}

/// The rule and severity of each finding. Not the faces: of two equal holes or walls, which one is
/// named first can turn on the last digit of a coordinate.
fn found(a: &Analysis) -> Vec<String> {
    let findings = a.report.findings.iter();
    let mut all: Vec<String> = findings
        .map(|f| format!("{} {:?}", f.rule_id, f.severity))
        .collect();
    all.sort();
    all
}

/// What differs between the rating of the part and of the part turned.
fn differs(name: &str, b: &Brep, s: &Settings, (axis, angles): (usize, &[f64])) -> Vec<String> {
    let straight = analyze(name, b, s).expect("analyze");
    let mut out = Vec::new();
    for &degrees in angles {
        let to = turn(axis, degrees);
        let a = analyze(name, &transform(b, to, false), s).expect("analyze");
        let (was, is) = (found(&straight), found(&a));
        if was != is || (straight.score - a.score).abs() > 0.05 {
            let (x, y) = (straight.score, a.score);
            out.push(format!(
                "{name} at {degrees}: {x:.2} {was:?}, then {y:.2} {is:?}"
            ));
        }
    }
    out
}

/// The stored parts through `check`, on a few threads.
fn each_stored(check: impl Fn(&str, &Brep) -> Vec<String> + Sync) {
    let (parts, next, fails) = (stored(), AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while let Some(path) = parts.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let name = path.file_name().expect("a name").to_string_lossy();
                    let new = check(&name, &load(path));
                    fails.lock().expect("no panic").extend(new);
                }
            });
        }
    });
    let fails = fails.into_inner().expect("no panic");
    assert!(fails.is_empty(), "{}\n{}", fails.len(), fails.join("\n"));
}

#[test]
fn a_stored_part_rates_the_same_at_each_angle() {
    let s = Settings::default();
    each_stored(|name, b| differs(name, b, &s, (2, &[30.0, 45.0])));
}

/// The sides that the tool comes from are those of the part. One angle: this is the slow setting.
#[test]
fn a_stored_part_rates_the_same_at_an_angle_from_six_sides() {
    let s = six_sides();
    each_stored(|name, b| differs(name, b, &s, (2, &[30.0])));
}

/// The parts of the review of #1208, finding 1, and an angle that no cutter has.
#[test]
fn a_strip_and_a_t_at_an_angle_can_be_made() {
    let strip = joined(&[at((100., 2., 20.), (0., 0., 0.))]);
    let head = at((60., 40., 25.), (0., 0., 12.));
    let tee = joined(&[at((30., 40., 12.), (0., 0., 0.)), head]);
    let top = Settings::default();
    for (name, b) in [("strip", &strip), ("tee", &tee)] {
        for s in [&top, &six_sides()] {
            let a = analyze(name, b, s).expect("analyze");
            let hold = |f: &String| f.starts_with("MACH-HOLD");
            assert!(!found(&a).iter().any(hold), "{name}: {:?}", found(&a));
            let angles = [7.0, 17.0, 30.0, 45.0, 60.0, 90.0];
            assert_eq!(differs(name, b, s, (2, &angles)), [""; 0]);
        }
    }
    let a = analyze("strip", &strip, &top).expect("analyze");
    assert!((a.score - 92.0).abs() < 0.05, "{}", a.score);
}

/// With the tool from one side only, the vertical axis of the setup is that side's.
#[test]
fn a_part_on_its_side_rates_the_same_at_each_angle() {
    for (axis, d) in [(0, [1.0, 0.0, 0.0]), (1, [0.0, -1.0, 0.0])] {
        let s = Settings {
            directions: vec![d],
            ..Settings::default()
        };
        for name in ["three_setups", "sheet_holes_channel", "compound_angle"] {
            let b = load(Path::new(&data(&format!("parts/{name}.brep.json"))));
            assert_eq!(differs(name, &b, &s, (axis, &[17.0, 45.0])), [""; 0]);
        }
    }
}

/// The marks, the directions, the holes and the words name the places of the part as it lies in the
/// file, and the sides those of the part.
#[test]
fn the_places_are_those_of_the_file() {
    let to = turn(2, 30.0);
    let (mut texts, mut other) = (0, 0);
    for name in ["machinability_demo", "three_setups", "through_holes"] {
        let b = load(Path::new(&data(&format!("parts/{name}.brep.json"))));
        let straight = analyze(name, &b, &six_sides()).expect("analyze");
        let a = analyze(name, &transform(&b, to, false), &six_sides()).expect("analyze");
        assert_eq!(a.setup_directions, straight.setup_directions, "{name}");
        for (p, q) in straight.setup_plan.iter().zip(&a.setup_plan) {
            assert!(len(sub(to(p.direction), q.direction)) < 1e-6, "{name}");
        }
        for (p, q) in straight.tapped.iter().zip(&a.tapped) {
            for (h, g) in p.holes.iter().zip(&q.holes) {
                assert!(len(sub(to(h.at), g.at)) < 1e-6, "{name}");
            }
        }
        for (m, f) in straight.marks.iter().zip(&straight.report.findings) {
            let mut turned = a.marks.iter().zip(&a.report.findings);
            let same = turned.find(|(n, g)| (&g.rule_id, &n.faces) == (&f.rule_id, &m.faces));
            // Of two equal holes over an edge, the other one can be the one named.
            let Some((n, g)) = same else {
                other += 1;
                continue;
            };
            assert!(len(sub(to(m.at), n.at)) < 1e-6, "{name}: {}", f.what);
            let detail = |f: &findings::Finding| f.location.detail.clone().unwrap_or_default();
            if detail(f).contains(&p3(m.at)) {
                assert!(detail(g).contains(&p3(n.at)), "{name}: {} {n:?}", detail(g));
                texts += 1;
            }
        }
    }
    assert!(texts > 10 && other < 3, "{texts} {other}");
}

/// A round part has no sides: a flat on it that is not small, or the pocket in it, says how it lies.
#[test]
fn round_parts_rate_the_same_at_each_angle() {
    let parts = [
        ("disc", shapes::disc(40.0, 10.0)),
        ("a flat", shapes::flats(40.0, 40.0, 40.0, (1, 60.0))),
        ("two flats", shapes::flats(40.0, 40.0, 20.0, (2, 60.0))),
        ("a slot", shapes::slotted(40.0, 40.0, 20.0)),
        ("a knob", shapes::knob(40.0, 20.0, 0.0)),
    ];
    for (name, b) in &parts {
        for s in [&Settings::default(), &six_sides()] {
            assert_eq!(differs(name, b, s, (2, &[17.0, 30.0, 45.0])), [""; 0]);
        }
    }
}

/// The fixes read the part as it lies in the file, and offer the same.
#[test]
fn the_fixes_are_the_same_at_an_angle() {
    let mut seen = Vec::new();
    for name in ["parts/edge_round", "fixes/deep_groove", "parts/deep_slot"] {
        let b = load(Path::new(&data(&format!("{name}.brep.json"))));
        for s in [&Settings::default(), &six_sides()] {
            let offers = |b: &Brep| {
                let a = analyze(name, b, s).expect("analyze");
                let all = holefix::offers(b, &a, s);
                let mut all: Vec<_> = all
                    .iter()
                    .map(|o| format!("{:?} {} {}", o.action, o.ok, o.text))
                    .collect();
                all.sort();
                all
            };
            let straight = offers(&b);
            for degrees in [17.0, 45.0] {
                let turned = offers(&transform(&b, turn(2, degrees), false));
                assert_eq!(straight, turned, "{name} at {degrees}");
            }
            seen.extend(straight);
        }
    }
    for action in ["Chamfer true", "Widen true"] {
        assert!(seen.iter().any(|o| o.starts_with(action)), "{seen:?}");
    }
}
