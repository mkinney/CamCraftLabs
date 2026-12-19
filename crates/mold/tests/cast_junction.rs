//! Hot spots where the walls of a casting meet (CAST-JUNCTION, CamCraftLabs#646): the circle in
//! L, T and X junctions against the circle worked out by hand, the junctions that stay under the
//! limit, the ones that a feeder feeds, and the risers and ingates of `mold make`.

mod make_common;
#[path = "support/ribbed_plate.rs"]
mod ribbed_plate;

use findings::{Finding, Severity};
use machinability::brep::Brep;
use machinability::geom::Mesh;
use mold::cast::Feeder;
use mold::cast_junction::{Contact, check, contacts};
use mold::rules::rules;
use mold::settings::Settings;
use ribbed_plate::{add_moved, notched_rib, prism, ribs, turned};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.02
}

/// The junction findings of the whole casting check, in Zamak 3.
fn found(part: &Brep) -> Vec<Finding> {
    let s = Settings {
        process: "zamak-gravity".into(),
        material: "zamak-3".into(),
        ..Settings::default()
    };
    mold::check("part", part, &s)
        .expect("check")
        .report
        .findings
        .into_iter()
        .filter(|f| f.rule_id == "CAST-JUNCTION")
        .collect()
}

/// The circle of a finding, in mm.
fn circle(f: &Finding) -> f64 {
    let m = f.why.measured.as_deref().expect("measured");
    let n = m.trim_start_matches("circle ").split(' ').next();
    n.and_then(|n| n.parse().ok()).expect("a circle in mm")
}

/// A plate 60 wide and `wall` thick with a rib `rib` thick, 16 high over all, in its middle,
/// fillets `r`, 60 long.
fn tee(wall: f64, rib: f64, r: f64) -> Brep {
    let t = rib / 2.0;
    prism(
        &[
            ([-30.0, 0.0], 0.0),
            ([30.0, 0.0], 0.0),
            ([30.0, wall], 0.0),
            ([t, wall], r),
            ([t, 20.0], 0.0),
            ([-t, 20.0], 0.0),
            ([-t, wall], r),
            ([-30.0, wall], 0.0),
        ],
        60.0,
    )
}

/// The circle that touches the far side of a wall `t` and the two fillets `r` of a rib `w`:
/// (w/2 + r)^2 + (t + r - x)^2 = (x + r)^2 for its radius x.
fn tee_circle(t: f64, w: f64, r: f64) -> f64 {
    let a = w / 2.0 + r;
    (a * a + (t + r).powi(2) - r * r) / (t + 2.0 * r)
}

#[test]
fn a_rib_as_thick_as_the_wall_is_a_hot_spot_at_every_fillet() {
    for (r, want) in [(0.0, 5.0), (0.5, 5.25), (2.0, 6.0)] {
        assert!(near(tee_circle(4.0, 4.0, r), want), "by hand, R{r}");
        let f = found(&tee(4.0, 4.0, r));
        assert_eq!(f.len(), 1, "R{r}: both corners are one junction: {f:?}");
        assert!(near(circle(&f[0]), want), "R{r}: {}", f[0].what);
        assert_eq!(f[0].severity, Severity::Costly);
        assert!(f[0].what.contains("a T junction"), "{}", f[0].what);
        assert!(!f[0].suggestions.iter().any(|s| s.fix.contains("Stagger")));
    }
}

#[test]
fn a_thin_rib_with_a_small_fillet_is_no_hot_spot() {
    // 0.6 x the wall with R0.8, the least fillet of CAST-FILLET: 1.18 x. A large fillet on the
    // same rib brings the hot spot back.
    assert!(tee_circle(4.0, 2.4, 0.8) < 1.2 * 4.0);
    assert!(found(&tee(4.0, 2.4, 0.8)).is_empty());
    let f = found(&tee(4.0, 2.4, 2.0));
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(near(circle(&f[0]), tee_circle(4.0, 2.4, 2.0)));
}

