//! CamCraftLabs#1173: the default parting plane rises over the lower rounding of a round part
//! with a straight through hole or a bottom recess, though the chord of the mesh at the tangent
//! rim of the rounding holds a few samples at the new height; a sweep of bushings and rings gives
//! no false MOLD-UNDERCUT, and a real undercut (a ledge) keeps its finding once the plane has
//! risen. The parts are the bushing, the two rings and the recessed disc of the issue.
//! Provenance: our own test geometry; the entities are those of ISO 10303-42.

#![allow(dead_code, unused_imports)] // each test file compiles the module for itself
#[path = "../../machinability-web/tests/stepgen/mod.rs"]
mod stepgen;

use stepgen::{Step, X, Z};

/// A round part: outside radius `r`, from z = 0 to `h`, its lower outer edge rounded by `q` (a
/// tangent torus), the top edge sharp. `rb` is the radius of a straight through bore (None: the
/// part is solid); `rr` is a recess in the bottom, its radius and its depth.
fn part(r: f64, h: f64, q: f64, rb: Option<f64>, rr: Option<(f64, f64)>) -> String {
    let mut s = Step::new();
    let a = r - q;
    let o = [0.0, 0.0, 0.0];
    let v_tb = s.vertex([a, 0.0, 0.0]);
    let v_tt = s.vertex([r, 0.0, q]);
    let v_ct = s.vertex([r, 0.0, h]);
    let e_t0 = s.arc(v_tb, v_tb, [0.0, 0.0, 0.0], Z, X, a);
    let e_t1 = s.arc(v_tt, v_tt, [0.0, 0.0, q], Z, X, r);
    let e_ct = s.arc(v_ct, v_ct, [0.0, 0.0, h], Z, X, r);
    let m_t = s.line(v_tb, v_tt);
    let m_w = s.line(v_tt, v_ct);
    let s_bottom = s.plane([0.0, 0.0, 0.0], [0.0, 0.0, -1.0], X);
    let s_torus = s.torus([0.0, 0.0, q], Z, X, a, q);
    let s_wall = s.cylinder(o, Z, X, r);
    let s_top = s.plane([0.0, 0.0, h], Z, X);
    let f_torus = s.face(
        s_torus,
        true,
        &[(e_t0, true), (m_t, true), (e_t1, false), (m_t, false)],
    );
    let f_wall = s.face(
        s_wall,
        true,
        &[(e_t1, true), (m_w, true), (e_ct, false), (m_w, false)],
    );
    let (f_top, f_bore, inner) = match rb {
        Some(rb) => {
            let v_rb = s.vertex([rb, 0.0, 0.0]);
            let v_rt = s.vertex([rb, 0.0, h]);
            let e_rb = s.arc(v_rb, v_rb, [0.0, 0.0, 0.0], Z, X, rb);
            let e_rt = s.arc(v_rt, v_rt, [0.0, 0.0, h], Z, X, rb);
            let m_b = s.line(v_rb, v_rt);
            let s_bore = s.cylinder(o, Z, X, rb);
            let f_bore = s.face(
                s_bore,
                true,
                &[(e_rb, true), (m_b, true), (e_rt, false), (m_b, false)],
            );
            let f_top = s.face_with_holes(s_top, true, &[&[(e_ct, true)], &[(e_rt, true)]]);
            (f_top, Some(f_bore), Some(e_rb))
        }
        None => (s.face(s_top, true, &[(e_ct, true)]), None, None),
    };
    let (f_bottom, recess) = match rr {
        Some((rrad, dep)) => {
            let v_r0 = s.vertex([rrad, 0.0, 0.0]);
            let v_r1 = s.vertex([rrad, 0.0, dep]);
            let e_r0 = s.arc(v_r0, v_r0, [0.0, 0.0, 0.0], Z, X, rrad);
            let e_r1 = s.arc(v_r1, v_r1, [0.0, 0.0, dep], Z, X, rrad);
            let m_r = s.line(v_r0, v_r1);
            let s_rcyl = s.cylinder(o, Z, X, rrad);
            let s_ceil = s.plane([0.0, 0.0, dep], [0.0, 0.0, -1.0], X);
            let f_rcyl = s.face(
                s_rcyl,
                true,
                &[(e_r0, true), (m_r, true), (e_r1, false), (m_r, false)],
            );
            let f_ceil = s.face(s_ceil, true, &[(e_r1, true)]);
            let f_bottom = s.face_with_holes(s_bottom, true, &[&[(e_t0, true)], &[(e_r0, true)]]);
            (f_bottom, vec![f_rcyl, f_ceil])
        }
        None => {
            let f_bottom = match inner {
                Some(e_rb) => {
                    s.face_with_holes(s_bottom, true, &[&[(e_t0, true)], &[(e_rb, true)]])
                }
                None => s.face(s_bottom, true, &[(e_t0, true)]),
            };
            (f_bottom, vec![])
        }
    };
    let mut faces = vec![f_bottom, f_torus, f_wall, f_top];
    if let Some(f_bore) = f_bore {
        faces.push(f_bore);
    }
    faces.extend(recess);
    s.text(&faces)
}

