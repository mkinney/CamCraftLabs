//! CamCraftLabs#1231: a round part with a narrow step no longer gets a false MOLD-STRIP on the
//! step's ring. The ring of the step faces along the way out and nothing holds it, but its mesh
//! reaches a chord sliver inside the true circle, so a sample of the narrow ring lies over the
//! rounding below and its ray leaves the part through the rim chords of that rounding, which lean
//! against the way out by their chord alone. The exact torus of the rounding (#1169) says no: the
//! ring gives no finding, upright and turned with the pull, over a sweep of radius, rounding and
//! step. The real undercut of a collar 0.3 mm high keeps its finding.
//! Provenance: our own test geometry; the entities are those of ISO 10303-42.

#![allow(dead_code, unused_imports)] // each test file compiles the module for itself
#[path = "../../machinability-web/tests/stepgen/mod.rs"]
mod stepgen;

use stepgen::{Step, X, Z};

type P = [f64; 3];

/// A round part of radius `r` from z0 to z0 + h, both ends rounded by `q` (a tangent torus of
/// major r - q, minor q), a straight axial hole of radius `rh`, and a step out to `rs` at mid
/// height: the shaft below is radius `r`, the head above is radius `rs`. The wide end leaves
/// last. Every point and axis goes through `t`, so the part can be turned with the pull.
fn stepped(r: f64, rs: f64, rh: f64, h: f64, q: f64, z0: f64, t: &dyn Fn(P) -> P) -> String {
    let mut s = Step::new();
    let (o, down) = (t([0.0, 0.0, 0.0]), t([0.0, -1.0, 0.0]));
    let (za, xa) = (t(Z), t(X));
    let (zb, zm, zt) = (z0, z0 + h / 2.0, z0 + h);
    let ab = r - q;
    let as_ = rs - q;
    let vb0 = s.vertex(t([ab, 0.0, zb]));
    let vb1 = s.vertex(t([r, 0.0, zb + q]));
    let vt0 = s.vertex(t([as_, 0.0, zt]));
    let vt1 = s.vertex(t([rs, 0.0, zt - q]));
    let vs0 = s.vertex(t([r, 0.0, zm]));
    let vs1 = s.vertex(t([rs, 0.0, zm]));
    let vh0 = s.vertex(t([rh, 0.0, zb]));
    let vh1 = s.vertex(t([rh, 0.0, zt]));
    let c_b_cap = s.arc(vb0, vb0, t([0.0, 0.0, zb]), za, xa, ab);
    let c_b_tor = s.arc(vb1, vb1, t([0.0, 0.0, zb + q]), za, xa, r);
    let c_t_tor = s.arc(vt1, vt1, t([0.0, 0.0, zt - q]), za, xa, rs);
    let c_t_cap = s.arc(vt0, vt0, t([0.0, 0.0, zt]), za, xa, as_);
    let c_step_in = s.arc(vs0, vs0, t([0.0, 0.0, zm]), za, xa, r);
    let c_step_out = s.arc(vs1, vs1, t([0.0, 0.0, zm]), za, xa, rs);
    let c_hole_b = s.arc(vh0, vh0, t([0.0, 0.0, zb]), za, xa, rh);
    let c_hole_t = s.arc(vh1, vh1, t([0.0, 0.0, zt]), za, xa, rh);
    // The seams of the roundings run along the tube.
    let m_b = s.arc(vb0, vb1, t([ab, 0.0, zb + q]), down, xa, q);
    let m_t = s.arc(vt1, vt0, t([as_, 0.0, zt - q]), down, xa, q);
    let sm_shaft = s.line(vb1, vs0);
    let sm_head = s.line(vs1, vt1);
    let sm_hole = s.line(vh0, vh1);
    let surf_bot = s.plane(t([0.0, 0.0, zb]), t([0.0, 0.0, -1.0]), xa);
    let surf_top = s.plane(t([0.0, 0.0, zt]), za, xa);
    let surf_ring = s.plane(t([0.0, 0.0, zm]), t([0.0, 0.0, -1.0]), xa);
    let surf_tor_b = s.torus(t([0.0, 0.0, zb + q]), za, xa, ab, q);
    let surf_tor_t = s.torus(t([0.0, 0.0, zt - q]), za, xa, as_, q);
    let surf_shaft = s.cylinder(o, za, xa, r);
    let surf_head = s.cylinder(o, za, xa, rs);
    let surf_hole = s.cylinder(o, za, xa, rh);
    let f_bot = s.face_with_holes(surf_bot, true, &[&[(c_b_cap, true)], &[(c_hole_b, true)]]);
    let f_top = s.face_with_holes(surf_top, true, &[&[(c_t_cap, true)], &[(c_hole_t, true)]]);
    let f_ring = s.face_with_holes(
        surf_ring,
        true,
        &[&[(c_step_out, true)], &[(c_step_in, true)]],
    );
    let f_tor_b = s.face(
        surf_tor_b,
        true,
        &[(c_b_cap, true), (m_b, true), (c_b_tor, false), (m_b, false)],
    );
    let f_tor_t = s.face(
        surf_tor_t,
        true,
        &[(c_t_tor, true), (m_t, true), (c_t_cap, false), (m_t, false)],
    );
    let f_shaft = s.face(
        surf_shaft,
        true,
        &[
            (c_b_tor, true),
            (sm_shaft, true),
            (c_step_in, false),
            (sm_shaft, false),
        ],
    );
    let f_head = s.face(
        surf_head,
        true,
        &[
            (c_step_out, true),
            (sm_head, true),
            (c_t_tor, false),
            (sm_head, false),
        ],
    );
    let f_hole = s.face(
        surf_hole,
        false,
        &[
            (c_hole_b, false),
            (sm_hole, true),
            (c_hole_t, true),
            (sm_hole, false),
        ],
    );
    s.text(&[
        f_bot, f_tor_b, f_shaft, f_ring, f_head, f_tor_t, f_top, f_hole,
    ])
}

