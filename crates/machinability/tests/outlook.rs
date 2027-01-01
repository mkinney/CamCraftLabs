//! The verdict of a part with a finding that says "cannot be made" (CamCraftLabs#1644): costly, but possible, with
//! its way; not in one piece; or not known. Each answer was worked out by hand from how the part is built,
//! in mm and, as a part of its own, in inches. Provenance: our own geometry.

#[path = "common/cells.rs"]
mod cells;
#[path = "common/rounds.rs"]
mod rounds;
#[path = "common/shapes.rs"]
mod shapes;

use machinability::brep::Brep;
use machinability::geom::V;
use machinability::outlook::{Kind, Way};
use machinability::rotate::rate;
use machinability::settings::parse_directions;
use machinability::{Analysis, Settings};
use rounds::{Round, block, pocket};
use shapes::{P, Shape};

const TOP: V = [0.0, 0.0, 1.0];
const BOTTOM: V = [0.0, 0.0, -1.0];
const RIGHT: V = [1.0, 0.0, 0.0];
const FRONT: V = [0.0, -1.0, 0.0];
const BACK: V = [0.0, 1.0, 0.0];
/// A block of 90 x 70 x 40 mm, and one of 4 x 3 x 2 inches.
const BLOCKS: [V; 2] = [[90.0, 70.0, 40.0], [101.6, 76.2, 50.8]];
const REACH: &str = "Face that the tool cannot reach";

fn rated(b: &Brep, directions: &str, material: &str) -> Analysis {
    let s = Settings {
        directions: parse_directions(directions).expect("directions"),
        material: material.into(),
        ..Settings::default()
    };
    rate("part", b, &s).expect("rate")
}

fn from_top(b: &Brep) -> Analysis {
    rated(b, "top", "aluminum-6061")
}

fn kind(a: &Analysis) -> Option<Kind> {
    a.outlook.as_ref().map(|o| o.kind)
}

/// A round pocket in each of the sides `ups`: 16 mm wide and 6 mm deep, or 3/4 and 1/4 inch. Those in the front
/// and the back, the top and the bottom are 18 mm apart along X, so that no two are one hole.
fn pockets(size: V, ups: &[V]) -> Brep {
    let (d, deep) = [(16.0, 6.0), (19.05, 6.35)][usize::from(size == BLOCKS[1])];
    let round = |up: &V| Round {
        up: *up,
        by: [if [TOP, FRONT].contains(up) { 18.0 } else { 0.0 }, 0.0],
        faces: pocket(d, deep),
    };
    block(size, &[], &ups.iter().map(round).collect::<Vec<_>>())
}

/// A pocket with square corners, half as long and as wide as the block, `deep` (1: right through) of its height.
fn square(size: V, deep: f64) -> Brep {
    let [x, y, z] = size;
    let low = [x / 4.0, y / 4.0, z * (1.0 - deep)];
    cells::without(size, &[[low, [x * 0.75, y * 0.75, z]]])
}

/// A part with one feature in each of some sides needs a setup for each, and 4 or 5 axes need one or two
/// clampings: one when a side is left to hold it by.
#[test]
fn another_side_or_more_setups_are_costly_but_possible() {
    for size in BLOCKS {
        for (ups, want) in [
            (&[RIGHT][..], "costly, but possible; 1 setup: right"),
            (
                &[TOP, BOTTOM],
                "costly, but possible; 2 setups: top, bottom; 1 or 2 with 4 or 5 axes",
            ),
            (
                &[TOP, RIGHT, FRONT],
                "costly, but possible; 3 setups: top, right, front; 1 or 2 with 4 or 5 axes",
            ),
        ] {
            let a = from_top(&pockets(size, ups));
            assert_eq!((kind(&a), &a.verdict[..]), (Some(Kind::Possible), want));
            assert!(a.score > 39.0 && a.score <= 69.0, "{}", a.score);
            // The findings stay, and so does what a requirement counts.
            assert!(a.report.to_json().expect("json").contains("will_fail"));
        }
    }
}

