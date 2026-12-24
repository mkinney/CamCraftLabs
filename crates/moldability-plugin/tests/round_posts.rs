//! CamCraftLabs#1169: a plain round post whose ends are rounded by an exactly tangent torus gives
//! no false MOLD-STRIP and gets the draft finding of its cylinder, over a sweep of radius, height
//! and rounding; a real strippable undercut keeps its finding. The posts are those of the issue
//! table (radius, height and rounding of both ends), centred on z = 0, pp, pull +Z, parting -1.
//! Provenance: our own test geometry; the entities are those of ISO 10303-42.

#[allow(dead_code, unused_imports)] // each test file compiles the module for itself
#[path = "../../machinability-web/tests/stepgen/mod.rs"]
mod stepgen;

use stepgen::{Step, X, Z};

/// A plain round post: radius `r`, from z0 to z0 + h, both end edges rounded by `q` (a tangent
/// torus of major r - q, minor q), flat caps of radius r - q at the ends.
fn post(r: f64, h: f64, q: f64, z0: f64) -> String {
    let mut s = Step::new();
    let a = r - q;
    let (zb, zt) = (z0, z0 + h);
    let o = [0.0, 0.0, 0.0];
    let v0 = s.vertex([a, 0.0, zb]);
    let v1 = s.vertex([r, 0.0, zb + q]);
    let v2 = s.vertex([r, 0.0, zt - q]);
    let v3 = s.vertex([a, 0.0, zt]);
    let e0 = s.arc(v0, v0, [0.0, 0.0, zb], Z, X, a);
    let e1 = s.arc(v1, v1, [0.0, 0.0, zb + q], Z, X, r);
    let e2 = s.arc(v2, v2, [0.0, 0.0, zt - q], Z, X, r);
    let e3 = s.arc(v3, v3, [0.0, 0.0, zt], Z, X, a);
    let m0 = s.line(v0, v1);
    let m1 = s.line(v1, v2);
    let m2 = s.line(v2, v3);
    let surf_bottom = s.plane([0.0, 0.0, zb], [0.0, 0.0, -1.0], X);
    let surf_lower = s.torus([0.0, 0.0, zb + q], Z, X, a, q);
    let surf_wall = s.cylinder(o, Z, X, r);
    let surf_upper = s.torus([0.0, 0.0, zt - q], Z, X, a, q);
    let surf_top = s.plane([0.0, 0.0, zt], Z, X);
    let bottom = s.face(surf_bottom, true, &[(e0, true)]);
    let lower = s.face(
        surf_lower,
        true,
        &[(e0, true), (m0, true), (e1, false), (m0, false)],
    );
    let wall = s.face(
        surf_wall,
        true,
        &[(e1, true), (m1, true), (e2, false), (m1, false)],
    );
    let upper = s.face(
        surf_upper,
        true,
        &[(e2, true), (m2, true), (e3, false), (m2, false)],
    );
    let top = s.face(surf_top, true, &[(e3, true)]);
    s.text(&[bottom, lower, wall, upper, top])
}

/// A post of shaft radius `r0` with a head of radius `r1` from z1 up: the annular underside of the
/// head faces down, a real strippable undercut when the step is shallow.
fn ledged_post(r0: f64, r1: f64, z0: f64, z1: f64, z2: f64) -> String {
    let mut s = Step::new();
    let o = [0.0, 0.0, 0.0];
    let vb = s.vertex([r0, 0.0, z0]);
    let vs = s.vertex([r0, 0.0, z1]);
    let vh = s.vertex([r1, 0.0, z1]);
    let vt = s.vertex([r1, 0.0, z2]);
    let c_bot = s.arc(vb, vb, [0.0, 0.0, z0], Z, X, r0);
    let c_st = s.arc(vs, vs, [0.0, 0.0, z1], Z, X, r0);
    let c_hb = s.arc(vh, vh, [0.0, 0.0, z1], Z, X, r1);
    let c_top = s.arc(vt, vt, [0.0, 0.0, z2], Z, X, r1);
    let sm1 = s.line(vb, vs);
    let sm3 = s.line(vh, vt);
    let surf_bot = s.plane([0.0, 0.0, z0], [0.0, 0.0, -1.0], X);
    let surf_shaft = s.cylinder(o, Z, X, r0);
    let surf_ledge = s.plane([0.0, 0.0, z1], [0.0, 0.0, -1.0], X);
    let surf_head = s.cylinder(o, Z, X, r1);
    let surf_top = s.plane([0.0, 0.0, z2], [0.0, 0.0, 1.0], X);
    let f_bot = s.face(surf_bot, true, &[(c_bot, true)]);
    let f_shaft = s.face(
        surf_shaft,
        true,
        &[(c_bot, true), (sm1, true), (c_st, false), (sm1, false)],
    );
    let f_ledge = s.face_with_holes(surf_ledge, true, &[&[(c_hb, true)], &[(c_st, true)]]);
    let f_head = s.face(
        surf_head,
        true,
        &[(c_hb, true), (sm3, true), (c_top, false), (sm3, false)],
    );
    let f_top = s.face(surf_top, true, &[(c_top, true)]);
    s.text(&[f_bot, f_shaft, f_ledge, f_head, f_top])
}

