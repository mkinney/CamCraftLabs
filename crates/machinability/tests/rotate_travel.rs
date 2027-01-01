//! How to rotate a part when the machine is small (CamCraftLabs#1642): no hint names a side with which the
//! part is larger than the machine travel. The limits are tried on each axis just under, at and over, and
//! then many parts, each laid on its six sides, are held against a judge that measures the rotated part
//! itself (common/laid.rs).
//! Provenance: our own geometry.

#[path = "common/cells.rs"]
mod cells;
mod common;
#[path = "common/laid.rs"]
mod laid;
#[path = "common/pocket.rs"]
mod pocket;
#[path = "common/shapes.rs"]
mod shapes;

use laid::{from, stops, untrue, upright};
use machinability::brep::Brep;
use machinability::geom::{V, cross, sub};
use machinability::rotate::rate;
use machinability::settings::six_axes;
use machinability::{Analysis, Settings, reader};
use pocket::Pocket;
use serde_json::json;
use std::sync::atomic::{AtomicUsize, Ordering};

const LEFT: V = [-1.0, 0.0, 0.0];

/// The part made longer by `more` mm: its lowest corners along the axis `k` go down.
fn longer(mut b: Brep, k: usize, more: f64) -> Brep {
    let low = b.bbox().0[k];
    let to = |v: &mut V| {
        if v[k] < low + 1e-6 {
            v[k] -= more;
        }
    };
    for f in &mut b.faces {
        f.vertices.iter_mut().for_each(to);
        if let Some(o) = &mut f.origin {
            to(o);
        }
        let of = |t: &[usize; 3]| {
            let [p, q, r] = t.map(|i| f.vertices[i]);
            let across = cross(sub(q, p), sub(r, p));
            across.iter().map(|x| x * x).sum::<f64>().sqrt() / 2.0
        };
        if f.kind == "plane" {
            f.area = f.triangles.iter().map(of).sum();
        }
    }
    for e in &mut b.edges {
        for p in [&mut e.a, &mut e.b, &mut e.mid] {
            to(p);
        }
    }
    b
}

/// A bar of 60 x 80 mm, `long` mm long, with a rounded pocket in its upper end.
fn bar(long: f64) -> Brep {
    let end = pocket::part(Pocket {
        rc: 4.0,
        r: 2.0,
        ..pocket::WIDE
    });
    longer(end, 2, long - 28.0)
}

fn with(travel: V) -> Settings {
    Settings {
        travel: Some(travel),
        ..Settings::default()
    }
}

/// The hint for the part, held against the judge.
fn said(b: &Brep, s: &Settings) -> (Analysis, String) {
    let a = rate("part", b, s).expect("rate");
    let hint = json!(a.rotate);
    let bad = untrue(b, &from(b, &six_axes()[..1], s), &hint, s);
    assert_eq!(bad, Vec::<String>::new());
    let text = hint["text"].as_str().unwrap_or_default().to_string();
    (a, text)
}

/// The bar lies with its pocket to the right, so it must stand on its other end. Its length is then along
/// Z, and for X and Y the pocket is in its long side. 0.01 mm over the travel is over.
#[test]
fn a_part_just_over_the_travel_is_not_rotated_into_it() {
    let end = upright(&bar(350.0), LEFT);
    let block = pocket::part(Pocket {
        rc: 4.0,
        r: 2.0,
        ..pocket::WIDE
    });
    // The block is 80 mm long.
    let side = upright(&longer(block, 1, 270.0), LEFT);
    let limits = [
        ("Z", &end, [500.0, 400.0, 0.0]),
        ("X", &side, [0.0, 100.0, 500.0]),
        ("Y", &side, [100.0, 0.0, 500.0]),
    ];
    for (axis, b, travel) in limits {
        for over in [-10.0, -0.01, 0.0, 0.01, 150.0] {
            let travel = travel.map(|x| if x == 0.0 { 350.0 - over } else { x });
            let (a, text) = said(b, &with(travel));
            assert!(stops(&a), "{axis} {over}");
            let made = "Rotate the part: right side up. Then it can be made in one setup (";
            assert_eq!(text.starts_with(made), over <= 0.0, "{axis} {over}: {text}");
            assert_eq!(text.contains("can be made"), over <= 0.0, "{axis}: {text}");
        }
    }
}

