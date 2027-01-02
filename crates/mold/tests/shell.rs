//! The look at the rigid shell of a silicone mold (CamCraftLabs#961, RESIN-SHELL), on synthetic
//! bodies, each with an answer worked by hand.
//! Provenance: our own parts and sums.

#[path = "support/cut_box.rs"]
mod cut_box;
#[path = "support/shells.rs"]
mod shells;

use cut_box::{P, brep, cut_box, face};
use machinability::brep::Brep;
use mold::shell::{Half, shell};
use shells::{body, depth, look, moved, near};
use std::f64::consts::PI;

/// A bar of 30 mm.
fn bar(outline: &[[f64; 2]]) -> Brep {
    shells::bar(outline, 30.0)
}

const DOWN: P = [0.0, 0.0, -1.0];
const UP: P = [0.0, 0.0, 1.0];

/// Silicone of 40 x 30 x 20 mm in a tray with walls and a floor of 10 mm, open at the top.
const TRAY: P = [60.0, 50.0, 30.0];
const ROOM: (P, P) = ([10.0, 10.0, 10.0], [50.0, 40.0, 31.0]);

fn silicone() -> Brep {
    moved(cut_box([40.0, 30.0, 20.0], &[]), ROOM.0)
}

#[test]
fn a_tray_comes_off_downward_and_its_straight_walls_are_named() {
    let s = look(silicone(), vec![("tray", cut_box(TRAY, &[ROOM]), None)]);
    let h = &s.halves[0];
    assert!(h.chosen && h.in_way.is_empty() && s.report.findings.is_empty());
    assert_eq!(h.pull, DOWN);
    // Four walls of 140 x 20 mm, and a floor of 40 x 30 mm.
    near(h.contact_mm2, 2800.0 + 1200.0, 1e-6);
    near(h.straight_pct, 70.0, 1e-6);
    assert_eq!(h.straight.len(), 4, "{h:?}");
    // Upward the whole block is over the floor: 15 mm to the nearer walls, and through them.
    let s = look(silicone(), vec![("tray", cut_box(TRAY, &[ROOM]), Some(UP))]);
    assert!(depth(&s.halves[0]) > 15.0, "{s:?}");
}

#[test]
fn a_rib_in_a_groove_of_the_silicone_holds_the_tray() {
    // A rib of the tray, 3 mm deep and 4 mm high, in the wall at x = 10. The wall behind it is
    // only 2 mm thick, and its outside is not a way out.
    for wall in [10.0, 2.0] {
        let x = 10.0 - wall;
        let rib = ([10.0, 10.0, 18.0], [13.0, 40.0, 22.0]);
        let skin = moved(
            cut_box(
                [40.0, 30.0, 20.0],
                &[([-1.0, -1.0, 8.0], [3.0, 31.0, 12.0])],
            ),
            ROOM.0,
        );
        // The room of the tray without the rib: below, beside and above it.
        let cuts = [
            ([10.0 - x, 10.0, 10.0], [50.0 - x, 40.0, rib.0[2]]),
            ([rib.1[0] - x, 10.0, 10.0], [50.0 - x, 40.0, 31.0]),
            ([10.0 - x, 10.0, rib.1[2]], [50.0 - x, 40.0, 31.0]),
        ];
        let tray = moved(cut_box([60.0 - x, 50.0, 30.0], &cuts), [x, 0.0, 0.0]);
        let s = look(skin, vec![("tray", tray, Some(DOWN))]);
        near(depth(&s.halves[0]), 3.0, 0.02);
        let hook = &s.halves[0].in_way[0].hook;
        // Held is the roof of the groove's lower lip: it looks up, at z = 18.
        near(hook.at[2], 18.0, 0.01);
        near(hook.area_mm2, 90.0, 10.0);
        assert!(!s.halves[0].in_way[0].rigid);
        let f = &s.report.findings[0];
        assert!(f.what.contains("the silicone skin is in the way"), "{f:?}");
        assert_eq!(
            f.why.measured.as_deref(),
            Some("3.0 mm in the way, measured to the side")
        );
    }
}

#[test]
fn a_leaning_wall_is_draft_one_way_and_a_hook_the_other() {
    // The silicone is 20 mm wide at the bottom and 24 at the top, 20 high; a half beside it.
    let skin = || bar(&[[0.0, 0.0], [20.0, 0.0], [24.0, 20.0], [0.0, 20.0]]);
    let half = || bar(&[[20.0, 0.0], [34.0, 0.0], [34.0, 20.0], [24.0, 20.0]]);
    let s = look(skin(), vec![("half", half(), Some(DOWN))]);
    assert!(s.report.findings.is_empty(), "{s:?}");
    near(s.halves[0].straight_pct, 0.0, 1e-9);
    // Upward the silicone reaches over it by all of the 4 mm.
    let s = look(skin(), vec![("half", half(), Some(UP))]);
    near(depth(&s.halves[0]), 4.0, 0.02);
    // To the side nothing holds it, and that is the way that is chosen.
    let s = look(skin(), vec![("half", half(), None)]);
    assert_eq!(s.halves[0].pull, [1.0, 0.0, 0.0]);
    assert!(s.report.findings.is_empty(), "{s:?}");
}