/// A wall with a gusset at its foot: its corners are sharp from the top, and a tool from the right cuts them. The
/// check counts one setup, because the top reaches each face; the verdict names both sides, as the hint does.
#[test]
fn a_side_that_only_a_corner_needs_is_named() {
    let path = "../../data/mold/test-parts/gusset_wall.brep.json";
    let a = from_top(&machinability::reader::load(path).expect("load"));
    let want = "costly, but possible; 2 setups: top, right; 1 or 2 with 4 or 5 axes";
    assert_eq!(a.verdict, want);
}

/// Four sides round the X axis. 3 axes: four setups. 4 axes (A round X) or 3+2: four positions in one clamping,
/// held by the ends; not costly for that reason.
#[test]
fn four_sides_with_three_four_and_five_axes() {
    for size in BLOCKS {
        let b = pockets(size, &[TOP, BOTTOM, FRONT, BACK]);
        let three =
            "costly, but possible; 4 setups: top, bottom, back, front; 1 or 2 with 4 or 5 axes";
        assert_eq!(from_top(&b).verdict, three);
        for machine in ["4axis", "3+2"] {
            let a = rated(&b, machine, "aluminum-6061");
            assert_eq!((a.setups, kind(&a)), (Some(4), None), "{machine}");
            // 8 points off for the four positions; the notes on the holes take the rest.
            let setups = a.deductions.iter().find(|d| d.rule_id == "MACH-SETUPS");
            assert_eq!(setups.map(|d| d.points), Some(8.0), "{machine}");
            assert_eq!(a.verdict, "moderate", "{machine}");
        }
        // B round Y sees neither the front nor the back, and no other machine was looked for.
        let a = rated(&b, "4axis-b", "aluminum-6061");
        assert_eq!(kind(&a), Some(Kind::NotKnown));
        let want = format!("not known whether it can be made; still open: {REACH}");
        assert_eq!(a.verdict, want);
    }
}

/// A wire goes through a corner that goes through, an electrode sinks into one that is open to the top; more
/// axes change neither. Nothing is known for a plastic, which does not conduct.
#[test]
fn a_sharp_corner_has_a_way_only_where_the_shape_and_the_material_allow_it() {
    for size in BLOCKS {
        for (deep, way, words) in [
            (1.0, Way::WireEdm, "wire EDM for sharp inside corners"),
            (0.25, Way::SinkerEdm, "sinker EDM for sharp inside corners"),
        ] {
            let b = square(size, deep);
            for machine in ["top", "4axis", "3+2"] {
                let a = rated(&b, machine, "aluminum-6061");
                let o = a.outlook.as_ref().expect("outlook");
                assert_eq!((o.kind, &o.ways[..]), (Kind::Possible, &[way][..]));
                assert_eq!(a.verdict, format!("costly, but possible; {words}"));
            }
            let a = rated(&b, "top", "abs");
            let want = "not known whether it can be made; still open: Sharp inside corner";
            assert_eq!((kind(&a), &a.verdict[..]), (Some(Kind::NotKnown), want));
        }
    }
}

/// The hint and the verdict agree: with the right side up the tool reaches all, and the corners have a way.
#[test]
fn a_square_pocket_in_the_side_needs_the_side_up_and_the_way() {
    let b = cells::without(
        [90.0, 70.0, 40.0],
        &[[[80.0, 20.0, 10.0], [90.0, 50.0, 30.0]]],
    );
    let a = from_top(&b);
    let want = "costly, but possible; 1 setup: right; sinker EDM for sharp inside corners";
    assert_eq!(a.verdict, want);
    let hint = a.rotate.as_ref().expect("hint");
    let text =
        format!("Rotate the part: right side up. Then it can be made in one setup ({want}).");
    assert_eq!(hint.text, text);
    // A tool alone does not make it.
    assert!(!hint.made);
}