/// The example of the review: 498 mm high in 350 mm of Z.
#[test]
fn the_sides_that_are_too_large_are_named() {
    let b = upright(&bar(498.0), LEFT);
    let (a, text) = said(&b, &with([500.0, 400.0, 350.0]));
    let start = "No single way up helps. The part is larger than the machine travel with this side up: \
                 right, left. Out of reach from the other sides: faces ";
    assert!(text.starts_with(start), "{text}");
    let hint = a.rotate.expect("hint");
    assert_eq!(hint.no_fit, ["right", "left"]);
    assert!(hint.complete && !hint.made && hint.directions.is_empty());
}

/// The same limit for a part that is drawn upright: the check from the top says that it cannot be made so,
/// and which way up it can.
#[test]
fn a_part_that_is_drawn_too_high_cannot_be_made_from_the_top() {
    let s = with([500.0, 400.0, 350.0]);
    let block = |high: f64| cells::joined(&[[[0.0; 3], [60.0, 80.0, high]]]);
    let (a, text) = said(&block(350.0), &s);
    assert!(!stops(&a) && text.is_empty(), "{} {text}", a.verdict);
    let (a, text) = said(&block(350.01), &s);
    assert!(stops(&a), "{}", a.verdict);
    let all = a.report.findings.iter();
    let what: Vec<&str> = all
        .filter(|f| f.rule_id.starts_with("MACH-") && f.rule_id.ends_with("TRAVEL"))
        .map(|f| f.what.as_str())
        .collect();
    assert_eq!(what.len(), 1, "{what:?}");
    let up = "the machine travel (500.0, 400.0, 350.0) mm with this side up: top";
    assert!(what[0].ends_with(up), "{what:?}");
    assert!(text.starts_with("Rotate the part: "), "{text}");
    assert!(text.contains("can be made in one setup"), "{text}");
    // With all six sides to choose from, the check takes one that fits.
    let six = from(&block(498.0), &six_axes(), &s);
    assert!(!stops(&six), "{}", six.verdict);
    assert_eq!(six.setup_directions.len(), 1);
    assert_ne!(six.setup_directions, ["top"]);
}

#[test]
fn a_part_that_fits_no_way_up_says_so() {
    for b in [bar(498.0), upright(&bar(498.0), LEFT)] {
        for travel in [[400.0, 300.0, 350.0], [500.0, 70.0, 50.0]] {
            let (a, text) = said(&b, &with(travel));
            assert!(stops(&a));
            let want = "The part is larger than the machine travel with any side up.";
            assert_eq!(text, want);
        }
    }
}

/// Two shelves over each other, each half under the other, and a pocket with sharp corners in the top. Only
/// the top and the bottom fit up, and they were tried: the text says what stays out of reach and what stops
/// the part besides.
#[test]
fn what_stops_the_part_is_named_when_only_two_opposite_sides_fit() {
    let b = cells::joined(&[
        [[20.0, 0.0, 0.0], [100.0, 40.0, 10.0]],
        [[0.0, 0.0, 20.0], [60.0, 40.0, 30.0]],
        [[0.0, 40.0, 0.0], [100.0, 60.0, 20.0]],
        [[0.0, 40.0, 20.0], [20.0, 60.0, 30.0]],
        [[50.0, 40.0, 20.0], [100.0, 60.0, 30.0]],
        [[20.0, 40.0, 20.0], [50.0, 45.0, 30.0]],
        [[20.0, 55.0, 20.0], [50.0, 60.0, 30.0]],
    ]);
    let (a, text) = said(&b, &with([100.0, 60.0, 30.0]));
    assert!(stops(&a));
    let hint = a.rotate.expect("hint");
    assert_eq!(hint.no_fit, ["right", "left", "back", "front"]);
    assert!(!hint.faces.is_empty(), "{text}");
    let why =
        "With all the other sides, too, the part cannot be made as designed: Sharp inside corner.";
    assert!(text.ends_with(why), "{text}");
}

