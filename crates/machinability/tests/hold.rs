//! The setup plan and MACH-HOLD (CamCraftLabs#336): reach with a minimum approach angle (floors
//! from their own side, no edge-on reach), the faces each setup cuts, the hold of each setup, and
//! the overhang advice.

mod common;

use common::{data, six_sides, transform};
use findings::Severity;
use machinability::analysis::Analysis;
use machinability::geom::Mesh;
use machinability::plan::Hold;
use machinability::{Settings, analyze, reader};

fn analyse(name: &str, s: &Settings) -> Analysis {
    let b = reader::load(&data(&format!("parts/{name}.brep.json"))).expect("load");
    analyze(name, &b, s).expect("analyze")
}

fn rule<'a>(a: &'a Analysis, id: &str) -> Vec<&'a findings::Finding> {
    a.report
        .findings
        .iter()
        .filter(|f| f.rule_id == id)
        .collect()
}

/// The user's review of loft_overhang: the block top (face 0, normal +Z, under the boss) was
/// reached edge-on from the right, back and front, and the plan had no top setup.
#[test]
fn loft_overhang_gets_a_top_setup_for_its_block_top_and_a_stated_clamp_for_every_setup() {
    let a = analyse("loft_overhang", &six_sides());
    assert_eq!(a.setup_directions[0], "top", "{:?}", a.setup_directions);
    assert!(a.setup_directions.contains(&"left".to_string()));
    let top = &a.setup_plan[0];
    assert!(top.faces.contains(&0), "{:?}", top.faces);
    // No other setup cuts the block top.
    for p in &a.setup_plan[1..] {
        assert!(!p.faces.contains(&0), "{}: {:?}", p.side, p.faces);
    }
    // Every setup names its clamp, and none is left without one.
    for p in &a.setup_plan {
        assert!(
            matches!(p.hold, Hold::Vise { .. }),
            "{}: {:?}",
            p.side,
            p.hold
        );
    }
    assert!(rule(&a, "MACH-HOLD").is_empty());
    assert!(
        a.setup_plan_text
            .starts_with("top: cuts face 0; held in a vise on faces")
    );
    // The setups finding names the plan and, for the walls that lean out, a lollipop cutter or a
    // rotary axis before more side setups.
    let setups = rule(&a, "MACH-SETUPS");
    let why = &setups[0].why.text;
    assert!(why.contains("The plan: top: cuts face 0;"), "{why}");
    assert!(
        why.contains("lean out over the part (an overhang)"),
        "{why}"
    );
    assert!(why.contains("lollipop (undercut) end mill"), "{why}");
    assert!(why.contains("4th axis or 3+2"), "{why}");
}

#[test]
fn the_side_directions_no_longer_reach_the_block_top_edge_on() {
    use machinability::{access, geom::Mesh};
    let b = reader::load(&data("parts/loft_overhang.brep.json")).expect("load");
    let s = six_sides();
    let acc = access::compute(&b, &Mesh::from_brep(&b), &s);
    // six_axes: top, bottom, right, left, back, front
    assert!(acc.face_reach(0, 0) > 0.8, "{}", acc.face_reach(0, 0));
    for k in 2..6 {
        assert_eq!(acc.face_reach(0, k), 0.0, "direction {k}");
    }
    // ... while the raw contact (wall heights) still has them.
    let touched = acc
        .samples
        .iter()
        .zip(&acc.touch)
        .any(|(sm, t)| sm.face == 0 && t >> 2 & 1 == 1);
    assert!(touched);
}

#[test]
fn a_plain_block_with_a_pocket_stays_one_setup_held_in_a_vise() {
    for s in [Settings::default(), six_sides()] {
        let a = analyse("sharp_corner", &s);
        assert_eq!(a.setups, Some(1));
        assert_eq!(a.setup_plan.len(), 1);
        let p = &a.setup_plan[0];
        assert_eq!(p.side, "top");
        // the pocket walls and floor (faces 6 to 10), not the stock faces
        assert_eq!(p.faces, [6, 7, 8, 9, 10]);
        assert_eq!(p.hold, Hold::Vise { faces: [1, 3] });
        assert!(rule(&a, "MACH-HOLD").is_empty());
        assert_eq!(
            a.setup_plan_text,
            "top: cuts faces 6, 7, 8, 9 and 10; held in a vise on faces 1 and 3"
        );
    }
}

#[test]
fn a_thin_plate_sits_on_its_bottom_with_the_glue_and_fixture_advice() {
    let a = analyse("thin_plate", &Settings::default());
    assert_eq!(a.setup_plan.len(), 1);
    assert_eq!(a.setup_plan[0].hold, Hold::Seat { face: 4 });
    for words in [
        "sits on face 4",
        "fixture plate",
        "double-sided tape or glue",
        "vacuum table",
    ] {
        assert!(
            a.setup_plan_text.contains(words),
            "{words}: {}",
            a.setup_plan_text
        );
    }
    assert!(rule(&a, "MACH-HOLD").is_empty());
}

