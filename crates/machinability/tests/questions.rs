//! What a STEP file cannot say (CamCraftLabs#1293): the shop report asks at its end about threads,
//! fits, sharp edges and a treatment. It asks and never states, and costs no points.
//! Provenance: our own tests and our own test parts.

#[path = "common/chamfered.rs"]
mod chamfered;
#[path = "common/drilled.rs"]
mod drilled;
#[path = "common/shapes.rs"]
mod shapes;

use drilled::{Cut, Strip, flat, plate, strips};
use machinability::brep::Brep;
use machinability::settings::ThreadSpec;
use machinability::{Analysis, Settings, analyze, shop};

const TITLE: &str = "## What the model does not say\n\n";

fn rated(b: &Brep, s: &Settings) -> Analysis {
    analyze("part", b, s).expect("analyze")
}

fn plain(b: &Brep) -> Analysis {
    rated(b, &Settings::default())
}

/// A plate with one through hole.
fn drilled(d: f64) -> Analysis {
    plain(&plate((80.0, 40.0, 10.0), Cut::Hole([0.0, 0.0], d)))
}

fn ids(a: &Analysis) -> Vec<&str> {
    a.questions.iter().map(|q| q.id.as_str()).collect()
}

fn text(a: &Analysis, id: &str) -> String {
    let found = a.questions.iter().find(|q| q.id == id);
    found.map(|q| q.text.clone()).unwrap_or_default()
}

/// A plate with four 4.2 mm holes and one of 22 mm.
fn five_holes() -> Brep {
    let hole = |(k, d): (usize, &f64)| -> Strip {
        let x = 30.0 * k as f64;
        flat([x, x + 30.0], 10.0, Cut::Hole([x + 15.0, 0.0], *d))
    };
    let sizes = [4.2, 4.2, 22.0, 4.2, 4.2];
    let all: Vec<Strip> = sizes.iter().enumerate().map(hole).collect();
    strips(&all, 40.0)
}

#[test]
fn the_shop_report_ends_with_the_questions() {
    let a = plain(&five_holes());
    assert_eq!(ids(&a), ["threads", "fits", "edges", "treatment"]);
    let threads = text(&a, "threads");
    // 22 mm is the tap drill of a thread too: both are asked.
    let want = "M5 x 0.8 (D4.2 mm, 4 holes); M24 x 2 (D22 mm, 1 hole). Are they for threads?";
    assert!(threads.contains(want), "{threads}");
    let end = "chamfer the holes before you tap them.";
    assert!(threads.ends_with(end), "{threads}");
    let fits = text(&a, "fits");
    assert!(fits.contains("these holes: D22 mm (1 hole)? If"), "{fits}");
    let md = shop::report(&a, &[]).to_markdown();
    let (before, end) = md.split_once(TITLE).expect("the section");
    assert!(before.contains("## Findings"), "{md}");
    let lines: Vec<&str> = end.lines().collect();
    assert_eq!(lines.len(), 4, "{end}");
    let asks = |l: &&str| l.starts_with("- ") && l.contains('?');
    assert!(lines.iter().all(asks), "{end}");
}

#[test]
fn a_question_is_no_finding_and_costs_no_points() {
    let a = drilled(4.2);
    assert_eq!(ids(&a), ["threads", "edges", "treatment"]);
    assert_eq!((a.report.findings.len(), a.score), (0, 100.0));
}

#[test]
fn a_thread_that_is_named_already_is_not_asked_for() {
    let confirmed = Settings {
        tapped: vec!["M5x0.8".into()],
        ..Settings::default()
    };
    let typed = Settings {
        threads: vec![ThreadSpec {
            spec: "M5x0.8".into(),
            depth: 10.0,
            hole_depth: None,
        }],
        ..Settings::default()
    };
    let b = plate((80.0, 40.0, 10.0), Cut::Hole([0.0, 0.0], 4.2));
    for s in [confirmed, typed] {
        // A treatment still matters for its threads.
        assert_eq!(ids(&rated(&b, &s)), ["edges", "treatment"]);
        // The other thread is still open.
        let threads = text(&rated(&five_holes(), &s), "threads");
        assert!(
            threads.contains("tap drill: M24 x 2 (D22 mm, 1 hole)."),
            "{threads}"
        );
    }
}

#[test]
fn a_plain_clearance_hole_is_not_asked_about() {
    // 3.25, 4.25 and 5.25 mm are ordinary sizes too.
    for d in [5.5, 6.6, 11.0, 5.25, 5.75, 7.25] {
        assert_eq!(ids(&drilled(d)), ["edges"], "D{d}");
    }
}

#[test]
fn an_exact_size_and_a_wide_hole_are_asked_about() {
    for d in [8.007, 12.01, 16.0] {
        let fits = text(&drilled(d), "fits");
        assert!(fits.contains(&format!("D{d} mm")), "{fits}");
    }
}

#[test]
fn the_treatment_goes_by_the_material() {
    let of = |material: &str| {
        let s = Settings {
            material: material.into(),
            ..Settings::default()
        };
        text(&rated(&five_holes(), &s), "treatment")
    };
    assert!(of("aluminum-6061").contains("anodized"));
    assert!(of("steel-1018").contains("plated or painted"));
    assert_eq!(of("acetal"), "");
}

#[test]
fn a_part_with_broken_edges_and_no_holes_gets_no_question() {
    let b = chamfered::block([40.0, 30.0, 20.0], 1.0);
    assert_eq!((b.faces.len(), b.edges.len()), (26, 48));
    let a = plain(&b);
    assert!(a.questions.is_empty(), "{:?}", a.questions);
    let md = shop::report(&a, &[]).to_markdown();
    assert!(!md.contains(TITLE), "{md}");
    // The same block with its edges as they are, and the rim of a disc.
    let block = shapes::block(40.0, 30.0, 20.0, 0.0);
    for b in [block, shapes::disc(40.0, 20.0)] {
        assert_eq!(ids(&plain(&b)), ["edges"]);
    }
}