fn read(text: &str) -> machinability::brep::Brep {
    machinability_web::step::read(text).expect("the STEP reads")
}

/// The issue's setup: pp, pull +Z, parting -1.
fn check(b: &machinability::brep::Brep) -> mold::Check {
    let s = mold::Settings {
        pull: [0.0, 0.0, 1.0],
        parting: Some(-1.0),
        material: "pp".into(),
        ..mold::Settings::default()
    };
    mold::check("post", b, &s).expect("the check runs")
}

fn counts(c: &mold::Check, rules: &[&str]) -> Vec<String> {
    c.report
        .findings
        .iter()
        .filter(|f| rules.contains(&f.rule_id.as_str()))
        .map(|f| format!("{}: {}", f.rule_id, f.what))
        .collect()
}

/// The three posts of the issue table: no false MOLD-STRIP, and the cylinder without draft gets
/// the MOLD-DRAFT finding.
#[test]
fn the_three_posts_give_no_strip_and_the_cylinder_its_draft() {
    for (r, h, q) in [(20.0, 40.0, 2.0), (10.0, 20.0, 4.0), (12.0, 24.0, 3.0)] {
        let b = read(&post(r, h, q, -h / 2.0));
        let c = check(&b);
        let false_undercuts = counts(&c, &["MOLD-STRIP", "MOLD-UNDERCUT"]);
        assert!(
            false_undercuts.is_empty(),
            "r{r} h{h} q{q}: false undercut: {false_undercuts:?}"
        );
        let cyl = b
            .faces
            .iter()
            .find(|f| f.kind == "cylinder")
            .map(|f| f.id)
            .expect("a cylinder face");
        let drafted = c
            .report
            .findings
            .iter()
            .any(|f| f.rule_id == "MOLD-DRAFT" && f.what.contains(&format!("F{cyl}")));
        assert!(
            drafted,
            "r{r} h{h} q{q}: no MOLD-DRAFT naming the cylinder F{cyl}: {:?}",
            counts(&c, &["MOLD-DRAFT"])
        );
    }
}

/// A sweep over radius, height and rounding: no false MOLD-STRIP anywhere.
#[test]
fn a_sweep_of_round_posts_gives_no_false_strip() {
    let mut n = 0;
    for r in [4.0, 8.0, 12.0, 20.0, 25.0] {
        for h in [1.5 * r, 2.0 * r, 3.0 * r] {
            for q in [0.5, 1.0, 2.0, 3.0, 4.0] {
                // The torus must not be degenerate (major r - q over minor q), and both
                // roundings must stay clear of the parting plane at z = -1.
                if q >= r / 2.0 || q >= h / 2.0 - 1.0 {
                    continue;
                }
                let b = read(&post(r, h, q, -h / 2.0));
                let c = check(&b);
                let found = counts(&c, &["MOLD-STRIP", "MOLD-UNDERCUT"]);
                assert!(
                    found.is_empty(),
                    "r{r} h{h} q{q}: false undercut: {found:?}"
                );
                n += 1;
            }
        }
    }
    assert!(n >= 20, "only {n} posts swept");
}

/// A real strippable undercut keeps its finding: the shallow ledge of a post with a head holds the
/// part and gives the MOLD-STRIP it always gave.
#[test]
fn a_real_strippable_undercut_keeps_its_finding() {
    let b = read(&ledged_post(20.0, 20.2, -15.0, 5.0, 15.0));
    let c = check(&b);
    let strips = counts(&c, &["MOLD-STRIP"]);
    assert_eq!(strips.len(), 1, "the ledge must strip off: {strips:?}");
}
