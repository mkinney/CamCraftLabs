//! A part that cannot be made from the top (CamCraftLabs#1642): the other sides are tried, and the
//! first line says how to rotate it. The right side of each part is worked out by hand from how it is
//! built. Provenance: our own geometry.

#[path = "common/cells.rs"]
mod cells;
mod common;
#[path = "common/pocket.rs"]
mod pocket;
#[path = "common/posts.rs"]
mod posts;
#[path = "common/shapes.rs"]
mod shapes;

#[path = "common/bores.rs"]
mod bores;

use machinability::brep::Brep;
use machinability::geom::V;
use machinability::rotate::{Rotation, advise, hint, rate};
use machinability::settings::{parse_directions, six_axes};
use machinability::{Analysis, Settings, analyze, page, shop, textout};
use pocket::{Pocket, about_x, about_z, part, turned as laid};
use std::sync::atomic::{AtomicUsize, Ordering};

/// A pocket of 40 x 60 x 8 mm in the top of a block of 60 x 80 x 28 mm: R4 corners, R2 at the floor.
/// With R3 the round along the floor would end in steps that an R3 tool does not reach from any side.
fn pocketed() -> Brep {
    part(Pocket {
        rc: 4.0,
        r: 2.0,
        ..pocket::WIDE
    })
}

/// The part with its top rotated to the side `to`.
fn opens_to(to: V) -> Brep {
    let b = pocketed();
    let swap = |v: V| match to {
        // A quarter round Y brings the top to the right (+X) or to the left.
        [1.0, _, _] => [v[2], v[1], -v[0]],
        [-1.0, _, _] => [-v[2], v[1], v[0]],
        // A quarter round X brings it to the back (+Y) or to the front.
        [_, 1.0, _] => [v[0], v[2], -v[1]],
        [_, -1.0, _] => [v[0], -v[2], v[1]],
        [_, _, -1.0] => [v[0], -v[1], -v[2]],
        _ => v,
    };
    laid(b, swap)
}

fn rated(b: &Brep, s: &Settings) -> Analysis {
    rate("part", b, s).expect("rate")
}

fn rotate(b: &Brep) -> Rotation {
    let a = rated(b, &Settings::default());
    a.rotate.expect("a part to rotate")
}

fn undercuts(a: &Analysis) -> usize {
    let all = a.report.findings.iter();
    all.filter(|f| f.rule_id == "MACH-UNDERCUT").count()
}

#[test]
fn a_pocket_in_each_side_names_that_side() {
    let words = [
        ("top", ""),
        ("bottom", "Rotate the part: bottom side up."),
        ("right", "Rotate the part: right side up."),
        ("left", "Rotate the part: left side up."),
        ("back", "Rotate the part: back side up."),
        ("front", "Rotate the part: front side up."),
    ];
    for (to, (side, words)) in six_axes().into_iter().zip(words) {
        let b = opens_to(to);
        if side == "top" {
            assert!(rated(&b, &Settings::default()).rotate.is_none(), "{side}");
            continue;
        }
        let t = rotate(&b);
        assert_eq!(t.sides, [side]);
        assert!(t.made, "{side}: {}", t.text);
        let want = format!("{words} Then it can be made in one setup ({}).", t.verdict);
        assert_eq!(t.text, want);
        // What `--directions` takes, and what the button sends, is that side alone.
        assert_eq!(parse_directions(&t.directions), Ok(vec![to]), "{side}");
        let there = analyze("part", &b, &settings(&t.directions)).expect("analyze");
        assert_eq!((undercuts(&there), &there.verdict), (0, &t.verdict));
    }
}

fn settings(directions: &str) -> Settings {
    Settings {
        directions: parse_directions(directions).expect("directions"),
        ..Settings::default()
    }
}

#[test]
fn holes_in_two_opposite_sides_need_two_setups() {
    let b = bores::bored((20.0, 10.0), (20.0, 10.0));
    let t = rotate(&b);
    assert_eq!(t.sides, ["top", "bottom"]);
    assert!(t.made);
    assert_eq!(t.directions, "+z,-z");
    let want = format!(
        "It needs two setups: top, then bottom. Then it can be made ({}).",
        t.verdict
    );
    assert_eq!(t.text, want);
    // The same part on its side: front and back.
    let t = rotate(&laid(b, about_x(90.0)));
    assert_eq!(t.sides, ["back", "front"]);
}

