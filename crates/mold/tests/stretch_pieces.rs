//! Which faces belong to a loop of silicone round the outside, and the loops round the separate
//! pieces of a part (CamCraftLabs#970, RESIN-STRETCH), each answer worked by hand.
//! Provenance: our own parts and sums.

mod turned;

use findings::Severity;
use machinability::brep::{Brep, Face};
use mold::stretch::{Silicone, Stretch, StretchSettings, stretch};
use std::f64::consts::PI;
use turned::turned;

type P = [f64; 3];
type Outline = Vec<(f64, f64)>;
const DOWN: P = [0.0, 0.0, -1.0];
const UP: P = [0.0, 0.0, 1.0];

fn check(b: &Brep, out: P, elongation_pct: Option<f64>) -> Stretch {
    let silicone = elongation_pct.map(|e| Silicone {
        name: "test silicone".into(),
        elongation_pct: Some(e),
        source: "test".into(),
        ..Default::default()
    });
    let rules = mold::rules::rules().expect("rules");
    let settings = StretchSettings {
        out,
        silicone,
        backing: None,
        board: true,
    };
    stretch(&rules, b, &settings).expect("stretch")
}

fn assert_near(got: f64, want: f64, by: f64) {
    assert!((got - want).abs() <= by, "{got}, not {want} within {by}");
}

fn most(s: &Stretch) -> f64 {
    s.necks.iter().map(|n| n.stretch_pct).fold(0.0, f64::max)
}

fn costly(s: &Stretch) -> usize {
    let all = s.report.findings.iter();
    all.filter(|f| f.severity == Severity::Costly).count()
}

/// Both parts as one, the faces of `b` numbered on from those of `a`.
fn both(mut a: Brep, b: Brep) -> Brep {
    let first = a.faces.len();
    a.faces.extend(b.faces.into_iter().map(|mut f| {
        f.id += first;
        f
    }));
    a
}

/// A block between two corners; face 0 is its low side in Z and face 1 its high side.
fn block(lo: P, hi: P) -> Brep {
    let corner = |i: usize| {
        let pick = |k: usize| if (i >> k) & 1 == 1 { hi[k] } else { lo[k] };
        [pick(0), pick(1), pick(2)]
    };
    let sides = [
        [0, 2, 3, 1],
        [4, 5, 7, 6],
        [0, 1, 5, 4],
        [2, 6, 7, 3],
        [0, 4, 6, 2],
        [1, 3, 7, 5],
    ];
    let face = |(id, s): (usize, [usize; 4])| Face {
        id,
        kind: "plane".into(),
        area: 0.0,
        normal: UP,
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        tolerance: 0.0,
        vertices: s.map(corner).to_vec(),
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    };
    Brep {
        volume: 0.0,
        faces: sides.into_iter().enumerate().map(face).collect(),
        edges: Vec::new(),
    }
}

/// A tube of 20 mm outside and 10 mm bore radius, 30 mm tall, with a groove between 11 and 19 mm
/// that is `outer` mm deep on the outside and one that is `inner` mm deep in the bore. With it the
/// three faces of the inner groove.
fn tube(outer: f64, inner: f64) -> (Outline, Vec<usize>) {
    let groove = |r: f64, to: f64, a: f64, b: f64| vec![(r, a), (to, a), (to, b), (r, b)];
    let mut o = vec![(10.0, 0.0), (20.0, 0.0)];
    if outer > 0.0 {
        o.extend(groove(20.0, 20.0 - outer, 11.0, 19.0));
    }
    o.extend([(20.0, 30.0), (10.0, 30.0)]);
    let first = o.len();
    o.extend(groove(10.0, 10.0 + inner, 19.0, 11.0));
    (o, (first..first + 3).collect())
}

/// A post of 5 mm radius and 30 mm tall, with a groove to 2.5 mm between 11 and 19 mm.
fn post(x: f64) -> Brep {
    let o = [
        (0.0, 0.0),
        (5.0, 0.0),
        (5.0, 11.0),
        (2.5, 11.0),
        (2.5, 19.0),
        (5.0, 19.0),
        (5.0, 30.0),
        (0.0, 30.0),
    ];
    turned(&o, |p| [p[0] + x, p[1], p[2]])
}

#[test]
fn a_groove_in_the_bore_is_not_measured_beside_a_deeper_one_outside() {
    // The three rows of the review of PR 1119. 20 / 16 - 1 = 25 % outside; the bore always holds.
    for (outer, inner) in [(0.0, 2.0), (4.0, 2.0), (4.0, 3.5)] {
        let (o, bore) = tube(outer, inner);
        for out in [DOWN, UP] {
            let s = check(&turned(&o, |p| p), out, None);
            let label = format!("{outer} outside, {inner} inside, {out:?}: {s:?}");
            assert_eq!(s.not_measured, bore, "{label}");
            assert_eq!(costly(&s), 1, "{label}");
            assert_eq!(s.necks.len(), usize::from(outer > 0.0), "{label}");
            for n in &s.necks {
                assert_near(n.stretch_pct, 25.0, 0.01);
                assert_eq!(n.faces, [2, 3, 4], "{label}");
            }
        }
    }
}

#[test]
fn a_sweep_of_tubes_never_loses_the_groove_in_the_bore() {
    let mut seen = 0;
    for outer in [0.0, 0.5, 1.0, 2.0, 4.0, 6.0] {
        for inner in [0.5, 1.0, 2.0, 3.5] {
            let (o, bore) = tube(outer, inner);
            for out in [DOWN, UP] {
                let s = check(&turned(&o, |p| p), out, None);
                let label = format!("{outer} outside, {inner} inside, {out:?}: {s:?}");
                assert_eq!(s.not_measured, bore, "{label}");
                seen += 1;
            }
        }
    }
    assert_eq!(seen, 48);
}