#[test]
fn a_wall_that_leans_the_wrong_way_a_little_has_no_draft() {
    // 1.1 degrees the wrong way over 10 mm: the silicone reaches over the half by 10 x tan 1.1
    // = 0.19 mm, under the 0.2 mm of a finding. The wall is the whole surface on the silicone.
    let d = 10.0 * 1.1f64.to_radians().tan();
    let skin = bar(&[[0.0, 0.0], [20.0, 0.0], [20.0 + d, 10.0], [0.0, 10.0]]);
    let half = bar(&[[20.0, 0.0], [34.0, 0.0], [34.0, 10.0], [20.0 + d, 10.0]]);
    let s = look(skin, vec![("half", half, Some(UP))]);
    assert!(s.report.findings.is_empty(), "{s:?}");
    near(s.halves[0].straight_pct, 100.0, 1e-9);
    assert_eq!(s.halves[0].straight, [3]);
}

/// A half ring round Z from `r` to `out`, 25 mm high, on the side of +Y or -Y.
fn half_ring(r: f64, out: f64, around: usize, turn: f64) -> Brep {
    let at = |r: f64, i: usize, z: f64| {
        let a = turn + PI * i as f64 / around as f64;
        [r * a.cos(), r * a.sin(), z]
    };
    let quad = |id: usize, v: Vec<P>| face(id, v, vec![[0, 1, 2], [0, 2, 3]]);
    let strip = |id: usize, one: &dyn Fn(usize) -> [P; 4]| {
        let (mut v, mut t) = (Vec::new(), Vec::new());
        for i in 0..around {
            let n = v.len();
            v.extend(one(i));
            t.extend([[n, n + 1, n + 2], [n, n + 2, n + 3]]);
        }
        face(id, v, t)
    };
    let h = 25.0;
    brep(vec![
        strip(0, &|i| {
            [
                at(r, i + 1, 0.0),
                at(r, i, 0.0),
                at(r, i, h),
                at(r, i + 1, h),
            ]
        }),
        strip(1, &|i| {
            [
                at(out, i, 0.0),
                at(out, i + 1, 0.0),
                at(out, i + 1, h),
                at(out, i, h),
            ]
        }),
        strip(2, &|i| {
            [
                at(r, i, h),
                at(out, i, h),
                at(out, i + 1, h),
                at(r, i + 1, h),
            ]
        }),
        strip(3, &|i| {
            [
                at(out, i, 0.0),
                at(r, i, 0.0),
                at(r, i + 1, 0.0),
                at(out, i + 1, 0.0),
            ]
        }),
        quad(
            4,
            vec![at(r, 0, 0.0), at(out, 0, 0.0), at(out, 0, h), at(r, 0, h)],
        ),
        quad(
            5,
            vec![
                at(out, around, 0.0),
                at(r, around, 0.0),
                at(r, around, h),
                at(out, around, h),
            ],
        ),
    ])
}

/// A round post of 20 mm along Z, `around` flat sides.
fn post(around: usize) -> Brep {
    let at = |i: usize, z: f64| {
        let a = 2.0 * PI * (i % around) as f64 / around as f64;
        [10.0 * a.cos(), 10.0 * a.sin(), z]
    };
    let wall = |i: usize| vec![at(i, 0.0), at(i + 1, 0.0), at(i + 1, 25.0), at(i, 25.0)];
    let (mut v, mut t) = (Vec::new(), Vec::new());
    for i in 0..around {
        let n = v.len();
        v.extend(wall(i));
        t.extend([[n, n + 1, n + 2], [n, n + 2, n + 3]]);
    }
    let cap = |z: f64| (0..around).map(|i| at(i, z)).collect::<Vec<_>>();
    let up = (1..around - 1).map(|k| [0, k, k + 1]).collect();
    let low = (1..around - 1).map(|k| [0, k + 1, k]).collect();
    brep(vec![
        face(0, v, t),
        face(1, cap(25.0), up),
        face(2, cap(0.0), low),
    ])
}