/// A room 20 mm (1 inch) wide in the middle of a block: no side and no machine gets a tool in.
#[test]
fn a_closed_room_is_not_made_in_one_piece() {
    for k in [20.0, 25.4] {
        let b = cells::without([3.0 * k; 3], &[[[k; 3], [2.0 * k; 3]]]);
        for machine in ["top", "6", "4axis-reclamp", "3+2"] {
            let a = rated(&b, machine, "aluminum-6061");
            assert_eq!(kind(&a), Some(Kind::NotInOnePiece), "{machine}");
            let want = "cannot be made in one piece: no tool gets into a closed room";
            assert_eq!(a.verdict, want);
            assert!(a.score <= 39.0);
        }
        // With a hole of 2 mm into it, it is no closed room: nobody knows.
        let hole = [
            [1.5 * k - 1.0, 1.5 * k - 1.0, 2.0 * k],
            [1.5 * k + 1.0, 1.5 * k + 1.0, 3.0 * k],
        ];
        let b = cells::without([3.0 * k; 3], &[[[k; 3], [2.0 * k; 3]], hole]);
        assert_eq!(kind(&from_top(&b)), Some(Kind::NotKnown));
    }
}

/// A T-slot through the block: whether a T-slot cutter gets in is not measured, so nothing is promised.
#[test]
fn a_t_slot_is_not_known() {
    for k in [1.0, 1.27] {
        let at = |x0: f64, x1: f64, z0: f64, z1: f64| {
            [[x0 * k, 0.0, z0 * k], [x1 * k, 70.0 * k, z1 * k]]
        };
        let b = cells::without(
            [90.0 * k, 70.0 * k, 40.0 * k],
            &[at(38.0, 52.0, 20.0, 40.0), at(30.0, 60.0, 10.0, 20.0)],
        );
        let a = rated(&b, "3+2", "abs");
        assert_eq!(kind(&a), Some(Kind::NotKnown), "{}", a.verdict);
        assert!(
            a.verdict
                .starts_with("not known whether it can be made; still open: ")
        );
        assert!(a.score <= 39.0);
    }
}

/// A block with a hole through it from the front, `high` up, down to the middle of the underside at 45 degrees.
fn slanted([x, y, z]: V, d: f64) -> Brep {
    let high = y / 2.0;
    let n = 48;
    let round = |i: usize| (i as f64 * 360.0 / n as f64).to_radians().sin_cos();
    // Across the hole, and along the slope: a circle seen at 45 degrees on both faces.
    let mouth = |i: usize| {
        let (s, c) = round(i);
        (d / 2.0 * c, d / 2.0 * s * std::f64::consts::SQRT_2)
    };
    let front = |i: usize| [mouth(i).0, -y / 2.0, high + mouth(i).1];
    let under = |i: usize| [mouth(i).0, mouth(i).1, 0.0];
    // From a point of the mouth out to the edge of its face.
    let out = |(a, b): (f64, f64), (w, lo, hi): (f64, f64, f64), mid: f64| -> P {
        let (ca, cb) = (a, b - mid);
        let tb = match cb {
            _ if cb.abs() < 1e-9 => f64::MAX,
            _ if cb > 0.0 => (hi - mid) / cb,
            _ => (lo - mid) / cb,
        };
        let k = (w / ca.abs()).min(tb);
        [ca * k, mid + cb * k]
    };
    let ring = |at: &dyn Fn(P) -> V, mid: f64, size: (f64, f64, f64), flip: bool| -> Vec<Vec<V>> {
        let corner = [45.0_f64, 135.0, 225.0, 315.0];
        let mut all = Vec::new();
        for i in 0..n {
            let j = (i + 1) % n;
            let [p, q] = [i, j].map(|i| (mouth(i).0, mid + mouth(i).1));
            let [a, b] = [p, q].map(|p| out(p, size, mid));
            let mut poly = vec![at([p.0, p.1]), at(a)];
            // Two sides of the face meet between the two points.
            if (a[0] - b[0]).abs() > 1e-9 && (a[1] - b[1]).abs() > 1e-9 {
                let wide = |p: P| (p[0].abs() - size.0).abs() < 1e-9;
                let c = if wide(a) { [a[0], b[1]] } else { [b[0], a[1]] };
                poly.push(at(c));
            }
            poly.extend([at(b), at([q.0, q.1])]);
            if flip {
                poly.reverse();
            }
            all.push(poly);
        }
        assert_eq!(corner.len(), all.iter().filter(|p| p.len() == 5).count());
        all
    };
    let (w, l) = (x / 2.0, y / 2.0);
    let mut s = Shape::default();
    s.plane(BOTTOM, ring(&|p| [p[0], p[1], 0.0], 0.0, (w, -l, l), true));
    s.plane(FRONT, ring(&|p| [p[0], -l, p[1]], high, (w, 0.0, z), false));
    let quad = |a: V, b: V, c: V, d: V| vec![vec![a, b, c, d]];
    s.plane(
        RIGHT,
        quad([w, -l, 0.0], [w, l, 0.0], [w, l, z], [w, -l, z]),
    );
    s.plane(
        [-1.0, 0.0, 0.0],
        quad([-w, l, 0.0], [-w, -l, 0.0], [-w, -l, z], [-w, l, z]),
    );
    s.plane(BACK, quad([w, l, 0.0], [-w, l, 0.0], [-w, l, z], [w, l, z]));
    s.plane(TOP, quad([-w, -l, z], [w, -l, z], [w, l, z], [-w, l, z]));
    let wall = |i: usize| {
        let j = (i + 1) % n;
        vec![under(i), front(i), front(j), under(j)]
    };
    s.round(d / 2.0, (0..n).map(wall).collect());
    let mut b = s.done();
    let hole = b.faces.last_mut().expect("the hole");
    let half = std::f64::consts::FRAC_1_SQRT_2;
    (hole.axis, hole.origin) = (Some([0.0, -half, half]), Some([0.0; 3]));
    hole.concave = Some(true);
    b
}

