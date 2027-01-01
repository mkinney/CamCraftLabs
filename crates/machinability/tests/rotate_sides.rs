//! A part that no single way up makes (CamCraftLabs#1642): the sides that the hint names are checked on
//! their own and are a smallest set, and the hint says when the part still cannot be made, and why. Then
//! every hint for the stored parts, each laid on its six sides, is held against the check itself.
//! Provenance: our own geometry.

#[path = "common/cells.rs"]
mod cells;
mod common;
#[path = "common/laid.rs"]
mod laid;
#[path = "common/shapes.rs"]
mod shapes;

use laid::{from, stops, untrue, upright};
use machinability::brep::Brep;
use machinability::rotate::rate;
use machinability::settings::{parse_directions, six_axes};
use machinability::{Settings, near, reader};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

fn hint(b: &Brep, s: &Settings) -> Value {
    json!(rate("part", b, s).expect("rate").rotate)
}

fn stored(name: &str) -> Brep {
    let path = common::data(&format!("parts/{name}.brep.json"));
    reader::load(&path).expect("load")
}

#[test]
fn a_part_that_no_set_of_sides_makes_says_so_and_why() {
    // Two pockets with sharp corners.
    let pockets = [
        [[20.0, 20.0, 50.0], [40.0, 40.0, 60.0]],
        [[50.0, 20.0, 15.0], [60.0, 40.0, 35.0]],
    ];
    let b = cells::without([60.0; 3], &pockets);
    let s = Settings::default();
    assert!(stops(&from(&b, &six_axes(), &s)));
    let hint = hint(&b, &s);
    let text = hint["text"].as_str().expect("text");
    assert_eq!(
        text,
        "No single way up helps. It can be made with a setup from each of these sides: top, right \
         (costly, but possible; 2 setups: top, right; 1 or 2 with 4 or 5 axes; sinker EDM for sharp \
         inside corners)."
    );
}