#[test]
fn an_angle_is_a_hot_spot_until_its_outside_corner_is_thin() {
    let angle = |r: f64| {
        prism(
            &[
                ([0.0, 0.0], 0.0),
                ([40.0, 0.0], 0.0),
                ([40.0, 4.0], 0.0),
                ([4.0, 4.0], r),
                ([4.0, 40.0], 0.0),
                ([0.0, 40.0], 0.0),
            ],
            60.0,
        )
    };
    // The circle in the square outside corner that touches the inside one: 1.17 x when sharp.
    assert!(found(&angle(0.0)).is_empty());
    let f = found(&angle(2.0));
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].what.contains("an L junction"), "{}", f[0].what);
    let s2 = std::f64::consts::SQRT_2;
    let want = 2.0 * (6.0 * s2 - 2.0) / (1.0 + s2);
    assert!(near(circle(&f[0]), want), "{want}: {}", f[0].what);
}

#[test]
fn crossing_ribs_are_an_x_and_staggered_ribs_are_smaller_ts() {
    let x = found(&ribs(4.0, 4.0, 0.5, 0.0));
    let cross: Vec<&Finding> = x
        .iter()
        .filter(|f| f.what.contains("an X junction"))
        .collect();
    assert_eq!(cross.len(), 1, "{x:?}");
    // Four fillets on the diagonals: 2 (sqrt(2) (2 + 0.5) - 0.5).
    let want = 2.0 * (2.5 * std::f64::consts::SQRT_2 - 0.5);
    assert!(near(circle(cross[0]), want), "{}", cross[0].what);
    assert_eq!(cross[0].severity, Severity::Costly);
    assert!(cross[0].suggestions[0].fix.contains("Stagger"));

    let t = found(&ribs(4.0, 4.0, 0.5, 12.0));
    assert!(!t.is_empty());
    for f in &t {
        assert!(f.what.contains("a T junction"), "{}", f.what);
        assert!(circle(f) < want - 0.5, "{}", f.what);
    }
}

#[test]
fn a_step_in_a_wall_and_a_plain_plate_are_no_junction() {
    let step = [
        ([0.0, 0.0], 0.0),
        ([60.0, 0.0], 0.0),
        ([60.0, 3.0], 0.0),
        ([30.0, 3.0], 0.0),
        ([30.0, 4.0], 0.0),
        ([0.0, 4.0], 0.0),
    ];
    assert!(found(&prism(&step, 60.0)).is_empty());
    let plate = [
        ([0.0, 0.0], 0.0),
        ([60.0, 0.0], 0.0),
        ([60.0, 4.0], 0.0),
        ([0.0, 4.0], 0.0),
    ];
    assert!(found(&prism(&plate, 60.0)).is_empty());
}

#[test]
fn a_junction_near_a_feeder_of_a_thick_section_is_fed() {
    let (r, part) = (rules().expect("rules"), tee(4.0, 4.0, 0.5));
    let mesh = Mesh::from_brep(&part);
    let feeder = |y: f64, section: f64, faces: Vec<usize>| Feeder {
        at: [0.0, y, 20.0],
        section,
        faces,
    };
    let run = |f: Feeder| {
        check(&r, &part, &mesh, 4.0, &[f], [0.0, 0.0, 1.0])
            .expect("check")
            .len()
    };
    // The rib runs from Y 0 to Y -60; it is cut at 12, 30 and 48 mm along.
    assert_eq!(run(feeder(-30.0, 12.0, vec![0])), 0, "all within 24 mm");
    assert_eq!(run(feeder(0.0, 12.0, vec![0])), 1, "the far end is not fed");
    // The heaviest place of a part with no thick section is no feeder that CAST-RISER asks for.
    assert_eq!(run(feeder(-30.0, 12.0, vec![])), 1);
}

/// The junctions of a part with walls of 4 mm and no feeder.
fn junctions(part: &Brep) -> Vec<mold::hit::Hit> {
    let (r, mesh) = (rules().expect("rules"), Mesh::from_brep(part));
    check(&r, part, &mesh, 4.0, &[], [0.0, 0.0, 1.0]).expect("check")
}

