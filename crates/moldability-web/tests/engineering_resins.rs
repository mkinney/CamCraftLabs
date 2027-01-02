//! The two examples of CamCraftLabs#609 (engineering resins), as STL parts read by the page's
//! reader: an open box with a 2 mm wall and 0.5 deg of outside draft passes MOLD-DRAFT in ABS and
//! fails it in glass-filled PA66 (at least 1 deg on every face along the pull, DARCOM-P 706-314);
//! a round tube with an inside bead of 4 % undercut strips off in acetal (MOLD-STRIP, limit 5 %)
//! and cannot be stripped in glass-filled PA66 (MOLD-UNDERCUT, limit 3 %).

use findings::Severity;
use machinability::brep::Brep;
use moldability_web::stl;
use std::f64::consts::TAU;

type V = [f64; 3];

/// A text STL file of the triangles, with full double precision (the draft limit is exact).
fn read(tris: &[[V; 3]]) -> Brep {
    let mut s = String::from("solid t\n");
    for t in tris {
        s.push_str("facet normal 0 0 0\nouter loop\n");
        for p in t {
            s.push_str(&format!("vertex {:.17} {:.17} {:.17}\n", p[0], p[1], p[2]));
        }
        s.push_str("endloop\nendfacet\n");
    }
    s.push_str("endsolid t\n");
    stl::read(s.as_bytes(), 1.0).expect("part")
}

/// Two triangles of the quad a, b, c, d (in order round its edge).
fn quad(out: &mut Vec<[V; 3]>, [a, b, c, d]: [V; 4]) {
    out.push([a, b, c]);
    out.push([a, c, d]);
}

/// The corners of the rectangle of half sizes (x, y) at height z, counter-clockwise from above.
fn rect(x: f64, y: f64, z: f64) -> [V; 4] {
    [[-x, -y, z], [x, -y, z], [x, y, z], [-x, y, z]]
}

/// An open box 60 x 40 x 20 mm at the top, 2 mm wall at the rim and 2 mm floor, opening up
/// (+Z): its outside faces lean `outside` deg, its inside faces `inside` deg.
fn open_box(outside: f64, inside: f64) -> Brep {
    let (h, w, floor) = (20.0, 2.0, 2.0);
    let (to, ti) = (outside.to_radians().tan(), inside.to_radians().tan());
    let top = rect(30.0, 20.0, h);
    let bottom = rect(30.0 + h * to, 20.0 + h * to, 0.0);
    let rim = rect(30.0 - w, 20.0 - w, h);
    let deep = (h - floor) * ti;
    let cavity = rect(30.0 - w - deep, 20.0 - w - deep, floor);
    let mut t = Vec::new();
    // The bottom faces down: its corners clockwise from above.
    quad(&mut t, [bottom[0], bottom[3], bottom[2], bottom[1]]);
    quad(&mut t, cavity);
    for i in 0..4 {
        let j = (i + 1) % 4;
        quad(&mut t, [bottom[i], bottom[j], top[j], top[i]]);
        quad(&mut t, [top[i], top[j], rim[j], rim[i]]);
        quad(&mut t, [rim[i], rim[j], cavity[j], cavity[i]]);
    }
    read(&t)
}

/// A round tube along Z, closed by a floor 2 mm thick, `n` segments round: inside radius `ri`,
/// outside radius `ro`, 20 mm long, with an inside bead of radius `rb` from z 8 to 10. In an open
/// tube a core from each side would meet at the bead, and nothing is held (CamCraftLabs#1670).
fn tube_with_bead(ri: f64, ro: f64, rb: f64, n: usize) -> Brep {
    let p = [
        [0.0, 0.0],
        [ro, 0.0],
        [ro, 20.0],
        [ri, 20.0],
        [ri, 10.0],
        [rb, 10.0],
        [rb, 8.0],
        [ri, 8.0],
        [ri, 2.0],
        [0.0, 2.0],
    ];
    let at = |i: usize, k: usize| -> V {
        let a = TAU * (k % n) as f64 / n as f64;
        let [r, z] = p[i];
        [r * a.cos(), r * a.sin(), z]
    };
    let mut t = Vec::new();
    for i in 0..p.len() - 1 {
        for k in 0..n {
            // At the axis one triangle of the two has no area.
            if p[i + 1][0] > 0.0 {
                t.push([at(i, k), at(i + 1, k + 1), at(i + 1, k)]);
            }
            if p[i][0] > 0.0 {
                t.push([at(i, k), at(i, k + 1), at(i + 1, k + 1)]);
            }
        }
    }
    read(&t)
}

fn check(b: &Brep, material: &str) -> mold::Check {
    let s = mold::Settings {
        material: material.into(),
        ..mold::Settings::default()
    };
    mold::check("example", b, &s).expect("check")
}

