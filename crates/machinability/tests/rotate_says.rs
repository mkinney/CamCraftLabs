//! What the hint how to rotate a part tells a person to do (CamCraftLabs#1642): the option that it prints is run
//! as it is printed, and with a machine travel each hint says which sides the machine is too small for.
//! Provenance: our own geometry and CLI.

#[path = "common/cells.rs"]
mod cells;
#[path = "common/laid.rs"]
mod laid;
#[path = "common/rounds.rs"]
mod rounds;
#[path = "common/shapes.rs"]
mod shapes;

use laid::{stops, untrue};
use machinability::brep::Brep;
use machinability::geom::V;
use machinability::rotate::{Rotation, rate};
use machinability::{Analysis, Settings};
use rounds::{Round, block, pocket};
use serde_json::{Value, json};
use std::process::{Command, Output};

const SIZE: V = [90.0, 70.0, 40.0];

fn run(args: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_machinability"));
    command.args(args).output().expect("run")
}

fn said(out: &Output) -> String {
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{err}");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// A block with a round pocket in the middle of each of the sides `ups`, as a file.
fn with_pockets(ups: &[V]) -> String {
    let round = |up: &V| Round {
        up: *up,
        by: [0.0; 2],
        faces: pocket(16.0, 6.0),
    };
    let b = block(SIZE, &[], &ups.iter().map(round).collect::<Vec<_>>());
    let name = format!("rotate-says-{}-{}.brep.json", std::process::id(), ups.len());
    let path = std::env::temp_dir().join(name);
    std::fs::write(&path, json!(b).to_string()).expect("write");
    path.to_string_lossy().into_owned()
}

/// The words of the text output that are an option, one for each way to write it.
#[test]
fn the_option_that_the_hint_prints_works_as_it_is_printed() {
    let left = [-1.0, 0.0, 0.0];
    let (back, front) = ([0.0, 1.0, 0.0], [0.0, -1.0, 0.0]);
    for (ups, want, sides) in [
        (vec![left], "--directions=-x", json!(["left"])),
        (
            vec![back, front],
            "--directions=+y,-y",
            json!(["back", "front"]),
        ),
    ] {
        let file = with_pockets(&ups);
        for format in ["text", "markdown"] {
            let first = said(&run(&["analyze", &file, "--format", format]));
            let line = first.lines().find(|l| l.contains("--directions"));
            let line = line.expect("the line with the option");
            let words = line.split_whitespace();
            let printed = words.skip_while(|w| !w.starts_with("--directions"));
            let printed: Vec<&str> = printed.map(|w| w.trim_matches('`')).collect();
            assert_eq!(printed, [want], "{format}: {line}");
            let args = [&["analyze", &file, "--format", "json"][..], &printed].concat();
            let there: Value = serde_json::from_str(&said(&run(&args))).expect("json");
            assert_eq!(there["setup_directions"], sides);
            let verdict = there["verdict"].as_str().expect("verdict");
            assert!(there["outlook"].is_null(), "{verdict}");
            // The verdict is the one that the hint named.
            let first = first.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(first.contains(&format!("({verdict}).")), "{first}");
        }
        std::fs::remove_file(&file).expect("remove");
    }
}

/// `--option=value` is `--option value`; an option that takes no value, or that is not known, is refused.
#[test]
fn an_option_takes_its_value_after_an_equals_sign() {
    let file = with_pockets(&[
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, -1.0],
    ]);
    let json = |args: &[&str]| {
        said(&run(
            &[&["analyze", &file, "--format", "json"], args].concat()
        ))
    };
    let apart = json(&["--directions", "6", "--travel", "500,400,350"]);
    assert_eq!(json(&["--directions=6", "--travel=500,400,350"]), apart);
    for wrong in ["--hardened=no", "--nothing=1", "--directions=up"] {
        let out = run(&["analyze", &file, wrong]);
        assert_eq!(out.status.code(), Some(2), "{wrong}");
    }
    // `make` refuses a material beside an answer, in both forms.
    let materials = [&["--material", "6061"][..], &["--material=6061"]];
    let [a, b] = materials.map(|m| run(&[&["make", &file, "--wet", "no"], m].concat()));
    assert_eq!((a.status.code(), a.stderr), (Some(2), b.stderr));
    std::fs::remove_file(&file).expect("remove");
}

/// The hint for the part on a machine with this travel, held against the judge.
fn judged(b: &Brep, travel: V) -> (Analysis, Rotation) {
    let s = Settings {
        travel: Some(travel),
        ..Settings::default()
    };
    let mut a = rate("part", b, &s).expect("rate");
    let hint = a.rotate.take().expect("hint");
    assert_eq!(untrue(b, &a, &json!(hint), &s), Vec::<String>::new());
    (a, hint)
}

/// A block with a slot in its top and one in its right end, 80 mm long, on a machine in which it can only stand
/// on an end: the hint names a side that leaves the corners, and the sides that would have helped do not fit.
#[test]
fn a_hint_that_names_a_side_says_which_sides_do_not_fit() {
    let slots = [
        [[0.0, 22.0, 40.0], [80.0, 38.0, 50.0]],
        [[70.0, 0.0, 17.0], [80.0, 60.0, 33.0]],
    ];
    let b = cells::without([80.0, 60.0, 50.0], &slots);
    let (a, hint) = judged(&b, [79.99, 79.99, 80.0]);
    assert!(stops(&a) && !hint.made);
    assert_eq!(hint.sides, ["right"]);
    assert_eq!(
        hint.text,
        "Rotate the part: right side up. Then it can be made in one setup (costly, but possible; 1 setup: \
         right; wire EDM for sharp inside corners). The part is larger than the machine travel with this \
         side up: top, bottom, back, front."
    );
    // With room for each side, the two sides are named, and nothing of the machine.
    let (_, hint) = judged(&b, [200.0; 3]);
    assert!(
        hint.needs
            .is_some_and(|n| n.made && n.directions == "+z,+x")
    );
    assert!(!hint.text.contains("machine travel"), "{}", hint.text);
}