#[test]
fn two_round_halves_whose_meshes_do_not_match() {
    // 37 sides on the silicone, 25 and 31 on the halves: the meshes cross by up to 0.1 mm.
    let halves = |pull: [Option<P>; 2]| {
        vec![
            ("front", half_ring(10.0, 15.0, 25, 0.0), pull[0]),
            ("back", half_ring(10.0, 15.0, 31, PI), pull[1]),
        ]
    };
    let s = look(post(37), halves([None, None]));
    assert!(s.report.findings.is_empty(), "{s:?}");
    assert_eq!(s.halves[0].pull, [0.0, 1.0, 0.0]);
    assert_eq!(s.halves[1].pull, [0.0, -1.0, 0.0]);
    // The same with fine meshes.
    let fine = vec![
        ("front", half_ring(10.0, 15.0, 500, 0.0), None),
        ("back", half_ring(10.0, 15.0, 431, PI), None),
    ];
    let s = look(post(700), fine);
    assert!(s.report.findings.is_empty(), "{s:?}");
    // Along the post they slide: nothing hooks, and all of the wall is straight.
    let s = look(post(37), halves([Some(UP), Some(UP)]));
    assert!(s.report.findings.is_empty(), "{s:?}");
    near(s.halves[0].straight_pct, 100.0, 1e-9);
    // To the wrong side the post is in the way, and so is the other half.
    let s = look(post(37), halves([Some([0.0, -1.0, 0.0]), None]));
    let ways: Vec<bool> = s.halves[0].in_way.iter().map(|w| w.rigid).collect();
    assert_eq!(ways, [false, true]);
    let what = &s.report.findings[1].what;
    assert!(what.contains("back, which comes off later"), "{what}");
}

#[test]
fn a_mold_that_stands_askew_gives_the_same_answer() {
    // Turned about X, then about Z.
    let turn = |p: P| {
        let ((s, c), (t, d)) = (0.7f64.sin_cos(), 0.4f64.sin_cos());
        let [x, y, z] = [p[0], c * p[1] - s * p[2], s * p[1] + c * p[2]];
        [d * x - t * y, t * x + d * y, z]
    };
    let askew = |mut b: Brep| {
        for p in b.faces.iter_mut().flat_map(|f| f.vertices.iter_mut()) {
            *p = turn(*p);
        }
        b
    };
    let skin = || askew(bar(&[[0.0, 0.0], [20.0, 0.0], [24.0, 20.0], [0.0, 20.0]]));
    let half = || askew(bar(&[[20.0, 0.0], [34.0, 0.0], [34.0, 20.0], [24.0, 20.0]]));
    let s = look(skin(), vec![("half", half(), Some(turn(UP)))]);
    near(depth(&s.halves[0]), 4.0, 0.03);
    let s = look(skin(), vec![("half", half(), Some(turn(DOWN)))]);
    assert!(s.report.findings.is_empty(), "{s:?}");
    // Along its length it slides: no hook, and no draft.
    let s = look(skin(), vec![("half", half(), Some(turn([0.0, 1.0, 0.0])))]);
    assert!(s.report.findings.is_empty(), "{s:?}");
    near(s.halves[0].straight_pct, 100.0, 1e-6);
}

#[test]
fn the_order_of_the_halves_decides() {
    // Two plates side by side under the silicone; the lip of `over` lies on `under`.
    let skin = || moved(cut_box([40.0, 20.0, 10.0], &[]), [0.0, 0.0, 20.0]);
    // From z = 0 to 20 and x = 0 to 25, less its corner below x = 25 to 20.
    let under = || {
        cut_box(
            [25.0, 20.0, 20.0],
            &[([20.0, -1.0, -1.0], [26.0, 21.0, 10.0])],
        )
    };
    let over = || {
        let cut = ([-1.0, -1.0, 10.0], [5.0, 21.0, 21.0]);
        moved(cut_box([20.0, 20.0, 20.0], &[cut]), [20.0, 0.0, 0.0])
    };
    // `over` carries a lip of 5 mm under `under`, so `under` cannot go down first.
    let s = look(
        skin(),
        vec![("under", under(), Some(DOWN)), ("over", over(), Some(DOWN))],
    );
    assert_eq!(s.report.findings.len(), 1, "{s:?}");
    assert!(s.halves[0].in_way[0].rigid);
    near(depth(&s.halves[0]), 5.0, 0.02);
    let s = look(
        skin(),
        vec![("over", over(), Some(DOWN)), ("under", under(), Some(DOWN))],
    );
    assert!(s.report.findings.is_empty(), "{s:?}");
}

#[test]
fn what_cannot_be_measured_is_refused() {
    let rules = mold::rules::rules().expect("rules");
    let run = |b: Brep, pull: Option<P>| {
        let half = Half {
            body: body("tray.step", b),
            pull,
        };
        shell(&rules, &[body("skin.step", silicone())], &[half]).expect_err("refused")
    };
    let e = run(moved(cut_box(TRAY, &[ROOM]), [200.0, 0.0, 0.0]), None);
    assert!(e.contains("tray.step does not lie on the silicone"), "{e}");
    let mut open = cut_box(TRAY, &[ROOM]);
    open.faces.truncate(9);
    let e = run(open, None);
    assert!(e.contains("tray.step is not one closed surface"), "{e}");
    // A given pull without a direction is not the same as no pull.
    for pull in [[0.0; 3], [0.0, 0.0, f64::INFINITY], [f64::NAN, 0.0, 1.0]] {
        let e = run(cut_box(TRAY, &[ROOM]), Some(pull));
        assert!(e.contains(&format!("{pull:?}")), "{e}");
    }
}
