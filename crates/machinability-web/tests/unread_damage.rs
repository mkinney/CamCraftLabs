//! The files of the review of #1647 (CamCraftLabs#1630): a face that cannot be read is named by its
//! own number, a damaged boundary refuses the file, and nothing that stands in for a face is in a
//! number of the answer.
//! Provenance: our own tests and test geometry.

#[allow(dead_code)] // the other test files use the rest
mod stepgen;

use machinability_web::{analyze_json, step};
use serde_json::Value;
use std::f64::consts::PI;
use stepgen::damage::{ALL, Damage, damage};
use stepgen::solids::{Block, FLOOR, ball_on_post, block, bowl_block, half_ball};

const RULE: &str = "MACH-FACE-UNREAD";

fn answer(text: &str) -> Value {
    serde_json::from_str(&analyze_json("part.step", text, "{}")).expect("json")
}

/// The faces that the answer says it did not check.
fn named(v: &Value) -> Vec<u64> {
    let marks = v["analysis"]["marks"].as_array().expect("marks");
    let own = marks.iter().filter(|m| m["rule_id"] == RULE);
    let faces = own.flat_map(|m| m["faces"].as_array().expect("faces"));
    faces.filter_map(Value::as_u64).collect()
}

/// The answer gives no number that needs the whole part, and says why.
fn gives_no_whole_number(v: &Value, what: &str) {
    let a = &v["analysis"];
    for key in ["score", "bbox_size", "volume", "envelope", "setups"] {
        assert!(a[key].is_null(), "{what}: {key} {}", a[key]);
    }
    for key in ["other_ways", "setup_plan", "hold_ways", "tools"] {
        let list = a[key].as_array().is_none_or(Vec::is_empty);
        assert!(list, "{what}: {key} {}", a[key]);
    }
    assert_eq!(v["other_ways"]["ways"].as_array().map(Vec::len), Some(0));
    // A finding on the good faces can still say that the part cannot be made.
    let list = a["report"]["findings"].as_array().expect("findings");
    let verdict = if list.iter().any(|f| f["severity"] == "will_fail") {
        "impossible on 3-axis as designed"
    } else {
        "not fully checked"
    };
    assert_eq!(a["verdict"], verdict, "{what}: {list:?}");
    let said = a["setups_text"].as_str().expect("text");
    assert!(said.contains("could not be read"), "{what}: {said}");
}

fn refused(text: &str, face: usize, what: &str) {
    let v = answer(text);
    let e = v["error"].as_str().unwrap_or_else(|| panic!("{what}: {v}"));
    assert!(e.contains(&format!("face {face}")), "{what}: {e}");
    let e = step::read(text).expect_err(what);
    assert!(e.contains(&format!("face {face}")), "{what}: {e}");
}

#[test]
fn the_solids_of_these_tests_are_right() {
    let b = step::read(&block().step()).expect("block");
    assert_eq!(b.faces.len(), 17);
    let pocket = 40.0 * 40.0 - (4.0 - PI) * 16.0;
    let want = 80.0 * 60.0 * 25.0 - pocket * 15.0 - PI * 9.0 * 25.0;
    assert!((b.volume - want).abs() < 2e-3 * want, "{} {want}", b.volume);
    let bowl = step::read(&bowl_block([40.0, 40.0, 20.0], 10.0)).expect("bowl");
    let want = 32000.0 - 2.0 / 3.0 * PI * 1000.0;
    assert!((bowl.volume - want).abs() < 2e-3 * want, "{}", bowl.volume);
    let half = step::read(&half_ball(15.0)).expect("half");
    let want = 2.0 / 3.0 * PI * 15.0f64.powi(3);
    assert!((half.volume - want).abs() < 0.02 * want, "{}", half.volume);
}

#[test]
fn a_surface_that_is_not_read_is_named_however_the_file_writes_it() {
    let text = block().step();
    for d in ALL.into_iter().filter(|d| d.is_named()) {
        for k in 0..17 {
            let v = answer(&damage(&text, k, d, 9001));
            assert_eq!(v["reader"]["faces"], 17, "{d:?} {k}: {v}");
            assert_eq!(named(&v), [k as u64], "{d:?}");
            gives_no_whole_number(&v, &format!("{d:?} {k}"));
        }
    }
}