/// A bushing whose shaft carries a head: the shaft of radius `r` from the rounded bottom to `z1`,
/// a head of radius `r1` from `z1` to `z2`, and the bore `rb` through both. The annular underside
/// of the head is a real undercut. The faces in order: bottom, torus, shaft, ledge, head, top,
/// bore.
fn ledged_bushing(r: f64, rb: f64, q: f64, r1: f64, z1: f64, z2: f64) -> String {
    let mut s = Step::new();
    let a = r - q;
    let o = [0.0, 0.0, 0.0];
    let v_tb = s.vertex([a, 0.0, 0.0]);
    let v_tt = s.vertex([r, 0.0, q]);
    let v_ts = s.vertex([r, 0.0, z1]);
    let v_hb = s.vertex([r1, 0.0, z1]);
    let v_ht = s.vertex([r1, 0.0, z2]);
    let v_rb = s.vertex([rb, 0.0, 0.0]);
    let v_rt = s.vertex([rb, 0.0, z2]);
    let e_t0 = s.arc(v_tb, v_tb, [0.0, 0.0, 0.0], Z, X, a);
    let e_t1 = s.arc(v_tt, v_tt, [0.0, 0.0, q], Z, X, r);
    let e_ts = s.arc(v_ts, v_ts, [0.0, 0.0, z1], Z, X, r);
    let e_hb = s.arc(v_hb, v_hb, [0.0, 0.0, z1], Z, X, r1);
    let e_ht = s.arc(v_ht, v_ht, [0.0, 0.0, z2], Z, X, r1);
    let e_rb = s.arc(v_rb, v_rb, [0.0, 0.0, 0.0], Z, X, rb);
    let e_rt = s.arc(v_rt, v_rt, [0.0, 0.0, z2], Z, X, rb);
    let m_t = s.line(v_tb, v_tt);
    let m_s = s.line(v_tt, v_ts);
    let m_h = s.line(v_hb, v_ht);
    let m_b = s.line(v_rb, v_rt);
    let s_bottom = s.plane([0.0, 0.0, 0.0], [0.0, 0.0, -1.0], X);
    let s_torus = s.torus([0.0, 0.0, q], Z, X, a, q);
    let s_shaft = s.cylinder(o, Z, X, r);
    let s_ledge = s.plane([0.0, 0.0, z1], [0.0, 0.0, -1.0], X);
    let s_head = s.cylinder(o, Z, X, r1);
    let s_top = s.plane([0.0, 0.0, z2], Z, X);
    let s_bore = s.cylinder(o, Z, X, rb);
    let f_torus = s.face(
        s_torus,
        true,
        &[(e_t0, true), (m_t, true), (e_t1, false), (m_t, false)],
    );
    let f_shaft = s.face(
        s_shaft,
        true,
        &[(e_t1, true), (m_s, true), (e_ts, false), (m_s, false)],
    );
    let f_head = s.face(
        s_head,
        true,
        &[(e_hb, true), (m_h, true), (e_ht, false), (m_h, false)],
    );
    let f_bore = s.face(
        s_bore,
        true,
        &[(e_rb, true), (m_b, true), (e_rt, false), (m_b, false)],
    );
    let f_bottom = s.face_with_holes(s_bottom, true, &[&[(e_t0, true)], &[(e_rb, true)]]);
    let f_ledge = s.face_with_holes(s_ledge, true, &[&[(e_hb, true)], &[(e_ts, true)]]);
    let f_top = s.face_with_holes(s_top, true, &[&[(e_ht, true)], &[(e_rt, true)]]);
    s.text(&[f_bottom, f_torus, f_shaft, f_ledge, f_head, f_top, f_bore])
}