/// A check from the right, the left, the back or the front says the same as one from the top of the part
/// that is really rotated so. `no_clamp` has no two parallel sides, so its stock lies another way with
/// another side up: from the front it was "impossible", and really rotated "easy".
#[test]
fn a_side_rates_as_the_part_that_is_really_rotated() {
    let s = Settings::default();
    let rules = |a: &Analysis| {
        let all = a.report.findings.iter();
        let mut all: Vec<_> = all.map(|f| (f.rule_id.clone(), f.severity as u8)).collect();
        all.sort();
        all
    };
    let stored = parts(0).into_iter().enumerate();
    let some = stored.filter(|(n, (name, _))| n % 6 == 0 || name.starts_with("no_clamp"));
    for (_, (name, b)) in some {
        // Laid another way first: then the side that is up is not the one of the file.
        for b in [upright(&b, [0.0, 1.0, 0.0]), b] {
            for pair in six_axes()[2..].chunks(2) {
                for ups in [&pair[..1], &pair[1..], pair] {
                    let there = from(&b, ups, &s);
                    let real = from(&upright(&b, ups[0]), &six_axes()[..ups.len()], &s);
                    assert_eq!(there.verdict, real.verdict, "{name} {ups:?}");
                    assert_eq!(rules(&there), rules(&real), "{name} {ups:?}");
                }
            }
        }
    }
}

/// The parts for the judge: stored ones, and made-up ones by their number.
fn parts(made_up: usize) -> Vec<(String, Brep)> {
    let dir = std::env::var("MACHINABILITY_PARTS");
    let dirs = [Some(common::data("parts")), dir.ok()];
    let files = dirs.into_iter().flatten().flat_map(std::fs::read_dir);
    let mut paths: Vec<_> = files.flatten().flatten().map(|f| f.path()).collect();
    paths.retain(|p| p.to_string_lossy().ends_with(".brep.json"));
    paths.sort();
    let load = |p: &std::path::PathBuf| {
        let name = p.file_name().unwrap_or_default().to_string_lossy();
        let b = reader::load(&p.to_string_lossy()).expect("load");
        (name.into_owned(), b)
    };
    let stored = paths.iter().map(load);
    let own = (0..made_up).map(|n| (format!("made-up {n}"), made_up_part(n)));
    stored.chain(own).collect()
}

/// A block with a rounded pocket, long on one axis; or a block with one to three slots in its sides.
fn made_up_part(n: usize) -> Brep {
    let mut seed = n as u64 + 1;
    let mut next = |lo: f64, hi: f64| {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        lo + (hi - lo) * (seed >> 40) as f64 / (1u64 << 24) as f64
    };
    if !n.is_multiple_of(3) {
        let b = pocket::part(Pocket {
            a: next(15.0, 60.0),
            b: next(15.0, 60.0),
            deep: next(4.0, 12.0),
            r: 2.0,
            rc: next(3.5, 6.0),
            slope: 0.0,
        });
        return longer(b, n % 9 / 3, next(0.0, 400.0));
    }
    let size = [next(40.0, 300.0), next(40.0, 150.0), next(30.0, 90.0)];
    let mut lines = size.map(|x| vec![0.0, x]);
    // A slot through the part along the axis `i`, open to one side of the axis `k`.
    let slots: Vec<cells::Box3> = (0..1 + n / 3 % 3)
        .map(|_| {
            let (k, is_high) = (next(0.0, 2.99) as usize, next(0.0, 1.0) > 0.5);
            let j = (k + 1) % 3;
            let (mut lo, mut hi) = ([0.0; 3], size);
            let (deep, wide) = (size[k] * next(0.1, 0.3), size[j] * next(0.3, 0.5));
            lo[j] = size[j] * next(0.1, 0.4);
            hi[j] = lo[j] + wide;
            if is_high {
                lo[k] = size[k] - deep;
            } else {
                hi[k] = deep;
            }
            [lo, hi]
        })
        .collect();
    for s in &slots {
        (0..3).for_each(|k| lines[k].extend([s[0][k], s[1][k]]));
    }
    for x in &mut lines {
        x.sort_by(f64::total_cmp);
        x.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    }
    let mut left = Vec::new();
    for x in lines[0].windows(2) {
        for y in lines[1].windows(2) {
            for z in lines[2].windows(2) {
                let mid = [x, y, z].map(|w| (w[0] + w[1]) / 2.0);
                let within = |s: &cells::Box3| (0..3).all(|k| s[0][k] < mid[k] && mid[k] < s[1][k]);
                if !slots.iter().any(within) {
                    left.push([[x[0], y[0], z[0]], [x[1], y[1], z[1]]]);
                }
            }
        }
    }
    cells::joined(&left)
}