/// A post of radius `r`, both ends rounded by `q`, hole `rh`, with a square collar band from
/// `z1` to `z2` standing out to `rb`: its top ring faces against a pull of -Z, a real undercut.
#[allow(clippy::too_many_arguments)]
fn collar(r: f64, rb: f64, rh: f64, h: f64, q: f64, z0: f64, z1: f64, z2: f64) -> String {
    let mut s = Step::new();
    let o = [0.0, 0.0, 0.0];
    let down = [0.0, -1.0, 0.0];
    let (zb, zt) = (z0, z0 + h);
    let ab = r - q;
    let vb0 = s.vertex([ab, 0.0, zb]);
    let vb1 = s.vertex([r, 0.0, zb + q]);
    let vt0 = s.vertex([ab, 0.0, zt]);
    let vt1 = s.vertex([r, 0.0, zt - q]);
    let vs1 = s.vertex([r, 0.0, z1]);
    let vs2 = s.vertex([r, 0.0, z2]);
    let v1o = s.vertex([rb, 0.0, z1]);
    let v2o = s.vertex([rb, 0.0, z2]);
    let vh0 = s.vertex([rh, 0.0, zb]);
    let vh1 = s.vertex([rh, 0.0, zt]);
    let c_b_cap = s.arc(vb0, vb0, [0.0, 0.0, zb], Z, X, ab);
    let c_b_tor = s.arc(vb1, vb1, [0.0, 0.0, zb + q], Z, X, r);
    let c_t_tor = s.arc(vt1, vt1, [0.0, 0.0, zt - q], Z, X, r);
    let c_t_cap = s.arc(vt0, vt0, [0.0, 0.0, zt], Z, X, ab);
    let c_s1 = s.arc(vs1, vs1, [0.0, 0.0, z1], Z, X, r);
    let c_s2 = s.arc(vs2, vs2, [0.0, 0.0, z2], Z, X, r);
    let c_1o = s.arc(v1o, v1o, [0.0, 0.0, z1], Z, X, rb);
    let c_2o = s.arc(v2o, v2o, [0.0, 0.0, z2], Z, X, rb);
    let c_hole_b = s.arc(vh0, vh0, [0.0, 0.0, zb], Z, X, rh);
    let c_hole_t = s.arc(vh1, vh1, [0.0, 0.0, zt], Z, X, rh);
    let m_b = s.arc(vb0, vb1, [ab, 0.0, zb + q], down, X, q);
    let m_t = s.arc(vt1, vt0, [ab, 0.0, zt - q], down, X, q);
    let sm_lo = s.line(vb1, vs1);
    let sm_hi = s.line(vs2, vt1);
    let sm_wall = s.line(v1o, v2o);
    let sm_hole = s.line(vh0, vh1);
    let surf_bot = s.plane([0.0, 0.0, zb], [0.0, 0.0, -1.0], X);
    let surf_top = s.plane([0.0, 0.0, zt], Z, X);
    let surf_ring_b = s.plane([0.0, 0.0, z1], [0.0, 0.0, -1.0], X);
    let surf_ring_t = s.plane([0.0, 0.0, z2], Z, X);
    let surf_tor_b = s.torus([0.0, 0.0, zb + q], Z, X, ab, q);
    let surf_tor_t = s.torus([0.0, 0.0, zt - q], Z, X, ab, q);
    let surf_lo = s.cylinder(o, Z, X, r);
    let surf_wall = s.cylinder(o, Z, X, rb);
    let surf_hole = s.cylinder(o, Z, X, rh);
    let f_bot = s.face_with_holes(surf_bot, true, &[&[(c_b_cap, true)], &[(c_hole_b, true)]]);
    let f_top = s.face_with_holes(surf_top, true, &[&[(c_t_cap, true)], &[(c_hole_t, true)]]);
    let f_ring_b = s.face_with_holes(surf_ring_b, true, &[&[(c_1o, true)], &[(c_s1, true)]]);
    let f_ring_t = s.face_with_holes(surf_ring_t, true, &[&[(c_2o, true)], &[(c_s2, true)]]);
    let f_tor_b = s.face(
        surf_tor_b,
        true,
        &[(c_b_cap, true), (m_b, true), (c_b_tor, false), (m_b, false)],
    );
    let f_tor_t = s.face(
        surf_tor_t,
        true,
        &[(c_t_tor, true), (m_t, true), (c_t_cap, false), (m_t, false)],
    );
    let f_lo = s.face(
        surf_lo,
        true,
        &[
            (c_b_tor, true),
            (sm_lo, true),
            (c_s1, false),
            (sm_lo, false),
        ],
    );
    let f_hi = s.face(
        surf_lo,
        true,
        &[
            (c_s2, true),
            (sm_hi, true),
            (c_t_tor, false),
            (sm_hi, false),
        ],
    );
    let f_wall = s.face(
        surf_wall,
        true,
        &[
            (c_1o, true),
            (sm_wall, true),
            (c_2o, false),
            (sm_wall, false),
        ],
    );
    let f_hole = s.face(
        surf_hole,
        false,
        &[
            (c_hole_b, false),
            (sm_hole, true),
            (c_hole_t, true),
            (sm_hole, false),
        ],
    );
    s.text(&[
        f_bot, f_tor_b, f_lo, f_ring_b, f_wall, f_ring_t, f_hi, f_tor_t, f_top, f_hole,
    ])
}