/// no_clamp upside down: no two opposite faces, and its only flat face is now on top, so the
/// top setup has nothing to hold by and the part cannot be made as designed.
#[test]
fn a_part_with_no_pair_and_no_seat_cannot_be_held() {
    let b = reader::load(&data("parts/no_clamp.brep.json")).expect("load");
    let (_, hi) = b.bbox();
    let flipped = transform(&b, |v| [v[0], v[1], hi[2] - v[2]], true);
    let a = analyze("flipped", &flipped, &Settings::default()).expect("analyze");
    assert_eq!(a.setup_plan[0].hold, Hold::None);
    let hold = rule(&a, "MACH-HOLD");
    assert_eq!(hold.len(), 1);
    assert_eq!(hold[0].severity, Severity::WillFail);
    assert_eq!(
        hold[0].what,
        "Setup with no way to hold the part: the top setup: no clamp pair and no flat face to sit on"
    );
    assert!(
        hold[0]
            .why
            .text
            .contains("No setup of the plan can be held.")
    );
    assert!(
        a.verdict
            .starts_with("not known whether it can be made; still open: ")
    );
    // The usual answers are offered: plinth, soft jaws, fixture plate, tape or glue, rotary axis.
    let fixes: Vec<&str> = hold[0].suggestions.iter().map(|s| s.fix.as_str()).collect();
    assert_eq!(fixes.len(), 5, "{fixes:?}");
    assert!(fixes[0].contains("plinth or tab"));
    assert!(fixes[1].contains("soft jaws"));
    assert!(fixes[2].contains("own holes"));
    assert!(fixes[3].contains("glue or wax"));
    assert!(fixes[4].contains("4th axis or a 3+2"));
    // The book page is shown.
    assert!(
        hold[0]
            .why
            .source
            .document
            .as_deref()
            .is_some_and(|d| d.contains("pp. 659-662")),
        "{:?}",
        hold[0].why.source
    );
}

/// The same part right way up has its flat bottom to sit on: held, no finding.
#[test]
fn the_same_part_right_way_up_sits_on_its_bottom() {
    let a = analyse("no_clamp", &Settings::default());
    assert!(
        matches!(a.setup_plan[0].hold, Hold::Seat { .. }),
        "{:?}",
        a.setup_plan
    );
    assert!(rule(&a, "MACH-HOLD").is_empty());
}

#[test]
fn a_setup_that_cannot_be_held_is_costly_while_another_can() {
    use machinability::hold;
    use machinability::plan::Setup;
    let b = reader::load(&data("parts/clean.brep.json")).expect("load");
    let rules = machinability::rules::rules().expect("rules");
    let setup = |side: &str, hold: Hold| Setup {
        side: side.into(),
        direction: [0.0, 0.0, 1.0],
        faces: vec![7],
        hold,
    };
    let plan = [
        setup("top", Hold::Vise { faces: [0, 5] }),
        setup("bottom", Hold::None),
    ];
    let hits = hold::check(&rules, &b, &plan, &Settings::default());
    assert_eq!(hits.len(), 1);
    let f = &hits[0].finding;
    assert_eq!(f.severity, Severity::Costly);
    assert!(
        f.what
            .ends_with("the bottom setup: no clamp pair and no flat face to sit on"),
        "{}",
        f.what
    );
    assert!(
        f.why
            .text
            .contains("The other setups can be held: top (held in a vise on faces 0 and 5)."),
        "{}",
        f.why.text
    );
    assert_eq!(hits[0].faces, [7]);
}

#[test]
fn the_vise_pair_must_not_be_cut_in_its_own_setup() {
    use machinability::plan::hold;
    let b = reader::load(&data("parts/sharp_corner.brep.json")).expect("load");
    let mesh = Mesh::from_brep(&b);
    let up = [0.0, 0.0, 1.0];
    // the narrow way: 40 mm across Y, not 60 mm across X
    assert_eq!(
        hold(&b, &mesh, up, &[], 3.0, 101.6),
        Hold::Vise { faces: [1, 3] }
    );
    // with the Y sides cut in the setup the jaws go on the X sides
    assert_eq!(
        hold(&b, &mesh, up, &[1, 3], 3.0, 101.6),
        Hold::Vise { faces: [0, 5] }
    );
    // a vise that opens less than that is not enough
    assert!(matches!(
        hold(&b, &mesh, up, &[1, 3], 3.0, 50.0),
        Hold::WideVise { faces: [0, 5], .. }
    ));
    // with all four sides cut, it sits on its bottom
    assert_eq!(
        hold(&b, &mesh, up, &[0, 1, 3, 5], 3.0, 101.6),
        Hold::Seat { face: 4 }
    );
    // and with the bottom cut too, nothing holds it
    assert_eq!(
        hold(&b, &mesh, up, &[0, 1, 3, 4, 5], 3.0, 101.6),
        Hold::None
    );
}

#[test]
fn the_plan_shows_in_the_text_and_the_page() {
    let (b, a) = {
        let b = reader::load(&data("parts/sharp_corner.brep.json")).expect("load");
        let a = analyze("sharp_corner", &b, &Settings::default()).expect("analyze");
        (b, a)
    };
    let line = "setup top: cuts faces 6, 7, 8, 9 and 10; held in a vise on faces 1 and 3";
    let text = machinability::textout::text(&a, Default::default());
    assert!(text.contains(line), "{text}");
    let md = machinability::textout::markdown(&a, Default::default());
    assert!(md.contains(&format!("- {line}")), "{md}");
    let page = machinability::page::html(&b, &a);
    // The plan on the page, and the ways to hold under it (CamCraftLabs#1084).
    assert!(
        page.contains(&format!("<li>S{}", &line[1..])),
        "plan on the page"
    );
    assert!(page.contains("How to hold it:"), "ways on the page");
}