/// Travels for a part of these sizes, from too small to large, some of them exactly at a size of it.
fn travels(b: &Brep) -> Vec<V> {
    let (lo, hi) = b.bbox();
    let mut size = [0, 1, 2].map(|k| hi[k] - lo[k]);
    size.sort_by(f64::total_cmp);
    let [thin, wide, long] = size;
    vec![
        [long - 0.01, wide, wide],
        [long, wide, thin],
        [wide + 1.0, long + 1.0, wide - 0.01],
        [long, long, wide],
        [long * 1.2, long * 1.2, long - 0.01],
        [wide + 0.01, wide + 0.01, long],
        [long * 3.0, long * 3.0, long * 3.0],
    ]
}

/// Holds each hint against the judge, `at_once` parts at the same time: how many there are, and what is not
/// true in them. `lays` gives the sides that part `n` is laid on, and `is_tried` whether it gets a travel.
fn judged(
    (made_up, at_once): (usize, usize),
    lays: impl Fn(usize) -> Vec<usize> + Sync,
    is_tried: impl Fn(usize, usize) -> bool + Sync,
) -> (usize, Vec<String>) {
    let (parts, next, count) = (parts(made_up), AtomicUsize::new(0), AtomicUsize::new(0));
    let of_part = |n: usize, (name, b): &(String, Brep)| {
        let mut found = Vec::new();
        for side in lays(n) {
            let up = six_axes()[side];
            let b = upright(b, up);
            let all = travels(&b).into_iter().enumerate();
            for (_, travel) in all.filter(|(k, _)| is_tried(n, *k)) {
                let s = with(travel);
                let a = from(&b, &six_axes()[..1], &s);
                let hint = json!(rate("part", &b, &s).expect("rate").rotate);
                let bad = untrue(&b, &a, &hint, &s);
                found.extend(bad.iter().map(|t| format!("{name} {up:?} {travel:?}: {t}")));
                count.fetch_add(1, Ordering::Relaxed);
            }
        }
        found
    };
    let work = || {
        let mut found = Vec::new();
        loop {
            let n = next.fetch_add(1, Ordering::Relaxed);
            let Some(p) = parts.get(n) else {
                return found;
            };
            found.extend(of_part(n, p));
        }
    };
    let found = std::thread::scope(|threads| {
        let all: Vec<_> = (0..at_once).map(|_| threads.spawn(work)).collect();
        let done = all.into_iter().map(|t| t.join().expect("a part"));
        done.flatten().collect()
    });
    println!("{} parts", parts.len());
    (count.into_inner(), found)
}

#[test]
fn every_hint_with_a_travel_is_true() {
    // Every third stored part and all that are made up, on one side with one travel each.
    let lays = |n: usize| {
        if n < 31 && !n.is_multiple_of(3) {
            vec![]
        } else {
            vec![n % 6]
        }
    };
    let (count, found) = judged((30, 4), lays, |n, k| n % 7 == k);
    assert_eq!(found, Vec::<String>::new());
    assert!(count > 40);
}

/// The same for 130 made-up parts and the B-rep facts of a folder, on all six sides:
/// `MACHINABILITY_PARTS=<folder> cargo test --release --test rotate_travel -- --ignored --nocapture`.
#[test]
#[ignore = "takes minutes"]
fn every_hint_for_many_parts_with_a_travel_is_true() {
    let (count, found) = judged((130, 9), |_| (0..6).collect(), |_, _| true);
    println!("{count} cases, {} not true", found.len());
    assert_eq!(found, Vec::<String>::new());
}