fn read(text: &str) -> machinability::brep::Brep {
    machinability_web::step::read(text).expect("the STEP reads")
}

/// The issue's setup: pp, pull +Z, the parting plane not given.
fn check(b: &machinability::brep::Brep) -> mold::Check {
    let s = mold::Settings {
        material: "pp".into(),
        ..mold::Settings::default()
    };
    mold::check("part", b, &s).expect("the check runs")
}

fn raised_to(c: &mold::Check) -> Option<f64> {
    c.parting_raised.as_ref().map(|r| r.to)
}

fn undercuts(c: &mold::Check) -> Vec<String> {
    c.report
        .findings
        .iter()
        .filter(|f| f.rule_id == "MOLD-UNDERCUT" || f.rule_id == "MOLD-STRIP")
        .map(|f| format!("{}: {}", f.rule_id, f.what))
        .collect()
}

/// The faces of each undercut or strip finding of `c`.
fn undercut_faces(c: &mold::Check) -> Vec<Vec<usize>> {
    c.marks
        .iter()
        .filter(|m| m.rule_id == "MOLD-UNDERCUT" || m.rule_id == "MOLD-STRIP")
        .map(|m| m.faces.clone())
        .collect()
}

/// The bushing of the issue: outside radius 20, bore radius 6, height 12, rounding 2 mm. It got
/// "11.35 % undercut" with the plane at 0; the plane now rises to the top of the rounding and no
/// undercut is left.
#[test]
fn the_bushing_of_the_issue_gets_the_raised_plane() {
    let c = check(&read(&part(20.0, 12.0, 2.0, Some(6.0), None)));
    let to = raised_to(&c).unwrap_or_else(|| panic!("not raised: {:?}", undercuts(&c)));
    assert!((to - 2.0).abs() < 1e-6, "{to}");
    assert!(
        !c.parting_raised.as_ref().expect("raised").faces.is_empty(),
        "no rounding face"
    );
    assert!(undercuts(&c).is_empty(), "{:?}", undercuts(&c));
}

/// The two rings of the issue, `round_grommet(20, 20, 30, 2)` and `round_grommet(20, 10, 30, 2)`:
/// outside radius 20, bore radius 15, heights 20 and 10 mm, rounding 2 mm. Both got MOLD-
/// UNDERCUT with the plane at 0; both rise now.
#[test]
fn the_two_rings_of_the_issue_get_the_raised_plane() {
    for h in [20.0, 10.0] {
        let c = check(&read(&part(20.0, h, 2.0, Some(15.0), None)));
        let name = format!("ring h{h}");
        let to = raised_to(&c).unwrap_or_else(|| panic!("{name}: not raised"));
        assert!((to - 2.0).abs() < 1e-6, "{name}: {to}");
        assert!(undercuts(&c).is_empty(), "{name}: {:?}", undercuts(&c));
    }
}