#[test]
fn the_sides_that_are_named_make_the_part_and_no_fewer_do() {
    let s = Settings::default();
    let b = stored("cross_holes");
    // Its top to the right, and its top to the front: three sides were named, or two that do not make it.
    for up in [[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] {
        let b = upright(&b, up);
        let hint = hint(&b, &s);
        let set = hint["needs"]["directions"].as_str().unwrap_or_default();
        let set = parse_directions(set).expect("directions");
        assert_eq!(set.len(), 2, "{hint}");
        assert!(!stops(&from(&b, &set, &s)), "{hint}");
        let a = from(&b, &six_axes()[..1], &s);
        assert_eq!(untrue(&b, &a, &hint, &s), Vec::<String>::new());
    }
}

/// A cup that nothing holds with a setup from the top, the bottom or both, but five sides make it: a quick look
/// rules out the sets that cannot hold it, so the hint finds the one that does. A ring that nothing holds from
/// any side, and that a tool reaches from the top: there is nothing to say, and no "not every way was tried".
#[test]
fn a_part_that_is_hard_to_hold_gets_the_sides_that_hold_it() {
    let s = Settings::default();
    let cup = stored("../../mold/parts/cup-down");
    let hint_of_cup = hint(&cup, &s);
    let needs = &hint_of_cup["needs"];
    assert_eq!(needs["made"], true, "{hint_of_cup}");
    assert_eq!(hint_of_cup["complete"], true, "{hint_of_cup}");
    let set = parse_directions(needs["directions"].as_str().unwrap_or_default());
    let set = set.expect("directions");
    assert_eq!(set.len(), 5);
    assert!(!stops(&from(&cup, &set, &s)));
    let ring = stored("../../mold/test-parts/rubber_ring_flat");
    assert!(stops(&from(&ring, &six_axes(), &s)));
    assert!(hint(&ring, &s).is_null());
}

/// The command line says at once, beside the result, that it tries the other sides; not for a part that
/// is right from the top, and not in front of a program that reads JSON.
#[test]
fn the_command_line_says_that_it_tries_the_other_sides() {
    let line = "The part cannot be made from the top. Trying the other sides...";
    for (part, format, says) in [
        ("three_setups", "text", true),
        ("three_setups", "report", true),
        ("three_setups", "json", false),
        ("clean", "text", false),
    ] {
        let path = common::data(&format!("parts/{part}.brep.json"));
        let out = std::process::Command::new(env!("CARGO_BIN_EXE_machinability"))
            .args(["analyze", &path, "--format", format])
            .output()
            .expect("run");
        assert!(out.status.success());
        let said = String::from_utf8(out.stderr).expect("utf8");
        assert_eq!(said.trim(), if says { line } else { "" }, "{part} {format}");
        assert!(!String::from_utf8_lossy(&out.stdout).contains(line));
    }
}

/// With a machine, the part stands in it as the side that is up has it, not as it lies in the file.
#[test]
fn the_height_in_the_machine_is_that_of_the_side_that_is_up() {
    let s = |directions: &str| Settings {
        directions: parse_directions(directions).expect("directions"),
        travel: Some([500.0, 400.0, 350.0]),
        ..Settings::default()
    };
    let bar = [400.0, 60.0, 40.0];
    let part = |directions: &str| near::envelope(bar, &s(directions)).expect("travel").part;
    assert_eq!(part("top"), bar);
    assert_eq!(part("-z,+z"), bar);
    for up in ["+x", "-x", "+x,-x"] {
        assert_eq!(part(up)[2], 400.0, "{up}");
    }
    assert_eq!(part("-y"), [400.0, 40.0, 60.0]);
    // Each side has its own height: the part as it lies in the file when one of them has it so, else as the
    // first one has it.
    assert_eq!(part("+z,+x"), bar);
    assert_eq!(part("+x,+y"), part("+x"));
}

/// The B-rep facts in the folder `dir` and in those under it.
fn parts_in(dir: &Path) -> Vec<PathBuf> {
    let files = std::fs::read_dir(dir).expect("parts").flatten();
    let mut all: Vec<PathBuf> = files
        .flat_map(|f| match f.path() {
            p if p.is_dir() => parts_in(&p),
            p if p.to_string_lossy().ends_with(".brep.json") => vec![p],
            _ => vec![],
        })
        .collect();
    all.sort();
    all
}

/// What is not true in the hints for the parts of the folder `dir`, each laid on the sides that `lays`
/// gives for its number, with the settings `s`; `at_once` parts at the same time.
fn untrue_in(
    (dir, at_once): (&str, usize),
    lays: impl Fn(usize) -> Vec<usize> + Sync,
    s: &Settings,
) -> Vec<String> {
    let paths = parts_in(Path::new(dir));
    println!("{} parts", paths.len());
    let next = AtomicUsize::new(0);
    let work = || {
        let mut found = Vec::new();
        loop {
            let k = next.fetch_add(1, Ordering::Relaxed);
            let Some(p) = paths.get(k) else {
                return found;
            };
            let b = reader::load(&p.to_string_lossy()).expect("load");
            for side in lays(k) {
                let up = six_axes()[side];
                let b = upright(&b, up);
                let a = from(&b, &six_axes()[..1], s);
                let hint = hint(&b, s);
                let bad = untrue(&b, &a, &hint, s);
                let name = p.file_name().unwrap_or_default().to_string_lossy();
                found.extend(bad.into_iter().map(|t| format!("{name} {up:?}: {t}")));
                println!("laid {name} {up:?} {}", hint["text"]);
            }
        }
    };
    std::thread::scope(|threads| {
        let all: Vec<_> = (0..at_once).map(|_| threads.spawn(work)).collect();
        let done = all.into_iter().map(|t| t.join().expect("a part"));
        done.flatten().collect()
    })
}

/// Every stored part, laid on one of its sides: no hint says a thing that the check does not.
#[test]
fn every_hint_for_the_stored_parts_is_true() {
    let dir = common::data("parts");
    let found = untrue_in((&dir, 4), |k| vec![k % 6], &Settings::default());
    assert_eq!(found, Vec::<String>::new());
}

/// The same for each of the six sides and for every part that is stored in this repository, those of the mold
/// plugins too: some minutes with `cargo test --release --test rotate_sides -- --ignored --nocapture`.
/// `MACHINABILITY_PARTS=<folder>` takes the B-rep facts of another folder in place of these, and
/// `MACHINABILITY_TRAVEL=1` gives the parts a machine.
#[test]
#[ignore = "takes minutes"]
fn every_hint_for_a_folder_of_parts_is_true() {
    let dir = std::env::var("MACHINABILITY_PARTS").unwrap_or_else(|_| common::data(".."));
    let mut s = Settings::default();
    if std::env::var("MACHINABILITY_TRAVEL").is_ok() {
        s.travel = Some([500.0, 400.0, 350.0]);
    }
    let found = untrue_in((&dir, 9), |_| (0..6).collect(), &s);
    assert_eq!(found, Vec::<String>::new());
}
