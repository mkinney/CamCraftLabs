//! Upright inside corners beside round walls, slight bends of closed walls, and walls that stand
//! at an angle in plan, read from STEP (CamCraftLabs#1635, CamCraftLabs#1636, CamCraftLabs#1639).
//! The amount that a tool leaves is worked out by hand: its middle lies its radius R from a flat
//! wall, r - R from the axis of a hollow round wall and r + R from that of one that stands out.
//! Provenance: our own parts and plane geometry.

mod outline;
#[allow(dead_code)] // the other shapes of the writer
mod stepgen;

use machinability::{Analysis, Settings, analyze};
use machinability_web::fix_json;
use machinability_web::step::read_within;
use outline::{Pt, Q, arc, d_shape, flats, line, lines, plate, rect, ribbed, turned, window};
use serde_json::Value;

const TURNS: [f64; 3] = [0.0, 17.0, 45.0];
/// From a coarse mesh to a fine one, mm.
const MESHES: [f64; 3] = [0.5, 0.1, 0.01];

fn rated(step: &str, mesh: f64, r: f64) -> Analysis {
    let s = Settings {
        tool_min_radius: r,
        ..Settings::default()
    };
    let b = read_within(step, mesh).expect("the part reads");
    analyze("part.step", &b, &s).expect("analysis")
}

fn count(a: &Analysis, rule: &str) -> usize {
    a.marks.iter().filter(|m| m.rule_id == rule).count()
}

/// The places of the sharp corners in plan.
fn corners(a: &Analysis) -> Vec<Q> {
    let sharp = a.marks.iter().filter(|m| m.rule_id == "MACH-SHARP-CORNER");
    sharp.map(|m| [m.at[0], m.at[1]]).collect()
}

/// `opening` in a plate has its sharp corners at `want` and no others: as a window and as a
/// pocket, at every angle, with every mesh, for a smallest tool of radius `r`.
fn check(name: &str, opening: &[Pt], r: f64, want: &[Q]) {
    for deg in TURNS {
        for floor in [0.0, 4.0] {
            let inner = vec![(turned(opening, deg), floor)];
            let step = plate(&turned(&rect(90.0, 70.0), deg), &inner, 10.0);
            for mesh in MESHES {
                let got = corners(&rated(&step, mesh, r));
                let what = format!("{name}, rotated {deg}, floor {floor}, mesh {mesh}: {got:?}");
                assert_eq!(got.len(), want.len(), "{what}");
                for w in turned(&lines(want), deg) {
                    let near = |g: &Q| (g[0] - w.p[0]).hypot(g[1] - w.p[1]) < 1e-3;
                    assert!(got.iter().any(near), "{what}: none at {:?}", w.p);
                }
            }
        }
    }
}

/// The window of CamCraftLabs#1635: at both ends of the flat an R3 tool leaves 0.55 mm.
#[test]
fn a_flat_wall_meets_a_round_one_in_a_sharp_corner() {
    let y = 12.0 * 60_f64.to_radians().sin();
    check("D24", &d_shape(12.0, 60.0), 3.0, &[[6.0, y], [6.0, -y]]);
}

/// Two round walls of R12, their axes 12 apart, meet at a turn of 60 degrees.
#[test]
fn two_round_walls_meet_in_a_sharp_corner() {
    let y = 12.0 * 60_f64.to_radians().sin();
    let lens = [
        arc(0.0, y, [-6.0, 0.0], false),
        arc(0.0, -y, [6.0, 0.0], false),
    ];
    check("lens", &lens, 3.0, &[[0.0, y], [0.0, -y]]);
}

/// Beside a hollow wall of R12 an R3 tool leaves 0.091 mm at 26 degrees and 0.106 mm at 28; between
/// two flats of 28 degrees it leaves 0.092 mm. Beside a rib of R4 it leaves 0.094 mm at 33 degrees
/// (two flats: 0.129) and 0.112 mm at 36.
#[test]
fn the_limit_counts_what_the_tool_leaves_beside_the_round_wall() {
    for (deg, found) in [(5.0_f64, false), (26.0, false), (28.0, true), (90.0, true)] {
        let (s, c) = deg.to_radians().sin_cos();
        let ends = [[12.0 * c, 12.0 * s], [12.0 * c, -12.0 * s]];
        let want = if found { &ends[..] } else { &[] };
        check(&format!("hollow {deg}"), &d_shape(12.0, deg), 3.0, want);
    }
    for (deg, found) in [(33.0_f64, false), (36.0, true), (90.0, true)] {
        let x = 4.0 * deg.to_radians().sin();
        let mut want = vec![[30.0, 20.0], [30.0, -20.0], [-30.0, -20.0], [-30.0, 20.0]];
        if found {
            want.extend([[x, -20.0], [-x, -20.0]]);
        }
        check(&format!("rib {deg}"), &ribbed(4.0, deg), 3.0, &want);
    }
}