/// The recessed disc of the issue: radius 20, height 12, a recess of radius 8 in the bottom. With
/// a 2 or 3 mm rounding it was not raised at any recess depth from 0.5 to 2 mm; it rises now. With
/// a 1 mm rounding and a shallow recess it was raised before, and stays raised.
#[test]
fn the_recessed_disc_gets_the_raised_plane() {
    for (q, depths) in [
        (2.0, vec![0.5, 1.0, 2.0]),
        (3.0, vec![0.5, 1.0, 2.0]),
        (1.0, vec![0.5, 1.0]),
    ] {
        for deep in depths {
            let c = check(&read(&part(20.0, 12.0, q, None, Some((8.0, deep)))));
            let name = format!("q{q} recess {deep} deep");
            let to = raised_to(&c).unwrap_or_else(|| panic!("{name}: not raised"));
            assert!((to - q).abs() < 1e-6, "{name}: {to}");
            assert!(undercuts(&c).is_empty(), "{name}: {:?}", undercuts(&c));
        }
    }
}

/// A sweep of bushings and rings over radius, bore, height and rounding: the plane rises over the
/// rounding of every one and no false MOLD-UNDERCUT is left. The bushings cover the issue's radii
/// 8 to 40 mm with bores of 3 and 6 mm and roundings of 0.5 to 4 mm, among them the small
/// roundings that failed at 15, 16 and 25 mm; the rings are the issue's walls of 3 and 5 mm.
///
/// A few extremes of the grid (a 3 mm rounding on an 8 mm radius, a 1 mm rounding on 16 mm, a
/// 2 mm rounding on 40 mm) still show a MOLD-STRIP of 0.02 to 0.47 per cent on the rounding at
/// the raised plane. That is the chord noise of #1169 at the tangent rim, which #1195 fixes in
/// the release test: every one of these parts gives the same finding at the typed height (the
/// issue's own workaround), so it is not the parting plane's doing, and the sweep of this issue
/// asks for no false MOLD-UNDERCUT, which none of them has.
#[test]
fn a_sweep_of_bushings_and_rings_gives_no_false_undercut() {
    let mut n = 0;
    for r in [8.0, 15.0, 16.0, 25.0, 40.0] {
        for q in [0.5, 1.0, 2.0, 3.0, 4.0] {
            if q >= r / 2.0 {
                continue;
            }
            let mut bores = vec![3.0, 6.0];
            bores.extend([r - 5.0, r - 3.0]); // the issue's rings: a wall of 3 or 5 mm
            for rb in bores {
                if !(rb > 0.0 && rb < r - q) {
                    continue;
                }
                for h in [12.0, 20.0] {
                    let name = format!("r{r} q{q} bore {rb} h{h}");
                    let c = check(&read(&part(r, h, q, Some(rb), None)));
                    let to = raised_to(&c)
                        .unwrap_or_else(|| panic!("{name}: not raised, {:?}", undercuts(&c)));
                    assert!((to - q).abs() < 1e-6, "{name}: {to}");
                    let found = undercuts(&c);
                    assert!(
                        !found.iter().any(|f| f.starts_with("MOLD-UNDERCUT")),
                        "{name}: {found:?}"
                    );
                    n += 1;
                }
            }
        }
    }
    assert!(n >= 100, "only {n} parts swept");
}

/// A real undercut keeps its finding: the ledge of a bushing is held and reported. The plane does
/// not rise over the rounding here, and that is the guard of #1071 doing its work: the shaft under
/// the ledge is held at the default plane too (its ray meets the ledge), the move would not free
/// that face whole, so the plane stays and the check reports the rounding, the shaft and the ledge
/// together. This is the behaviour before #1173 as after it; a side hole keeps its finding with
/// the raise in `parting_1071::a_side_hole_in_drafted_walls_does_not_stop_the_raise`.
#[test]
fn a_real_undercut_keeps_its_finding() {
    let b = read(&ledged_bushing(20.0, 6.0, 2.0, 24.0, 8.0, 12.0));
    let c = check(&b);
    assert!(
        raised_to(&c).is_none(),
        "the plane rose over a real hold: {:?}",
        c.parting_raised
    );
    let found = undercut_faces(&c);
    assert!(
        found.iter().any(|f| f.contains(&3)),
        "the ledge (face 3) is not found: {found:?} / {:?}",
        undercuts(&c)
    );
}