/// A hole at 45 degrees: no side reaches all of it, and the outside is the raw block, which needs no cut. On 3
/// axes the part is tilted once; on 4 axes (A round X) and 3+2 the machine tilts it, in one clamping.
#[test]
fn a_slanted_hole_with_three_four_and_five_axes() {
    for (size, d) in [([90.0, 60.0, 50.0], 10.0), ([101.6, 63.5, 50.8], 12.7)] {
        let b = slanted(size, d);
        let a = from_top(&b);
        let o = a.outlook.as_ref().expect("outlook");
        assert_eq!(
            (o.kind, &o.ways[..]),
            (Kind::Possible, &[Way::Tilt][..]),
            "{}",
            a.verdict
        );
        assert_eq!(
            a.verdict,
            "costly, but possible; 1 setup: top-front; the part tilted for a slanted hole"
        );
        for machine in ["4axis", "3+2"] {
            let a = rated(&b, machine, "aluminum-6061");
            assert_eq!(
                (kind(&a), a.setups),
                (None, Some(1)),
                "{machine}: {}",
                a.verdict
            );
        }
    }
}

/// From a block that is too small, or on a machine that is too small, no way makes the part.
#[test]
fn a_part_larger_than_the_block_or_the_machine_stays_impossible() {
    let small = Some([80.0, 60.0, 30.0]);
    for (stock, travel) in [(small, None), (None, small)] {
        let s = Settings {
            stock,
            travel,
            ..Settings::default()
        };
        let a = rate("part", &square(BLOCKS[0], 0.25), &s).expect("rate");
        assert_eq!(kind(&a), Some(Kind::Impossible));
        assert_eq!(a.verdict, "impossible on 3-axis as designed");
        assert!(a.score <= 39.0);
    }
}

/// Worked by hand for the decision file. Four equal corners: 25, and 3 x 5 % of 25 for the other places, so 28.75
/// off; 71.25 is over the cap of 69.
#[test]
fn the_score_of_a_possible_part_stays_under_moderate() {
    let a = from_top(&square(BLOCKS[0], 1.0));
    let corners = a
        .deductions
        .iter()
        .find(|d| d.rule_id == "MACH-SHARP-CORNER");
    assert!(corners.is_some_and(|d| (d.points - 28.75).abs() < 1e-9));
    assert_eq!(a.score, 69.0);
    // In a plastic no way is known for them, and the cap is the old one.
    assert_eq!(rated(&square(BLOCKS[0], 1.0), "top", "abs").score, 39.0);
}