#[test]
fn separate_junctions_on_one_line_are_separate_findings() {
    // The T runs from Y 0 to Y -60; a second one stands `gap` past its end, on the same line.
    for gap in [1.0, 940.0] {
        for r in [0.0, 0.5] {
            let one = tee(4.0, 4.0, r);
            let mut two = tee(4.0, 4.0, r);
            add_moved(&mut two, &one, [0.0, 60.0 + gap, 0.0]);
            let mut y: Vec<f64> = junctions(&two).iter().map(|h| h.at[1]).collect();
            y.sort_by(f64::total_cmp);
            assert_eq!(y.len(), 2, "gap {gap}, R{r}: {y:?}");
            assert!(y[0] < 0.0 && y[1] > gap, "one in each T: {y:?}");
        }
    }
}

#[test]
fn a_notched_rib_is_two_junctions_and_a_crossed_rib_is_one() {
    // The plate runs on under the notch, but the circle of the T does not fit there.
    let hits = junctions(&notched_rib(4.0, 4.0, 3.0));
    assert_eq!(hits.len(), 2, "one on each side of the notch");
    // Crossing ribs on a plate: each rib is one T over its whole length, and the crossing an X.
    let hits = junctions(&ribs(4.0, 4.0, 0.5, 0.0));
    let of = |kind: &str| {
        let all = hits.iter().map(|h| &h.finding.what);
        all.filter(|w| w.contains(kind)).count()
    };
    assert_eq!((of("a T junction"), of("an X junction")), (2, 1));
}

#[test]
fn the_short_end_of_a_rib_is_no_junction_however_the_part_lies() {
    // The inside edge at the rib's end is as long as the rib is thick. A cut square to it runs
    // along the rib and shows a block as long as what is left of the rib, 16 high.
    let lies = [(0.0, 0.0), (30.0, 0.0), (90.0, 0.0), (30.0, 40.0)];
    for rib in [2.4, 4.0] {
        for gap in [4.0, 10.0, 20.0, 30.0, 40.0, 44.0, 50.0] {
            for (deg, tip) in lies {
                let hits = junctions(&turned(&notched_rib(4.0, rib, gap), deg, tip));
                for h in &hits {
                    let what = &h.finding.what;
                    let at = format!("rib {rib}, gap {gap}, turned {deg}/{tip}: {what}");
                    assert!(what.contains("a T junction"), "{at}");
                    assert!(near(circle(&h.finding), tee_circle(4.0, rib, 0.0)), "{at}");
                }
                // The two real ones of the thick rib stay.
                if rib == 4.0 && (gap == 10.0 || gap == 44.0) {
                    assert_eq!(hits.len(), 2, "gap {gap}, turned {deg}/{tip}");
                }
            }
        }
    }
}

#[test]
fn a_block_at_the_end_of_a_plate_is_no_junction() {
    // Long along the corner, so only the outline tells: some of these blocks are a little shorter
    // than a wall has to be, and open towards their far corners only.
    for long in [14.0, 18.0, 20.0, 22.0, 24.0, 25.0, 26.0] {
        let block = [
            ([-60.0, 0.0], 0.0),
            ([long, 0.0], 0.0),
            ([long, 16.0], 0.0),
            ([0.0, 16.0], 0.0),
            ([0.0, 4.0], 0.0),
            ([-60.0, 4.0], 0.0),
        ];
        let hits = junctions(&prism(&block, 60.0));
        let what: Vec<&String> = hits.iter().map(|h| &h.finding.what).collect();
        assert!(what.is_empty(), "block {long}: {what:?}");
    }
}