#[test]
fn two_posts_apart_stretch_the_silicone_as_one_post_does() {
    // 5 / 2.5 - 1 = 100 % round each post, at any distance, and 50 % at break tears both.
    let one = check(&post(0.0), DOWN, Some(50.0));
    assert_eq!(one.necks.len(), 1, "{:?}", one.necks);
    for apart in [12.0, 20.0, 60.0] {
        for out in [DOWN, UP] {
            let s = check(&both(post(0.0), post(apart)), out, Some(50.0));
            assert_eq!(s.necks.len(), 2, "{apart}: {:?}", s.necks);
            for n in &s.necks {
                assert_near(n.stretch_pct, 100.0, 0.01);
                assert_eq!(n.faces.len(), 3, "{apart}: {n:?}");
            }
            assert!(s.not_measured.is_empty(), "{apart}: {:?}", s.not_measured);
            let mut all = s.report.findings.iter();
            assert!(all.all(|f| f.severity == Severity::WillFail), "{apart}");
        }
    }
}

#[test]
fn legs_that_hang_from_one_plate_are_measured_each_on_its_own() {
    // The plate is at the opening: only the foot of each leg must pass its own groove.
    let plate = block([-20.0, -20.0, 30.0], [80.0, 20.0, 35.0]);
    let s = check(&both(both(post(0.0), post(60.0)), plate), UP, None);
    assert_eq!(s.necks.len(), 2, "{:?}", s.necks);
    for n in &s.necks {
        assert_near(n.stretch_pct, 100.0, 0.01);
    }
}

#[test]
fn a_loop_round_a_post_on_a_plate_must_let_the_whole_plate_pass() {
    // The plate is behind the posts, and they run on to the opening: 2 x (100 + 40) mm of plate
    // through a loop round one post, 60 sides at 2.5 mm radius.
    let plate = block([-20.0, -20.0, -5.0], [80.0, 20.0, 0.0]);
    let s = check(&both(both(post(0.0), post(60.0)), plate), UP, None);
    let round_one = 120.0 * 2.5 * (PI / 60.0).sin();
    assert_near(most(&s), (280.0 / round_one - 1.0) * 100.0, 0.1);
}

#[test]
fn legs_that_spread_from_one_plate_hold_the_silicone_round_both() {
    // Each leg leans: a loop round one shifts and need not grow. One round both, just under the
    // plate, must pass the feet, which stand 16 mm further apart.
    let leg = |x: f64, lean: f64| {
        let o = [(0.0, 0.0), (5.0, 0.0), (5.0, 40.0), (0.0, 40.0)];
        turned(&o, move |p| [p[0] + x + lean * (40.0 - p[2]), p[1], p[2]])
    };
    let plate = block([-6.0, -6.0, 40.0], [46.0, 6.0, 45.0]);
    let legs = both(leg(0.0, -0.2), leg(40.0, 0.2));
    let s = check(&both(legs, plate), UP, None);
    // Two half circles and two straight sides: 2 pi r + 2 x the distance of the axes.
    let ring = |apart: f64| 120.0 * 5.0 * (PI / 60.0).sin() + 2.0 * apart;
    assert_near(most(&s), (ring(56.0) / ring(40.0) - 1.0) * 100.0, 0.5);
}

#[test]
fn bodies_that_touch_are_one_piece() {
    // A bar stands on a plate, and the part leaves along the plate: the plate is cut 20 x 5 mm, and
    // with the bar 20 x 15 mm. 70 / 50 - 1 = 40 %.
    let plate = block([0.0, 0.0, 0.0], [40.0, 20.0, 5.0]);
    let bar = block([10.0, 0.0, 5.0], [20.0, 20.0, 15.0]);
    let s = check(&both(plate, bar), [1.0, 0.0, 0.0], None);
    assert_eq!(s.necks.len(), 1, "{:?}", s.necks);
    assert_near(s.necks[0].stretch_pct, 40.0, 0.01);
}

#[test]
fn a_loop_through_a_closed_hole_gets_no_number() {
    // A frame round a window: a loop round one post of it never comes off, however far it
    // stretches. Behind the window the frame is 2 mm wider all round, and that is the neck.
    let foot = block([-2.0, -2.0, 0.0], [42.0, 12.0, 10.0]);
    let posts = both(
        block([0.0, 0.0, 10.0], [10.0, 10.0, 30.0]),
        block([30.0, 0.0, 10.0], [40.0, 10.0, 30.0]),
    );
    let head = block([0.0, 0.0, 30.0], [40.0, 10.0, 40.0]);
    let s = check(&both(both(foot, posts), head), UP, None);
    // 2 x (44 + 14) mm over 2 x (40 + 10) mm.
    assert_near(most(&s), 16.0, 0.01);
    // Face 1 is the top of the foot: in the window it holds the silicone.
    assert!(s.not_measured.contains(&1), "{:?}", s.not_measured);
}

#[test]
fn a_slot_between_two_arms_is_not_measured() {
    // A U that opens towards the opening of the mold: the silicone in it stands on the web.
    let web = block([0.0, 0.0, 0.0], [40.0, 10.0, 10.0]);
    let arms = both(
        block([0.0, 0.0, 10.0], [10.0, 10.0, 30.0]),
        block([30.0, 0.0, 10.0], [40.0, 10.0, 30.0]),
    );
    let s = check(&both(web, arms), UP, None);
    assert!(s.necks.is_empty(), "{:?}", s.necks);
    // Face 1 is the top of the web.
    assert!(s.not_measured.contains(&1), "{:?}", s.not_measured);
}