fn of<'a>(c: &'a mold::Check, rule: &str) -> Vec<&'a findings::Finding> {
    c.report
        .findings
        .iter()
        .filter(|f| f.rule_id == rule)
        .collect()
}

#[test]
fn an_open_box_with_half_a_degree_of_outside_draft_passes_in_abs_and_fails_in_glass_filled_pa66() {
    let b = open_box(0.5, 1.5);
    let abs = check(&b, "abs");
    assert!(
        of(&abs, "MOLD-DRAFT").is_empty(),
        "{:?}",
        abs.report.findings
    );
    assert!(
        abs.nominal_wall.is_some_and(|t| (2.0..2.6).contains(&t)),
        "{:?}",
        abs.nominal_wall
    );
    assert!(of(&abs, "MOLD-WALL").is_empty(), "2 mm is in ABS's range");

    let gf = check(&b, "pa66-gf");
    let drafts = of(&gf, "MOLD-DRAFT");
    assert_eq!(drafts.len(), 1, "{:?}", gf.report.findings);
    let d = drafts[0];
    assert!(d.what.contains("outside (cavity) faces"), "{}", d.what);
    assert_eq!(d.why.limit.as_deref(), Some("at least 1 deg"));
    assert!(d.why.text.contains("DARCOM-P 706-314"), "{}", d.why.text);
    assert!(d.why.text.contains("p. 6-2"), "{}", d.why.text);
    // The offered draft step takes the faces to the material's 1 deg.
    let script = gf.draft_script.as_ref().expect("draft script");
    assert_eq!(script["commands"][0]["params"]["angle"], "1 deg");
    // No page gives a wall range for the resin: a note says the wall is not checked.
    let walls = of(&gf, "MOLD-WALL");
    assert_eq!(walls.len(), 1);
    assert_eq!(walls[0].severity, Severity::Note);
    assert!(walls[0].what.contains("not checked"), "{}", walls[0].what);
    assert!(
        walls[0]
            .why
            .limit
            .as_deref()
            .is_some_and(|l| l.contains("OPEN-RESIN-WALL"))
    );
    // The box's floor meets its walls in sharp inside corners (U sections): the glass-filled
    // grade's bend note goes with them, and ABS has none.
    let corners = of(&gf, "MOLD-CORNER");
    assert!(!corners.is_empty(), "{:?}", gf.report.findings);
    for f in corners {
        assert!(f.why.text.contains("L or U section"), "{}", f.why.text);
    }
    for f in of(&abs, "MOLD-CORNER") {
        assert!(!f.why.text.contains("L or U section"), "{}", f.why.text);
    }
}

/// The measured undercut is 4 % within the search's step (the sample stands 1 um off its face).
fn about_four(f: &findings::Finding) -> bool {
    f.why
        .measured
        .as_deref()
        .and_then(|m| m.strip_suffix(" % undercut"))
        .and_then(|m| m.parse::<f64>().ok())
        .is_some_and(|p| (p - 4.0).abs() <= 0.02)
}

#[test]
fn a_tube_with_a_four_per_cent_inside_bead_strips_in_acetal_and_not_in_glass_filled_pa66() {
    // (10.4 - 10.0) / 10.0 = 4 %.
    let b = tube_with_bead(10.4, 12.4, 10.0, 64);
    let pom = check(&b, "pom");
    let strip = of(&pom, "MOLD-STRIP");
    assert_eq!(strip.len(), 1, "{:?}", pom.report.findings);
    assert!(of(&pom, "MOLD-UNDERCUT").is_empty());
    assert!(about_four(strip[0]), "{:?}", strip[0].why.measured);
    assert_eq!(
        strip[0].why.limit.as_deref(),
        Some("under 5 % for pom to strip off")
    );

    let gf = check(&b, "pa66-gf");
    let under = of(&gf, "MOLD-UNDERCUT");
    assert_eq!(under.len(), 1, "{:?}", gf.report.findings);
    assert!(of(&gf, "MOLD-STRIP").is_empty());
    assert!(about_four(under[0]), "{:?}", under[0].why.measured);
    assert_eq!(
        under[0].why.limit.as_deref(),
        Some("under 3 % for pa66-gf to strip off")
    );

    // Unfilled PA66 has no strip limit from a page (OPEN-PA66-STRIP): nothing is stripped.
    let pa66 = check(&b, "pa66");
    let held = of(&pa66, "MOLD-UNDERCUT");
    assert_eq!(held.len(), 1, "{:?}", pa66.report.findings);
    assert!(
        held[0]
            .why
            .limit
            .as_deref()
            .is_some_and(|l| l.contains("OPEN-PA66-STRIP"))
    );
}