/// A slot end, rounded corners and a hole in two halves: a round wall that runs on smoothly.
#[test]
fn a_smooth_round_wall_has_no_sharp_corner() {
    let slot = [
        line(-15.0, 8.0),
        arc(15.0, 8.0, [15.0, 0.0], false),
        line(15.0, -8.0),
        arc(-15.0, -8.0, [-15.0, 0.0], false),
    ];
    let (x, y, r) = (25.0, 15.0, 5.0);
    let round = [
        line(-x + r, y),
        arc(x - r, y, [x - r, y - r], false),
        line(x, y - r),
        arc(x, -y + r, [x - r, -y + r], false),
        line(x - r, -y),
        arc(-x + r, -y, [-x + r, -y + r], false),
        line(-x, -y + r),
        arc(-x, y - r, [-x + r, y - r], false),
    ];
    let hole = [
        arc(-12.0, 0.0, [0.0; 2], false),
        arc(12.0, 0.0, [0.0; 2], false),
    ];
    check("slot", &slot, 3.0, &[]);
    check("rounded", &round, 3.0, &[]);
    check("hole", &hole, 3.0, &[]);
}

/// The window of CamCraftLabs#1636, moved to the origin: its long wall bends by 11.4 degrees, and
/// an R3 tool leaves 0.015 mm there.
#[test]
fn a_slight_bend_of_a_closed_wall_is_no_sharp_corner() {
    let real = [[-20.0, -10.0], [-20.0, 10.0], [20.0, 10.0], [20.0, -10.0]];
    let bent = lines(&[real[0], real[1], [0.0, 12.0], real[2], real[3]]);
    check("bend", &bent, 3.0, &real);
}

/// A round pocket in short flats. An R3 tool leaves 0.090 mm in each bend of 13 flats and 0.106 mm
/// in each of 12; an R1 tool leaves 0.082 mm in those of 8.
#[test]
fn a_round_pocket_in_flats_has_corners_only_over_the_limit() {
    for (n, r, found) in [
        (36, 3.0, false),
        (13, 3.0, false),
        (12, 3.0, true),
        (8, 1.0, false),
        (8, 3.0, true),
    ] {
        let opening = flats(n, 20.0);
        let all: Vec<Q> = opening.iter().map(|q| q.p).collect();
        let want = if found { &all[..] } else { &[] };
        check(&format!("{n} flats, R{r}"), &opening, r, want);
    }
}

/// A corner that something has to fit into stays one with a very small tool too: R0.2 leaves
/// 0.083 mm in a square corner and R0.6 leaves 0.093 mm in that of a hexagon.
#[test]
fn square_and_hexagon_corners_stay_with_a_very_small_tool() {
    let q: Vec<Q> = window(40.0, 30.0).iter().map(|q| q.p).collect();
    let h: Vec<Q> = flats(6, 20.0).iter().map(|q| q.p).collect();
    check("square", &lines(&q), 0.2, &q);
    check("hexagon", &lines(&h), 0.6, &h);
}

/// The block of CamCraftLabs#1639 has one side that runs 5 mm in over its width of 40, and nothing
/// else to say. A pocket rotated in the plate has only its corners.
#[test]
fn an_upright_wall_at_an_angle_in_plan_is_no_odd_angle() {
    let block = lines(&[[0.0, 0.0], [60.0, 0.0], [55.0, 40.0], [0.0, 40.0]]);
    let a = rated(&plate(&block, &[], 20.0), 0.1, 3.0);
    assert_eq!(count(&a, "MACH-ODD-ANGLE"), 0, "{:?}", a.report.findings);
    assert_eq!(a.score, 100.0);
    let pocket = vec![(turned(&window(30.0, 20.0), 20.0), 4.0)];
    let a = rated(&plate(&rect(90.0, 70.0), &pocket, 10.0), 0.1, 3.0);
    assert_eq!(count(&a, "MACH-ODD-ANGLE"), 0, "{:?}", a.report.findings);
    assert_eq!(count(&a, "MACH-SHARP-CORNER"), 4);
}

/// "Round all" on the page rounds the corners between flat walls, as before, and the two beside
/// the round wall stay in the list; chosen by number, one of these is refused with the reason.
#[test]
fn the_page_rounds_the_flat_corners_and_leaves_the_round_ones() {
    let moved = |all: Vec<Pt>, x: f64| -> Vec<Pt> {
        let to = |q: Q| [q[0] + x, q[1]];
        let one = |q: Pt| Pt {
            p: to(q.p),
            arc: q.arc.map(|(o, left)| (to(o), left)),
        };
        all.into_iter().map(one).collect()
    };
    let openings = [
        (moved(d_shape(12.0, 60.0), -25.0), 0.0),
        (moved(window(30.0, 30.0), 22.0), 0.0),
    ];
    let step = plate(&rect(100.0, 60.0), &openings, 10.0);
    let fix = |request: &str| -> Value {
        serde_json::from_str(&fix_json("part.step", &step, request)).expect("JSON answer")
    };
    let all = fix(r#"{ "rule": "MACH-SHARP-CORNER" }"#);
    assert_eq!(all["ok"], true, "{}", all["error"]);
    assert_eq!(all["outcome"]["corners"], 4);
    let kept = all["outcome"]["kept"].as_array().expect("kept");
    let sharp = |k: &&Value| k["rule_id"] == "MACH-SHARP-CORNER";
    assert_eq!(kept.iter().filter(sharp).count(), 2);

    let a = rated(&step, 0.1, 3.0);
    let round =
        |m: &machinability::analysis::Mark| m.rule_id == "MACH-SHARP-CORNER" && m.at[0] < 0.0;
    let n = a.marks.iter().position(round).expect("a round corner") + 1;
    let one = fix(&format!(
        r#"{{ "rule": "MACH-SHARP-CORNER", "findings": [{n}] }}"#
    ));
    assert_eq!(one["ok"], false);
    let why = one["error"].as_str().expect("error");
    assert!(why.contains("not between two plane walls"), "{why}");
}