fn read(text: &str) -> machinability::brep::Brep {
    machinability_web::step::read(text).expect("the STEP reads")
}

/// The issue's setup: the pull along -Z with the wide end leaving last, parting at the default,
/// material pp.
fn check(b: &machinability::brep::Brep, pull: P) -> mold::Check {
    let s = mold::Settings {
        pull,
        parting: None,
        material: "pp".into(),
        ..mold::Settings::default()
    };
    mold::check("part", b, &s).expect("the check runs")
}

/// The undercut findings of a part, as "RULE: what" strings.
fn undercuts(text: &str, pull: P) -> Vec<String> {
    let b = read(text);
    let c = check(&b, pull);
    c.report
        .findings
        .iter()
        .filter(|f| f.rule_id.contains("STRIP") || f.rule_id.contains("UNDERCUT"))
        .map(|f| format!("{}: {}", f.rule_id, f.what))
        .collect()
}

/// Turn about y by `th`, right-handed: the part turned with the pull.
fn tilt(th: f64) -> impl Fn(P) -> P {
    let (c, s) = (th.cos(), th.sin());
    move |v: P| [v[0] * c + v[2] * s, v[1], -v[0] * s + v[2] * c]
}

/// The issue's example: a round part of 8 mm radius with a 3 mm rounding at the end, a straight
/// 3.2 mm radius hole, and a step out to 8.3 mm radius half way up, pulled so that the wide end
/// leaves last (-Z). It gives no MOLD-STRIP, upright and at an angle.
#[test]
fn the_example_gives_no_strip_upright_and_at_an_angle() {
    for th in [0.0, 0.3, 0.6] {
        let t = tilt(th);
        let pull = t([0.0, 0.0, -1.0]);
        let text = stepped(8.0, 8.3, 3.2, 20.0, 3.0, -10.0, &t);
        let found = undercuts(&text, pull);
        assert!(
            found.is_empty(),
            "tilt {th}, pull {pull:?}: false undercut: {found:?}"
        );
    }
}