#[test]
fn a_lost_face_beside_a_named_one_refuses_the_file() {
    let text = damage(&block().step(), 1, Damage::NoSurface, 0);
    for d in ALL.into_iter().filter(|d| d.is_named()) {
        let both = damage(&text, FLOOR, d, 9001);
        refused(&both, FLOOR, &format!("{d:?}"));
        let v = answer(&both);
        let e = v["error"].as_str().expect("error");
        assert!(e.contains("cannot be rated without this face"), "{e}");
    }
}

#[test]
fn a_damaged_boundary_refuses_the_file_and_is_never_a_whole_ball() {
    let bowl = bowl_block([40.0, 40.0, 20.0], 10.0);
    for (what, text, k) in [
        ("bowl", bowl, 6),
        ("half ball", half_ball(15.0), 0),
        ("floor", block().step(), FLOOR),
        ("top", block().step(), 5),
        ("corner", block().step(), 8),
    ] {
        for d in ALL.into_iter().filter(|d| d.is_boundary()) {
            // The curve of an edge is lost for the lower number of its two faces.
            let first = if d == Damage::NoCurve { "" } else { what };
            let broken = damage(&text, k, d, 9001);
            if first.is_empty() {
                let v = answer(&broken);
                assert!(v["error"].is_string(), "{what} {d:?}: {v}");
            } else {
                refused(&broken, k, &format!("{what} {d:?}"));
            }
        }
    }
}

/// A half ball whose file names the seam only: nothing is lost, but the rim has one face.
#[test]
fn a_seam_alone_is_no_whole_ball_beside_another_face() {
    let text = half_ball(15.0);
    let line = text.lines().find(|l| l.contains("EDGE_LOOP"));
    let (id, list) = line.and_then(|l| l.split_once("('',(")).expect("loop");
    let (_, seam) = list.split_once(',').expect("rim");
    let open = text.replacen(&format!("{id}('',({list}"), &format!("{id}('',({seam}"), 1);
    assert_ne!(open, text);
    refused(&open, 0, "seam");
}

#[test]
fn no_bar_and_no_size_come_from_what_stands_in_for_a_ball() {
    let half = damage(&half_ball(15.0), 0, Damage::Offset, 9001);
    for (what, text, k) in [
        ("ball on a post", ball_on_post(12.0, 5.0, 30.0), 2),
        ("half ball", half, 0),
    ] {
        let v = answer(&text);
        assert_eq!(named(&v), [k], "{what}: {v}");
        gives_no_whole_number(&v, what);
        assert!(!v.to_string().contains(" bar "), "{what}");
    }
}

/// An edge that runs far from the face that has it: with an unread face the file is refused.
#[test]
fn a_damaged_edge_far_away_is_no_part_of_20_km() {
    let text = damage(&block().step(), FLOOR, Damage::Offset, 9001);
    let far = text.replacen(
        "CARTESIAN_POINT('',(80.000000000,60.000000000,25.000000000))",
        "CARTESIAN_POINT('',(20000000.0,60.000000000,25.000000000))",
        1,
    );
    assert_ne!(far, text);
    refused(&far, FLOOR, "far");
    let v = answer(&far);
    let e = v["error"].as_str().expect("error");
    assert!(e.contains("cannot be rated without this face"), "{e}");
}

/// Numbers that look random and are the same in each run (xorshift, textbook).
struct Dice(u64);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }

    fn between(&mut self, a: usize, b: usize) -> f64 {
        (a + self.below(b - a + 1)) as f64
    }
}

/// A block with a pocket and up to three holes, or with a half-ball pocket: its text and faces.
fn made_up(dice: &mut Dice) -> (String, usize) {
    let size = [
        dice.between(60, 120),
        dice.between(50, 90),
        dice.between(16, 50),
    ];
    if dice.below(5) == 0 {
        let r = dice.between(5, size[2] as usize - 4).min(20.0);
        return (bowl_block(size, r), 7);
    }
    let r = dice.between(1, 6);
    let deep = dice.between(3, size[2] as usize - 3);
    let holes = (0..dice.below(4)).map(|i| {
        let radius = dice.between(1, 4);
        [7.0, 10.0 + 15.0 * i as f64, radius]
    });
    let part = Block {
        size,
        pocket: [size[0] - 32.0, size[1] - 24.0, r, deep],
        holes: holes.collect(),
    };
    (part.step(), part.faces())
}