/// A closed room in a block: 60 x 60 x 60 mm outside, 20 x 20 x 20 mm in its middle.
fn hollow() -> Brep {
    let slab = |lo: V, hi: V| [lo, hi];
    cells::joined(&[
        slab([0.0, 0.0, 0.0], [60.0, 60.0, 20.0]),
        slab([0.0, 0.0, 40.0], [60.0, 60.0, 60.0]),
        slab([0.0, 0.0, 20.0], [20.0, 60.0, 40.0]),
        slab([40.0, 0.0, 20.0], [60.0, 60.0, 40.0]),
        slab([20.0, 0.0, 20.0], [40.0, 20.0, 40.0]),
        slab([20.0, 40.0, 20.0], [40.0, 60.0, 40.0]),
    ])
}

#[test]
fn an_undercut_from_every_side_stays_and_is_named() {
    let b = hollow();
    let a = rated(&b, &Settings::default());
    let want = "cannot be made in one piece: no tool gets into a closed room";
    assert_eq!(a.verdict, want);
    let t = a.rotate.as_ref().expect("rotate");
    assert!(!t.made && t.sides.is_empty() && t.directions.is_empty());
    // The six walls of the room are the faces that do not lie on the outside of the block.
    let inside: Vec<usize> = (b.faces.iter().filter(|f| !b.is_stock_face(f)))
        .map(|f| f.id)
        .collect();
    assert_eq!((inside.len(), &t.faces), (6, &inside));
    assert!(
        t.text
            .starts_with("No single way up helps. Out of reach from every side: faces "),
        "{}",
        t.text
    );
    // No finding is put away.
    assert!(t.gone.is_empty() && t.gone_text.is_none());
}

#[test]
fn three_sides_are_no_single_way_up_and_each_side_is_named() {
    let b = machinability::reader::load(&common::data("parts/three_setups.brep.json"));
    let t = rotate(&b.expect("load"));
    assert!(!t.made && t.sides.is_empty() && t.faces.is_empty());
    let needs = t.needs.as_ref().expect("needs");
    assert_eq!((&needs.directions[..], needs.made), ("+z,+x,-y", true));
    let want = format!(
        "No single way up helps. It can be made with a setup from each of these sides: \
         top, right, front ({}).",
        needs.verdict
    );
    assert_eq!(t.text, want);
}

/// A part that is right from the top gives the result of the check alone, word for word, and so does
/// a check that already has other sides.
#[test]
fn a_part_that_is_right_from_the_top_is_as_before() {
    let json = |a: &Analysis| serde_json::to_string(a).expect("json");
    for b in [pocketed(), laid(pocketed(), about_z(90.0))] {
        let s = Settings::default();
        let before = analyze("part", &b, &s).expect("analyze");
        assert_eq!(json(&rated(&b, &s)), json(&before));
        assert!(!json(&before).contains("\"rotate\""));
    }
    let six = Settings {
        directions: six_axes(),
        ..Settings::default()
    };
    assert!(rated(&hollow(), &six).rotate.is_none());
    assert!(
        rated(&opens_to([1.0, 0.0, 0.0]), &settings("+x"))
            .rotate
            .is_none()
    );
}

/// The first check and its settings stay: new are the hint, and the verdict and the score that it gives
/// (CamCraftLabs#1644).
#[test]
fn the_check_from_the_top_stays_as_it_is() {
    let b = opens_to([-1.0, 0.0, 0.0]);
    let s = Settings::default();
    let mut a = rated(&b, &s);
    assert_eq!(a.setup_directions, ["top"]);
    assert_eq!(a.verdict, "costly, but possible; 1 setup: left");
    let hint = a.rotate.take();
    let before = analyze("part", &b, &s).expect("analyze");
    assert!(before.verdict.starts_with("not known"));
    (a.verdict, a.score) = (before.verdict.clone(), before.score);
    a.outlook = before.outlook.clone();
    let json = |a: &Analysis| serde_json::to_string(a).expect("json");
    assert_eq!(json(&a), json(&before));
    let again = advise("part", &b, &before, &s, &|_| true);
    assert_eq!(again.expect("advise"), hint);
}

/// The quick look rules out the sides that cannot help: a part with its pocket at the left gets one whole
/// check more, not five, and a hollow that no side reaches gets the one that gives the reason.
#[test]
fn a_side_that_cannot_help_is_not_checked() {
    let s = Settings::default();
    for (b, most) in [(opens_to([-1.0, 0.0, 0.0]), 1), (hollow(), 1)] {
        let a = analyze("part", &b, &s).expect("analyze");
        let asked = AtomicUsize::new(0);
        let count = |share: f64| {
            assert!((0.0..1.0).contains(&share));
            asked.fetch_add(1, Ordering::Relaxed);
            true
        };
        let t = advise("part", &b, &a, &s, &count).expect("advise");
        assert!(t.expect("hint").complete);
        assert_eq!(asked.load(Ordering::Relaxed), most);
    }
}

