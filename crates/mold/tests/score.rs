//! The score and verdict of the sample parts, pinned (CamCraftLabs#567).

mod common;

use common::data;
use mold::score::Verdict;
use mold::{Settings, check};

fn rating(part: &str) -> (Verdict, Option<u32>) {
    let b = machinability::reader::load(&data(&format!("parts/{part}.brep.json"))).expect("part");
    let c = check(part, &b, &Settings::default()).expect("check");
    (c.rating.verdict, c.rating.score)
}

#[test]
fn the_sample_parts_keep_their_ratings() {
    for (part, want) in [
        ("clean", (Verdict::Ready, Some(100))),
        ("draft", (Verdict::Costly, Some(82))),
        ("undercut", (Verdict::CannotBeMade, None)),
        ("strip", (Verdict::Costly, Some(70))),
        ("wall", (Verdict::CannotBeMade, None)),
        // MOLD-WALL-VAR (CamCraftLabs#649) takes 8 of its points.
        ("wall_uniform", (Verdict::Costly, Some(68))),
        ("thick", (Verdict::Costly, Some(76))),
        ("rib", (Verdict::Costly, Some(74))),
        ("boss", (Verdict::Costly, Some(74))),
    ] {
        assert_eq!(rating(part), want, "{part}");
    }
}