#[test]
fn a_round_riser_on_a_strip_is_a_t_however_the_strip_lies() {
    let r = rules().expect("rules");
    // An 8 mm riser in the middle of a plate 4 thick, `wide` in X and `long` in Y.
    let on = |wide: f64, long: f64, deg: f64| {
        let w = wide / 2.0;
        let q = [[-w, 0.0], [w, 0.0], [w, 4.0], [-w, 4.0]];
        let mut part = prism(&q.map(|p| (p, 0.0)), long);
        for v in part.faces.iter_mut().flat_map(|f| &mut f.vertices) {
            v[1] += long / 2.0;
        }
        let c = Contact {
            name: "riser",
            at: [0.0, 0.0, 4.0],
            into: [0.0, 0.0, -1.0],
            across: None,
            width: 8.0,
        };
        let mesh = Mesh::from_brep(&turned(&part, deg, 0.0));
        contacts(&r, &mesh, &[c]).expect("contacts").len()
    };
    for deg in [0.0, 7.0, 30.0, 45.0, 90.0, 133.0] {
        for wide in [8.0, 10.0, 12.0, 20.0, 60.0] {
            assert_eq!(on(wide, 80.0, deg), 1, "strip {wide} wide at {deg}");
        }
        // It covers the pad: an extension of it, though the pad's corners stand out.
        assert_eq!(on(9.0, 9.0, deg), 0, "pad at {deg}");
    }
}

#[test]
fn a_feed_piece_planted_on_a_wall_is_a_t_and_one_on_the_end_of_a_section_is_not() {
    let r = rules().expect("rules");
    let mesh = Mesh::from_brep(&tee(4.0, 4.0, 0.0));
    let on = |at: [f64; 3], into: [f64; 3], across: [f64; 3], width: f64| {
        let c = Contact {
            name: "riser",
            at,
            into,
            across: Some(across),
            width,
        };
        contacts(&r, &mesh, &[c]).expect("contacts")
    };
    let (down, x) = ([0.0, 0.0, -1.0], [1.0, 0.0, 0.0]);
    let t = on([15.0, -30.0, 4.0], down, x, 4.0);
    assert_eq!(t.len(), 1);
    assert!(near(circle(&t[0].finding), 5.0), "{}", t[0].finding.what);
    let wide = on([15.0, -30.0, 4.0], down, x, 10.0);
    assert!(near(circle(&wide[0].finding), 10.0));
    assert!(
        on([15.0, -30.0, 4.0], down, x, 2.0).is_empty(),
        "thin: 1.06 x"
    );
    // On top of the rib, and on the end of the plate: an extension of the section.
    assert!(on([0.0, -30.0, 20.0], down, x, 4.0).is_empty());
    assert!(on([-30.0, -30.0, 2.0], x, [0.0, 0.0, 1.0], 4.0).is_empty());
}

#[test]
fn the_riser_and_ingates_of_the_gravity_mold_extend_the_thick_part() {
    let m = make_common::made("thick", "gravity-permanent", "aluminium-a356", false);
    assert!(
        !m.report
            .findings
            .iter()
            .any(|f| f.rule_id == "CAST-JUNCTION"),
        "{:?}",
        m.report.findings
    );
}

#[test]
fn an_ingate_into_the_middle_of_a_side_wall_is_a_t() {
    // The open box 20 high with wall 2, parted 5 mm up: the wall runs past the ingate, which is
    // about 10 mm thick, above and below.
    let mut s = make_common::settings("draft", "gravity-permanent", "aluminium-a356", false);
    s.check.parting = Some(5.0);
    let part = make_common::part("draft");
    let m = mold::make::make("draft.brep.json", &part, &s).expect("mold");
    let f: Vec<&Finding> = m
        .report
        .findings
        .iter()
        .filter(|f| f.rule_id == "CAST-JUNCTION")
        .collect();
    let cast = m.plan.cast.as_ref().expect("cast plan");
    assert!(!f.is_empty(), "ingates {:?}", cast.gate_mm);
    for f in f {
        assert!(f.what.contains("the ingate"), "{}", f.what);
        assert!(f.what.contains("a wall of 2.00 mm"), "{}", f.what);
    }
}