/// When the time is over the hint says that not all was tried, and says nothing that was not checked.
#[test]
fn a_search_that_is_ended_says_so() {
    let s = Settings::default();
    let ended = "Not every way was tried: that takes too long for this part.";
    let after = |b: &Brep, checks: usize| {
        let a = analyze("part", b, &s).expect("analyze");
        let asked = AtomicUsize::new(0);
        let go_on = |_| asked.fetch_add(1, Ordering::Relaxed) < checks;
        let t = advise("part", b, &a, &s, &go_on).expect("advise");
        t.expect("hint")
    };
    let t = after(&opens_to([-1.0, 0.0, 0.0]), 0);
    assert_eq!((&t.text[..], t.complete, t.made), (ended, false, false));
    // The hollow is out of reach from every side: a quick look knows that, the reason needs a check.
    let t = after(&hollow(), 0);
    assert!(t.text.starts_with("No single way up helps. Out of reach"));
    assert!(t.text.ends_with(ended) && !t.complete, "{}", t.text);
}

/// A search that fails leaves the first result and says so in plain words.
#[test]
fn a_search_that_fails_says_so() {
    let s = Settings::default();
    let a = analyze("part", &hollow(), &s).expect("analyze");
    let mut broken = hollow();
    broken.faces.iter_mut().for_each(|f| f.triangles.clear());
    let t = hint("part", &broken, &a, &s, &|_| true).expect("hint");
    let start = "The other sides could not be tried (";
    assert!(t.text.starts_with(start), "{}", t.text);
    assert!(t.text.ends_with("The result from the top stands."));
    assert!(!t.complete && !t.made && t.gone.is_empty());
}

#[test]
fn the_findings_that_go_away_are_one_line_with_their_count() {
    let b = opens_to([-1.0, 0.0, 0.0]);
    let a = rated(&b, &Settings::default());
    let t = a.rotate.as_ref().expect("rotate");
    // From the left side a tool reaches all, so every undercut goes.
    let gone = |i: &usize| a.report.findings[*i].rule_id == "MACH-UNDERCUT";
    assert_eq!(t.gone.iter().filter(|i| gone(i)).count(), undercuts(&a));
    assert!(undercuts(&a) > 1);
    let line = format!(
        "Findings that go away when it is rotated: {}.",
        t.gone.len()
    );
    assert_eq!(t.gone_text.as_deref(), Some(line.as_str()));

    let text = textout::text(&a, textout::Options::default());
    let markdown = textout::markdown(&a, textout::Options::default());
    let html = page::html(&b, &a);
    let report = shop::report(&a, &shop::face_numbers(&a)).to_markdown();
    // The words of the findings themselves: the score table still has the rule.
    let what = "unreachable";
    for (name, out) in [
        ("text", &text),
        ("markdown", &markdown),
        ("page", &html),
        ("report", &report),
    ] {
        let flat = out.split_whitespace().collect::<Vec<_>>().join(" ");
        assert_eq!(flat.matches(&t.text).count(), 1, "{name}");
        assert_eq!(flat.matches(&line).count(), 1, "{name}");
        let there = flat.split_once(what).map(|(_, after)| after);
        let there = there.map(|x| x.chars().take(200).collect::<String>());
        assert_eq!(there, None, "{name}");
    }
    // It is the first line under the name of the part.
    assert!(text.lines().nth(1).is_some_and(|l| t.text.starts_with(l)));
    assert!(text.contains("--directions=-x"), "{text}");
}

/// "Can be made" stands only when the check from that side finds nothing out of reach and nothing that
/// stops the part, and a side on which nothing holds the part is named.
#[test]
fn what_stays_out_of_reach_is_in_the_text() {
    for name in [
        "undercut",
        "machinability_demo",
        "three_setups",
        "slot_plate",
    ] {
        let path = common::data(&format!("parts/{name}.brep.json"));
        let Ok(b) = machinability::reader::load(&path) else {
            continue;
        };
        let s = Settings::default();
        let Some(t) = rated(&b, &s).rotate else {
            continue;
        };
        if t.directions.is_empty() {
            assert!(!t.made, "{name}");
            continue;
        }
        let there = analyze(name, &b, &settings(&t.directions)).expect("analyze");
        let clean = undercuts(&there) == 0 && there.outlook.is_none();
        assert_eq!(t.made, clean, "{name}: {}", t.text);
        let free = |p: &machinability::plan::Setup| p.hold == machinability::plan::Hold::None;
        for p in there.setup_plan.iter().filter(|p| free(p)) {
            assert!(t.text.contains(&p.side), "{name}: {}", t.text);
        }
    }
}
