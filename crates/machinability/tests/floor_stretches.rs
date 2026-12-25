//! Rounds that material parts into stretches (a pocket from both sides, a rib across a pocket), a
//! floor edge under a ledge, and the words for its tool (CamCraftLabs#1287).
//! Provenance: our own geometry, blocks built here.

#[path = "common/pocket.rs"]
mod pocket;

use machinability::Analysis;
use machinability::brep::{Brep, Face};
use machinability::geom::V;
use machinability::settings::six_axes;
use pocket::{Pocket, WIDE, about_x, face, part, quarter, radii, rate, round, turned};

/// A point of a section across the block: x and z.
type P = [f64; 2];

/// One line of the top of a section, from left to right: a straight one, or a round with its centre
/// and its radius.
#[derive(Clone)]
struct Line {
    points: Vec<P>,
    round: Option<(P, f64)>,
}

fn straight(from: P, to: P) -> Line {
    Line {
        points: vec![from, to],
        round: None,
    }
}

/// The top of a pocket: from the outside to the middle, the points of its right half, the last one
/// the foot of the wall, where a round of radius `r` begins; the left half is its mirror image.
fn pocket_top(right: &[P], r: f64) -> Vec<Line> {
    let [x, z] = right[right.len() - 1];
    let mut half: Vec<Line> = right.windows(2).map(|w| straight(w[1], w[0])).collect();
    let centre = [x - r, z];
    let arc = quarter().into_iter().rev();
    half.push(Line {
        points: arc
            .map(|(sin, cos)| [centre[0] + r * cos, z - r * sin])
            .collect(),
        round: Some((centre, r)),
    });
    half.reverse();
    let mirror = |p: &P| [-p[0], p[1]];
    let mut out: Vec<Line> = half
        .iter()
        .rev()
        .map(|l| Line {
            points: l.points.iter().rev().map(mirror).collect(),
            round: l.round.map(|(c, r)| (mirror(&c), r)),
        })
        .collect();
    out.push(straight([r - x, z - r], [x - r, z - r]));
    out.extend(half);
    out
}

/// The height of a section just right of `x0` and just left of `x1`, between two of its points.
fn heights(top: &[Line], x0: f64, x1: f64) -> P {
    let mid = (x0 + x1) / 2.0;
    let on = top.iter().flat_map(|l| l.points.windows(2));
    let w = on
        .into_iter()
        .find(|w| w[0][0] < mid && mid < w[1][0])
        .expect("a line over each x");
    let z = |x: f64| w[0][1] + (w[1][1] - w[0][1]) * (x - w[0][0]) / (w[1][0] - w[0][0]);
    [z(x0), z(x1)]
}