/// The findings but those of [`RULE`], as text.
fn others(v: &Value) -> Vec<String> {
    let all = v["analysis"]["report"]["findings"].as_array();
    let all = all.expect("findings").iter();
    all.filter(|f| f["rule_id"] != RULE)
        .map(Value::to_string)
        .collect()
}

/// 300 made-up files with one to three damaged faces, whose right answer is known from what was done to
/// them. A face whose surface is missing, with nothing else wrong, is CamCraftLabs#1656: such files are
/// made up too, and the reader names every face it leaves out.
#[test]
fn a_sweep_of_damaged_files_names_the_right_faces_or_refuses() {
    let mut dice = Dice(1630);
    let (mut rated, mut refused) = (0, 0);
    let (mut kept, mut lost) = (0, 0);
    while rated + refused < 300 {
        let (good, n) = made_up(&mut dice);
        let mut hurt: Vec<(usize, Damage)> = Vec::new();
        for _ in 0..=dice.below(3) {
            let k = dice.below(n);
            if hurt.iter().all(|(x, _)| *x != k) {
                // One file in two has only surfaces of an unknown kind.
                let of = if hurt.is_empty() && dice.below(2) == 0 {
                    3
                } else {
                    ALL.len()
                };
                hurt.push((k, ALL[dice.below(of)]));
            }
        }
        let mut text = good.clone();
        for (i, (k, d)) in hurt.iter().enumerate() {
            text = damage(&text, *k, *d, 9001 + i);
        }
        let what = format!("{hurt:?}");
        if hurt.iter().all(|(_, d)| *d == Damage::NoSurface) {
            // The library leaves every damaged face out of the part, and the reader says how many
            // faces and where (CamCraftLabs#1656).
            let v = answer(&text);
            let e = v["error"].as_str().unwrap_or_else(|| panic!("{what}: {v}"));
            for (k, _) in &hurt {
                assert!(e.contains(&format!("face {k}")), "{what}: {e}");
            }
            refused += 1;
            continue;
        }
        let v = answer(&text);
        if hurt.iter().all(|(_, d)| d.is_named()) {
            rated += 1;
            let mut want: Vec<u64> = hurt.iter().map(|(k, _)| *k as u64).collect();
            want.sort_unstable();
            assert_eq!(named(&v), want, "{what}: {v}");
            gives_no_whole_number(&v, &what);
            // Each finding on the good faces is one of the good part too.
            let whole = answer(&good);
            let all = others(&whole);
            for f in others(&v) {
                assert!(all.contains(&f), "{what}: {f}");
                kept += 1;
            }
            let bad = |f: &&Value| {
                let faces = f["faces"].as_array().expect("faces");
                faces
                    .iter()
                    .any(|x| want.contains(&x.as_u64().expect("face")))
            };
            let marks = whole["analysis"]["marks"].as_array().expect("marks");
            let on_good = marks.iter().filter(|m| !bad(m)).count();
            lost += on_good.saturating_sub(others(&v).len());
            continue;
        }
        refused += 1;
        let e = v["error"].as_str().unwrap_or_else(|| panic!("{what}: {v}"));
        let (_, number) = e.split_once("face ").unwrap_or_else(|| panic!("{e}"));
        let number = number.split(|c: char| !c.is_ascii_digit()).next();
        let number: usize = number.and_then(|x| x.parse().ok()).expect("number");
        let part = step::read(&good).expect("good");
        let right = hurt.iter().any(|(k, d)| {
            // A lost curve is lost for the face on its other side too.
            let next =
                |e: &machinability::brep::Edge| e.faces.contains(k) && e.faces.contains(&number);
            *k == number || *d == Damage::NoCurve && part.edges.iter().any(next)
        });
        assert!(right, "{what}: {e}");
    }
    println!("rated {rated}, refused {refused}; findings kept {kept}, left out {lost}");
    assert!(rated >= 100 && refused >= 100, "{rated} {refused}");
}
