//! Tests of the groups of repeated findings (CamCraftLabs#263).

use super::*;
use crate::rules::{HitSpec, hit, rules};

fn corner(n: usize, radius: f64) -> Finding {
    let r = rules().expect("rules");
    let mut f = hit(
        &r,
        HitSpec {
            rule: "MACH-SHARP-CORNER",
            severity: None,
            what: format!("inside corner of faces {n} and {}", n + 1),
            detail: format!("edge between face {n} and face {}", n + 1),
            measure: Some(("inside radius 0 mm".into(), format!("at least {radius} mm"))),
            extra: format!("The corner will have the radius of the tool, at least {radius} mm."),
            faces: vec![n, n + 1],
            at: [0.0; 3],
        },
    )
    .finding;
    f.location.file = Some("plate.step".into());
    f
}

fn wall() -> Finding {
    let r = rules().expect("rules");
    hit(
        &r,
        HitSpec {
            rule: "MACH-THIN-WALL",
            severity: None,
            what: "face 0 is 4.00 mm thick".into(),
            detail: "face 0".into(),
            measure: Some(("ratio 20".into(), "ratio 12 or less".into())),
            extra: String::new(),
            faces: vec![0],
            at: [0.0; 3],
        },
    )
    .finding
}

#[test]
fn the_same_rule_value_and_limit_is_one_group() {
    let f: Vec<Finding> = (0..72).map(|n| corner(2 * n, 1.0)).collect();
    let (g, of) = group(&f);
    assert_eq!(g.len(), 1);
    assert_eq!(g[0].count, 72);
    assert_eq!(g[0].findings, (0..72).collect::<Vec<_>>());
    assert_eq!(g[0].title, "Sharp inside corner");
    assert_eq!(g[0].measured.as_deref(), Some("inside radius 0 mm"));
    assert_eq!(of, vec![0; 72]);
    assert_eq!(summary(&g), "1 problem in 72 places");
}

#[test]
fn another_value_or_another_rule_is_its_own_group() {
    // corner 2 has another limit (another tool radius); the wall is another rule
    let f = vec![corner(0, 1.0), wall(), corner(2, 3.0), corner(4, 1.0)];
    let (g, of) = group(&f);
    assert_eq!(g.len(), 3);
    assert_eq!(of, vec![0, 1, 2, 0]);
    assert_eq!(g[0].findings, vec![0, 3]);
    assert_eq!((g[1].rule_id.as_str(), g[1].count), ("MACH-THIN-WALL", 1));
    assert_eq!(g[2].limit.as_deref(), Some("at least 3 mm"));
    assert!(g.iter().enumerate().all(|(i, x)| x.id == i));
    assert_eq!(summary(&g), "3 problems in 4 places");
    assert_eq!(summary(&[]), "no findings");
}

#[test]
fn repeats_of_one_problem_cost_less_than_other_problems() {
    let w = rules().expect("rules").weights;
    let pts = |places: &[usize]| rule_points(25.0, places, &w);
    assert_eq!(pts(&[1]), 25.0);
    // 4 places: 25 + 3 x 5 % of 25
    assert!((pts(&[4]) - 28.75).abs() < 1e-9);
    // 72 places: the places add at most a quarter of the weight
    assert!((pts(&[72]) - 31.25).abs() < 1e-9);
    // two problems of one place each: 25 + a quarter
    assert!((pts(&[1, 1]) - 31.25).abs() < 1e-9);
    // still at most twice the weight
    assert_eq!(pts(&[72, 72, 72, 72, 72]), 50.0);
    // a table without the place weights: the places of one problem cost nothing more
    let mut old = w;
    old.place_factor = 0.0;
    old.place_cap = 0.0;
    assert_eq!(rule_points(25.0, &[72], &old), 25.0);
}

#[test]
fn text_shows_a_group_once_with_its_places() {
    let f = vec![corner(0, 1.0), corner(2, 1.0), corner(4, 1.0), wall()];
    let (g, _) = group(&f);
    let t = render_text(&f, &g);
    assert!(
        t.starts_with(
            "plate.step: will fail [MACH-SHARP-CORNER] Sharp inside corner: 3 places\n    why: "
        ),
        "{t}"
    );
    assert_eq!(t.matches("    why: ").count(), 2, "{t}");
    assert_eq!(t.matches("suggestion 1:").count(), 2, "{t}");
    assert!(t.contains("    places (3):\n      1. edge between face 0 and face 1: inside corner of faces 0 and 1\n"), "{t}");
    assert!(
        t.contains("      3. edge between face 4 and face 5: "),
        "{t}"
    );
    // a group of one place is the shared form unchanged
    assert!(
        t.ends_with(&format!("\n\n{}\n", findings::render_text(&f[3]))),
        "{t}"
    );
}

#[test]
fn markdown_has_the_summary_and_collapsed_places() {
    let f = vec![corner(0, 1.0), corner(2, 1.0), wall()];
    let (g, _) = group(&f);
    // The finding card of CamCraftLabs#269, once per problem.
    let m = crate::card::markdown(&f, &g);
    assert!(
        m.starts_with("2 problems in 3 places.\n\n- **Sharp inside corner**: 2 places _(will fail, `MACH-SHARP-CORNER`)_\n  - **Measured:** "),
        "{m}"
    );
    assert_eq!(m.matches("  - **Why it matters:** ").count(), 2, "{m}");
    assert_eq!(m.matches("  - **Sources (").count(), 2, "{m}");
    // A group names no single place as its Where; the wall (one place) keeps its Where.
    assert_eq!(m.matches("  - **Where:** ").count(), 1, "{m}");
    assert!(m.contains("  - **Where:** face 0\n"), "{m}");
    let places = m
        .find("  - <details><summary>2 places</summary>\n\n    - edge between face 0 and face 1: inside corner of faces 0 and 1\n    - edge between face 2 and face 3: ")
        .expect(&m);
    // The places come after the fixes and before the sources, which stay last.
    let fix = m.find("  - **Fix:**").expect(&m);
    let src = m.find("  - **Sources (").expect(&m);
    assert!(fix < places && places < src, "{m}");
    assert!(m.contains("\n    </details>\n"), "{m}");
    assert_eq!(crate::card::markdown(&[], &[]), "No findings.\n");
}