/// A sweep over radius, rounding and step, upright and turned with the pull: no false MOLD-STRIP
/// anywhere, the six that were left at a 1 mm step on the 18 and 25 mm posts included.
#[test]
fn a_sweep_of_stepped_parts_gives_no_false_strip() {
    let mut n = 0;
    for r in [5.0, 8.0, 12.0, 18.0, 25.0] {
        for q in [0.5, 1.0, 2.0, 3.0] {
            // The torus must not be degenerate (major r - q over minor q).
            if q >= r / 2.0 {
                continue;
            }
            for step in [0.3, 1.0] {
                for th in [0.0, 0.5] {
                    let t = tilt(th);
                    let pull = t([0.0, 0.0, -1.0]);
                    let h = 2.5 * r;
                    let text = stepped(r, r + step, 0.3 * r, h, q, -h / 2.0, &t);
                    let found = undercuts(&text, pull);
                    assert!(
                        found.is_empty(),
                        "r{r} q{q} step{step} tilt{th}: false undercut: {found:?}"
                    );
                    n += 1;
                }
            }
        }
    }
    assert!(n >= 20, "only {n} parts swept");
}

/// The real undercut of a collar 0.3 mm high keeps its finding: the top ring of the collar faces
/// against the pull and holds the part, while the bottom ring, which faces along it, gives no
/// finding of its own.
#[test]
fn a_collar_03_high_keeps_its_real_undercut() {
    const Z1: f64 = -0.15;
    const Z2: f64 = 0.15;
    let text = collar(8.0, 8.3, 3.2, 20.0, 3.0, -10.0, Z1, Z2);
    let found = undercuts(&text, [0.0, 0.0, -1.0]);
    assert_eq!(
        found.len(),
        1,
        "the collar must keep one undercut: {found:?}"
    );
    assert!(found[0].starts_with("MOLD-UNDERCUT"), "{found:?}");
    // It names the collar's top ring (the real hook) and not its bottom ring.
    let b = read(&text);
    let at = |z: f64| {
        b.faces
            .iter()
            .find(|f| {
                f.kind == "plane" && f.normal[2] > 0.99 && (f.origin.unwrap()[2] - z).abs() < 1e-6
            })
            .map(|f| format!("F{}", f.id))
            .expect("a plane face at that height")
    };
    let top = at(Z2);
    let bottom = format!("F{}", {
        b.faces
            .iter()
            .find(|f| {
                f.kind == "plane" && f.normal[2] < -0.99 && (f.origin.unwrap()[2] - Z1).abs() < 1e-6
            })
            .map(|f| f.id)
            .expect("a plane face at that height")
    });
    assert!(
        found[0].contains(&top),
        "no finding on the top ring {top}: {found:?}"
    );
    assert!(
        !found[0].contains(&bottom),
        "the bottom ring {bottom} is no hook: {found:?}"
    );
}
