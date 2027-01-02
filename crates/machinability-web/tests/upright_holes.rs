//! A hole that a drill reaches along its axis is no undercut, however small it is beside the
//! smallest tool of the settings, and a real undercut in or beside one is still found
//! (CamCraftLabs#1617). The parts are turned solids read by the plugin's own STEP reader, and the
//! `cross_holes` test part.
//! Provenance: our own parts; the right answers are worked out in the comments.

#[allow(dead_code)]
mod stepgen;

use machinability::geom::V;
use machinability::{Analysis, Settings, analyze};
use machinability_web::step;
use stepgen::turned::bored;

const UNDERCUT: &str = "MACH-UNDERCUT";

fn rate(text: &str, s: &Settings) -> Analysis {
    let b = step::read(text).unwrap_or_else(|e| panic!("{e}"));
    analyze("part", &b, s).unwrap_or_else(|e| panic!("{e}"))
}

fn tool(tool_min_radius: f64) -> Settings {
    Settings {
        tool_min_radius,
        ..Settings::default()
    }
}

/// What the findings of `rule` say.
fn of(a: &Analysis, rule: &str) -> Vec<String> {
    let all = a.report.findings.iter().filter(|f| f.rule_id == rule);
    all.map(|f| f.what.clone()).collect()
}

/// A through hole and a blind one, 10 deep in a block of 20: the drill comes from the top, so
/// neither is an undercut, at each size and with each tool.
#[test]
fn an_upright_hole_is_no_undercut_at_any_size_and_with_any_tool() {
    let mut wrong = Vec::new();
    for d in [
        0.5, 1.0, 2.5, 2.9, 3.0, 3.1, 4.0, 5.9, 6.0, 6.1, 8.0, 12.0, 15.9, 16.0, 16.1, 20.0,
    ] {
        let r = d / 2.0;
        let through = bored(20.0, &[(r, 20.0), (r, 0.0)]);
        let blind = bored(20.0, &[(r, 20.0), (r, 10.0), (0.0, 10.0)]);
        for radius in [0.2, 1.0, 1.5, 3.0, 8.0, 10.0] {
            for (kind, text) in [("through", &through), ("blind", &blind)] {
                let found = of(&rate(text, &tool(radius)), UNDERCUT);
                if !found.is_empty() {
                    wrong.push(format!("D{d} {kind}, tool R{radius}: {found:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
}

/// The holes of the issue, less than 3 x their diameter deep (the limit of a plain drill), so that
/// nothing else is wrong with them: D3 and D2.5 have no finding, and D2.4, below the least hole of
/// the settings (2.5 mm), has the finding of that rule and no other. At 10 mm, D3 is 3.3 x D deep:
/// costly.
#[test]
fn the_least_hole_keeps_its_own_finding_and_nothing_else_is_said() {
    let of_size = |d: f64, tall: f64| {
        let text = bored(tall, &[(d / 2.0, tall), (d / 2.0, 0.0)]);
        let a = rate(&text, &Settings::default());
        let ids = a.report.findings.iter().map(|f| f.rule_id.clone());
        (ids.collect::<Vec<_>>(), a.score)
    };
    assert_eq!(of_size(3.0, 8.0), (vec![], 100.0));
    assert_eq!(of_size(2.5, 7.0), (vec![], 100.0));
    let (ids, score) = of_size(2.4, 7.0);
    assert_eq!(ids, ["MACH-HOLE-SMALL"]);
    assert!(score > 90.0, "{score}");
    assert_eq!(of_size(3.0, 10.0).0, ["MACH-HOLE-DEEP"]);
}

/// A round chamber of D12 under the hole, from z 4 to z 8: its roof looks down, and its wall lies
/// 6 - r behind the wall of the hole, so no straight tool from the top reaches either. The hole
/// itself is drilled.
#[test]
fn a_chamber_under_a_small_hole_is_still_an_undercut() {
    for r in [0.5, 1.25, 1.5, 1.6, 2.5] {
        let text = bored(
            20.0,
            &[(r, 20.0), (r, 8.0), (6.0, 8.0), (6.0, 4.0), (0.0, 4.0)],
        );
        let said = of(&rate(&text, &Settings::default()), UNDERCUT);
        let has = |what: &str| said.iter().any(|w| w.contains(what));
        assert!(has("plane face"), "R{r}, the roof: {said:?}");
        assert!(has("cylinder face"), "R{r}, the wall: {said:?}");
        // The roof, the wall and the floor outside the hole; not the hole.
        assert_eq!(said.len(), 3, "R{r}: {said:?}");
    }
}

/// A hole that is narrower at its mouth than below: a drill of the lower size does not pass the
/// mouth. The axis of the hole is free all the way, and so is its far wall, but not its own wall.
#[test]
fn a_small_hole_under_a_smaller_one_is_still_an_undercut() {
    for (mouth, below) in [(1.0, 1.5), (1.0, 1.25), (1.25, 1.5), (2.0, 2.5), (2.5, 2.9)] {
        let text = bored(
            20.0,
            &[(mouth, 20.0), (mouth, 12.0), (below, 12.0), (below, 0.0)],
        );
        let a = rate(&text, &Settings::default());
        let said = of(&a, UNDERCUT);
        assert!(
            said.iter()
                .any(|w| w.contains("cylinder face") && w.contains("100%")),
            "R{mouth} over R{below}: {said:?}"
        );
        // The mouth itself is drilled: one wall and one step are out of reach, no more.
        assert!(said.len() <= 2, "R{mouth} over R{below}: {said:?}");
    }
}

/// The other way round it is a counterbore: both sizes are drilled from the top.
#[test]
fn a_small_hole_under_a_wider_one_is_drilled() {
    for (mouth, below) in [(1.5, 1.0), (1.6, 1.5), (4.0, 1.25)] {
        let text = bored(
            20.0,
            &[(mouth, 20.0), (mouth, 12.0), (below, 12.0), (below, 0.0)],
        );
        let said = of(&rate(&text, &Settings::default()), UNDERCUT);
        assert!(said.is_empty(), "R{mouth} over R{below}: {said:?}");
    }
}

/// The D6 hole of `resin-boss.halves` goes 1.5 mm into the lower half, straight under the same hole
/// through the upper one. On a wall this short the facets of the mesh lean up to 1.3 degrees,
/// some of them away from the drill; the wall itself is upright, so a drill cuts all of it.
#[test]
fn the_facets_of_a_short_wall_do_not_hide_it_from_the_drill() {
    let text = include_str!("../../../data/mold/make/resin-boss.halves.step");
    let b = step::read(text).expect("resin-boss.halves");
    let a = analyze("resin-boss.halves", &b, &tool(8.0)).expect("analyze");
    let walls: Vec<usize> = b
        .faces
        .iter()
        .filter(|f| f.concave == Some(true) && f.radius.is_some_and(|r| (r - 3.0).abs() < 1e-6))
        .filter(|f| f.axis.is_some_and(|x| x[2].abs() > 0.9999))
        .map(|f| f.id)
        .collect();
    assert_eq!(walls.len(), 3, "{walls:?}");
    let mut undercuts = a.marks.iter().filter(|m| m.rule_id == UNDERCUT);
    let hidden = undercuts.find(|m| m.faces.iter().any(|f| walls.contains(f)));
    assert!(hidden.is_none(), "{:?}", hidden.map(|m| &m.faces));
}

/// `cross_holes` has a D8 hole from the top that meets a D8 hole along Y. With a smallest tool of
/// R8 both are smaller than the tool is round: the first is drilled, right through the other, and
/// the second stays out of reach from the top.
#[test]
fn a_cross_hole_is_still_an_undercut_and_the_hole_it_meets_is_not() {
    let text = include_str!("../../../data/machinability/parts/cross_holes.step");
    let b = step::read(text).expect("cross_holes");
    for radius in [3.0, 5.0, 8.0] {
        let a = analyze("cross_holes", &b, &tool(radius)).expect("analyze");
        let undercut: Vec<usize> = a
            .marks
            .iter()
            .filter(|m| m.rule_id == UNDERCUT)
            .flat_map(|m| m.faces.clone())
            .collect();
        let mut along = [0, 0];
        for f in b.faces.iter().filter(|f| f.concave == Some(true)) {
            let axis: V = f.axis.expect("the axis of a hole");
            let upright = axis[2].abs() > 0.9999;
            assert_eq!(
                undercut.contains(&f.id),
                !upright,
                "face {} D{} along {axis:?}, tool R{radius}",
                f.id,
                2.0 * f.radius.expect("its radius")
            );
            along[usize::from(upright)] += 1;
        }
        assert!(along[0] > 0 && along[1] > 0, "{along:?}");
    }
}