/// The upright face at `y` between the tops of two sections, on the side of the higher one.
fn step(f: &mut Vec<Face>, y: f64, low: &[Line], high: &[Line], to: V) {
    let points = low.iter().chain(high).flat_map(|l| l.points.clone());
    let mut xs: Vec<f64> = points.map(|p| p[0]).collect();
    xs.sort_by(f64::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    let mut polygons = Vec::new();
    for w in xs.windows(2) {
        let (a, b) = (heights(low, w[0], w[1]), heights(high, w[0], w[1]));
        let mut p = vec![
            [w[0], y, a[0]],
            [w[1], y, a[1]],
            [w[1], y, b[1]],
            [w[0], y, b[0]],
        ];
        p.dedup_by(|a, b| (a[2] - b[2]).abs() < 1e-9 && (a[0] - b[0]).abs() < 1e-9);
        if a[0] < b[0] - 1e-9 || a[1] < b[1] - 1e-9 {
            polygons.push(p);
        }
    }
    if !polygons.is_empty() {
        face(f, to, polygons);
    }
}

/// A block from sections along y, each with its length and its top. All are as wide as the first.
fn block(sections: &[(f64, Vec<Line>)]) -> Brep {
    let first = &sections[0].1;
    let x0 = first[0].points[0][0];
    let x1 = first[first.len() - 1].points.last().expect("a point")[0];
    let ground = vec![straight([x0, 0.0], [x1, 0.0])];
    let mut f = Vec::new();
    let mut y = 0.0;
    let mut before = &ground;
    for (long, top) in sections {
        step(&mut f, y, before, top, [0.0, -1.0, 0.0]);
        step(&mut f, y, top, before, [0.0, 1.0, 0.0]);
        let end = y + long;
        let sides = [
            straight([x0, 0.0], [x0, top[0].points[0][1]]),
            straight(
                [x1, top[top.len() - 1].points.last().expect("a point")[1]],
                [x1, 0.0],
            ),
            straight([x1, 0.0], [x0, 0.0]),
        ];
        for l in top.iter().chain(&sides) {
            let [a, b] = [l.points[0], l.points[l.points.len() - 1]];
            let to = [a[1] - b[1], 0.0, b[0] - a[0]];
            let strips = l.points.windows(2).map(|w| {
                let [k, m] = [w[0], w[1]];
                vec![
                    [k[0], y, k[1]],
                    [m[0], y, m[1]],
                    [m[0], end, m[1]],
                    [k[0], end, k[1]],
                ]
            });
            match l.round {
                Some((c, r)) => {
                    let line = ([0.0, 1.0, 0.0], [c[0], 0.0, c[1]], r);
                    round(&mut f, to, line, strips.collect());
                }
                None => {
                    face(&mut f, to, strips.collect());
                }
            }
        }
        (y, before) = (end, top);
    }
    step(&mut f, y, &ground, before, [0.0, 1.0, 0.0]);
    Brep {
        volume: (x1 - x0) * y * 20.0,
        faces: f,
        edges: Vec::new(),
    }
}

fn flat(x: f64, z: f64) -> Vec<Line> {
    vec![straight([-x, z], [x, z])]
}

/// A pocket 30 wide at its floor and 40 long, with a ledge in its two long walls and a round
/// under them.
fn stepped(lower: f64, ledge: f64, upper: f64, r: f64) -> Brep {
    let (mid, top) = (20.0 + lower, 20.0 + lower + upper);
    let (x, wide) = (15.0, 15.0 + ledge);
    let right = [
        [wide + 10.0, top],
        [wide, top],
        [wide, mid],
        [x, mid],
        [x, 20.0 + r],
    ];
    let wall = (10.0, flat(wide + 10.0, top));
    block(&[wall.clone(), (40.0, pocket_top(&right, r)), wall])
}

/// Two pockets 40 wide, 40 long and `deep` deep in line, with a rib of this thickness and height
/// over the floor between them.
fn ribbed(deep: f64, r: f64, thick: f64, high: f64) -> Brep {
    let top = 20.0 + deep;
    let cell = (
        40.0,
        pocket_top(&[[30.0, top], [20.0, top], [20.0, 20.0 + r]], r),
    );
    let z = 20.0 + high;
    let rib = if high < deep {
        let c = [[-30.0, top], [-20.0, top], [-20.0, z]];
        let d = [[20.0, z], [20.0, top], [30.0, top]];
        let all: Vec<P> = c.into_iter().chain(d).collect();
        all.windows(2).map(|w| straight(w[0], w[1])).collect()
    } else {
        flat(30.0, top)
    };
    let wall = (10.0, flat(30.0, top));
    block(&[wall.clone(), cell.clone(), (thick, rib), cell, wall])
}

/// The part and its copy from below, joined at z = 0: the same pocket from both sides.
fn both_sides(p: Pocket) -> Brep {
    let mut b = part(p);
    // The first face is the underside.
    b.faces.remove(0);
    let below = turned(b.clone(), about_x(180.0));
    b.faces.extend(below.faces);
    for (i, f) in b.faces.iter_mut().enumerate() {
        f.id = i;
    }
    b.volume *= 2.0;
    b
}

fn deep(a: &Analysis) -> Vec<String> {
    let mut all = radii(a);
    all.retain(|w| w.ends_with(" deep"));
    all
}

fn why(a: &Analysis) -> String {
    let mut all = a.report.findings.iter();
    let f = all.find(|f| f.rule_id == "MACH-DEEP-RADIUS");
    f.expect("a deep finding").why.text.clone()
}

/// Each upright corner is as deep as its own pocket, without the web between the two.
#[test]
fn a_corner_of_a_pocket_from_both_sides_is_measured_in_each_pocket() {
    for (rc, mm) in [
        (1.0, 20.0),
        (1.0, 40.0),
        (2.0, 30.0),
        (3.0, 30.0),
        (5.0, 50.0),
    ] {
        let p = Pocket {
            rc,
            deep: mm,
            ..WIDE
        };
        let want = vec![format!("inside radius R{rc:.2} is {mm:.1} mm deep"); 4];
        assert_eq!(deep(&rate(&part(p), None)), want, "one side");
        let b = both_sides(p);
        assert_eq!(deep(&rate(&b, None)), want, "top");
        assert_eq!(deep(&rate(&b, Some(&six_axes()))), want, "6 sides");
    }
}

/// At the limit of 4 diameters neither pocket is too deep: the turn of the one below adds a
/// rounding error, and no finding.
#[test]
fn a_corner_at_the_limit_is_no_finding_from_either_side() {
    let p = Pocket {
        rc: 2.0,
        deep: 16.0,
        ..WIDE
    };
    let six = six_axes();
    assert_eq!(deep(&rate(&part(p), Some(&six))), Vec::<String>::new());
    let both = rate(&both_sides(p), Some(&six));
    assert_eq!(deep(&both), Vec::<String>::new());
}

/// A round that no direction gets at is still told, and a floor edge never by its length.
#[test]
fn a_closed_in_round_is_not_dropped() {
    let mut b = part(Pocket {
        rc: 2.0,
        deep: 20.0,
        ..WIDE
    });
    let lid = vec![
        [-25.0, -35.0, 39.9],
        [25.0, -35.0, 39.9],
        [25.0, 35.0, 39.9],
        [-25.0, 35.0, 39.9],
    ];
    face(&mut b.faces, [0.0, 0.0, -1.0], vec![lid]);
    let want = vec!["inside radius R2.00 is 20.0 mm deep"; 4];
    assert_eq!(deep(&rate(&b, None)), want);
}

/// The shank of a thin tool has no room on a narrow ledge, so the wall over it counts too.
#[test]
fn a_floor_edge_under_a_narrow_ledge_is_as_deep_as_the_pocket() {
    for (lower, ledge, upper, r) in [
        (5.0, 1.0, 60.0, 1.0),
        (5.0, 3.0, 30.0, 2.0),
        (10.0, 1.0, 60.0, 1.0),
        (5.0, 1.0, 30.0, 1.0),
        (5.0, 3.0, 60.0, 2.0),
    ] {
        let a = rate(&stepped(lower, ledge, upper, r), None);
        let mm = lower + upper;
        let want = vec![format!("rounded floor edge, R{r:.2}, {mm:.1} mm deep"); 2];
        assert_eq!(deep(&a), want, "ledge {ledge}");
    }
    // On a ledge as wide as the shank the wall ends.
    let wide = rate(&stepped(10.0, 10.0, 60.0, 1.0), None);
    assert_eq!(deep(&wide), ["rounded floor edge, R1.00, 10.0 mm deep"; 2]);
}

/// The thickness of a rib is not the room for the tool.
#[test]
fn a_rib_across_a_wide_pocket_makes_no_deep_floor_edge() {
    for (mm, r, thick) in [(30.0, 3.0, 2.0), (30.0, 3.0, 6.0), (35.0, 4.0, 4.0)] {
        for high in [10.0, mm] {
            let a = rate(&ribbed(mm, r, thick, high), None);
            assert_eq!(radii(&a), Vec::<String>::new(), "rib {thick} x {high}");
            let line = format!("with an R{r:.2} corner: rounded floor edge");
            assert!(a.tools.iter().any(|t| t.text.contains(&line)));
        }
    }
    // A small round is still measured by the depth of the pocket.
    let small = rate(&ribbed(30.0, 1.0, 4.0, 30.0), None);
    assert_eq!(deep(&small), ["rounded floor edge, R1.00, 30.0 mm deep"; 2]);
}

/// The words name the ball of this radius, and the thicker bull-nose where it has room.
#[test]
fn the_reason_names_the_tools_that_have_room() {
    let top = [
        straight([-20.0, 80.0], [0.0, 80.0]),
        straight([0.0, 80.0], [0.0, 21.0]),
        Line {
            points: quarter()
                .into_iter()
                .map(|(sin, cos)| [1.0 - cos, 21.0 - sin])
                .collect(),
            round: Some(([1.0, 21.0], 1.0)),
        },
        straight([1.0, 20.0], [40.0, 20.0]),
    ];
    let open = why(&rate(&block(&[(8.0, top.to_vec())]), None));
    let ball = "A ball end mill of this radius is 2.0 mm in diameter and must reach 60.0 mm.";
    let thicker = "A thicker bull-nose end mill with the same corner also has room here";
    assert!(open.contains(ball) && open.contains(thicker), "{open}");
    let slot = |a: f64, r: f64| {
        let p = Pocket {
            a,
            r,
            deep: 60.0,
            ..WIDE
        };
        why(&rate(&part(p), None))
    };
    let narrow = slot(2.0, 1.0);
    assert!(
        narrow.contains(ball) && !narrow.contains(thicker),
        "{narrow}"
    );
    let common = slot(6.0, 3.0);
    let room = "The thickest tool that has room here is 12.0 mm in diameter";
    assert!(common.contains(room), "{common}");
    assert!(!common.contains("twice the radius, and it"), "{common}");
}

/// The advice for an upright corner (drill it out first, cut half from each side) is not for a floor
/// edge, also when a tool of the settings comes along it.
#[test]
fn a_floor_edge_gets_no_advice_for_an_upright_corner() {
    let fixes = |p: Pocket, what: &str| -> Vec<String> {
        let a = rate(&part(p), Some(&six_axes()));
        let mut all = a.report.findings.iter();
        let f = all.find(|f| f.rule_id == "MACH-DEEP-RADIUS" && f.what.contains(what));
        let f = f.expect("a deep finding");
        f.suggestions.iter().map(|s| s.fix.clone()).collect()
    };
    let drill = |all: &[String]| all.iter().any(|f| f.starts_with("Drill most of it away"));
    let deep = Pocket { deep: 20.0, ..WIDE };
    let edge = fixes(Pocket { r: 1.0, ..deep }, "floor edge");
    assert_eq!(edge.len(), 2, "{edge:?}");
    let corner = fixes(Pocket { rc: 1.0, ..deep }, "inside radius");
    assert!(drill(&corner) && !drill(&edge), "{corner:?}");
}
