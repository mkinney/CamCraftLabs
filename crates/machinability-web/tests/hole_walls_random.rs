//! 7,000 random parts with holes (MACH-HOLE-EDGE, CamCraftLabs#1618): sides that are
//! upright, leaning, drafted, stepped, with chamfers and rounds; bosses and pockets with drafted
//! walls and round corners; blind bores near the skin of a bar; two holes. Through holes and blind
//! ones, with a flat end, a drill point, a ball or a round, plain, stepped and sunk; and holes of which
//! only one part comes out at a face: a counterbore or a countersink from the far side under a sloping
//! top, blind holes beside a chamfer, holes near the round edge of a bar; and 1,200 with a drilling
//! that meets a counterbored or a blind hole, or passes under its end; and 1,200 with small holes in
//! the floor or in a step of a wide hole, of which every thin wall is known; and
//! 1,000 pairs with rounds and cones up to 160 degrees at the mouths. The wall of each
//! comes from its numbers (`holerandom`), not from the code of the check. A thin wall with no word
//! about it is the one wrong answer; false findings are counted from 1.2 times the limit on.
//! In the parts with a drilling each thin wall is told once.
//! With HOLE_PARTS and HOLE_SEED in the environment it makes more parts, or others.
//! Provenance: our own tests on our own parts.

#[allow(dead_code)]
mod holepart;
#[allow(dead_code)]
mod holerandom;
#[allow(dead_code)]
mod holerate;
#[allow(dead_code)]
mod stepgen;

use holerandom::{LIMIT, Random, Sample, bars, blocks, crossings, floors, lands, mouths};
use holerate::{askew_text, numbers, plain_text, thin};

fn number(name: &str, or: u64) -> u64 {
    let text = std::env::var(name).ok();
    text.and_then(|t| t.parse().ok()).unwrap_or(or)
}

/// `share` of 24 parts are of this kind. None of them may be silent or told wrong.
fn check(kind: &str, share: u64, make: fn(&mut Random) -> Option<Sample>) {
    let wanted = number("HOLE_PARTS", 2400) * share / 24;
    let mut n = Random(number("HOLE_SEED", 1618) ^ (share << 32) ^ kind.len() as u64);
    let (mut parts, mut thin_ones) = (0, 0);
    let mut bad: Vec<(&str, String)> = Vec::new();
    while parts < wanted {
        let Some(s) = make(&mut n) else { continue };
        parts += 1;
        // Every second part lies at an odd angle, with its round walls in halves.
        let a = if parts % 2 == 0 {
            askew_text(&s.text)
        } else {
            plain_text(&s.text)
        };
        let mut walls = thin(&a);
        walls.sort_by(f64::total_cmp);
        let near = |(a, b): (&f64, &f64)| (a - b).abs() < 0.05;
        // A wall to a ball or a round is named, not judged: it has no finding, or one for a place of
        // the same hole that is a bit thicker.
        let as_known = |all: &Vec<f64>| {
            let same = walls.len() == all.len() && walls.iter().zip(all).all(near);
            let least = all.first().map_or(f64::MAX, |w| w - 0.05);
            let less = walls.len() <= all.len() && walls.iter().all(|w| *w > least);
            same || !a.not_measured.is_empty() && less
        };
        let other = s.all.as_ref().is_some_and(|all| !as_known(all));
        let list = format!("{walls:.3?} for {:.3?}, {:?}", s.all, a.not_measured);
        let twice = kind == "across" && walls.len() > 1;
        let told = walls.into_iter().reduce(f64::min);
        let said = !a.not_measured.is_empty();
        // The least of all numbers that are told; the mesh can be off by 0.1.
        let least = numbers(&a).into_iter().chain(told).fold(f64::MAX, f64::min);
        let off = said && s.wall < LIMIT && (least - s.wall).abs() > 0.1;
        thin_ones += u64::from(s.wall < LIMIT);
        let what = match told {
            None if s.wall < LIMIT - 2e-3 && !said => "silent",
            None if s.wall >= 1.2 * LIMIT && said => "not measured",
            Some(_) if s.wall >= 1.2 * LIMIT => "false",
            Some(w) if w > s.wall + 0.05 && !said => "too large",
            Some(w) if w < s.wall - 0.05 => "too small",
            _ if twice => "twice",
            _ if other => "other walls",
            _ if off => "number",
            _ => continue,
        };
        let line = format!(
            "{what}: {}, wall {:.3}, told {told:?}, {list}",
            s.name, s.wall
        );
        bad.push((what, line));
    }
    let count = |what: &str| bad.iter().filter(|b| b.0 == what).count();
    let [silent, wrong, large, small] = ["silent", "false", "too large", "too small"].map(count);
    let [unsure, twice, other] = ["not measured", "twice", "other walls"].map(count);
    let off = count("number");
    println!(
        "{kind}: {parts} parts, {thin_ones} thin; silent {silent}, false {wrong}, \
         too large {large}, too small {small}, twice {twice}, thick and not measured {unsure}, \
         other walls {other}, a number in a sentence that is off {off}"
    );
    let text: Vec<&str> = bad.iter().map(|b| b.1.as_str()).collect();
    assert!(bad.is_empty(), "{kind}\n{}", text.join("\n"));
}

#[test]
fn a_hole_beside_a_side_of_any_outline() {
    check("side", 9, blocks::beside_a_side);
}

#[test]
fn a_hole_beside_a_drafted_wall() {
    check("drafted", 5, blocks::drafted_shape);
}

#[test]
fn a_blind_bore_near_the_skin_of_a_bar() {
    check("bar", 6, bars::cross_bore);
}

#[test]
fn two_holes_with_any_ends() {
    check("pair", 4, blocks::two_holes);
}

#[test]
fn a_wider_part_under_a_sloping_top() {
    check("under", 5, mouths::under_a_slope);
}

#[test]
fn a_blind_or_stepped_hole_beside_a_chamfer() {
    check("chamfer", 4, mouths::beside_a_chamfer);
}

#[test]
fn a_drilling_across_a_stepped_or_a_blind_hole() {
    check("across", 12, crossings::drilled_across);
}

#[test]
fn small_holes_in_a_floor_or_a_step() {
    check("floors", 12, floors::in_a_floor);
}

#[test]
fn two_holes_with_a_round_or_a_cone_at_the_mouth() {
    check("lands", 10, lands::two_mouths);
}

#[test]
fn a_hole_near_the_round_edge_of_a_bar() {
    check("edge", 3, mouths::near_a_round_edge);
}
