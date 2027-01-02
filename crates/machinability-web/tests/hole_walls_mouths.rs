//! A face beside a hole is left out only for the part of the hole that it belongs to (MACH-HOLE-EDGE,
//! CamCraftLabs#1618): a counterbore under a sloping face, the end of a blind hole beside a chamfer, a
//! hole near a round edge of a bar, and the floor of one hole beside another. Each wall is worked out
//! by hand in the comment of its test. Provenance: our own tests on our own parts.

#[allow(dead_code)]
mod holepart;
#[allow(dead_code)]
mod holerate;
#[allow(dead_code)]
mod stepgen;

use findings::Severity;
use holepart::{Bore, Cut, End, Piece, Slope, on_a_cone, part, plain, round_edged, sided, sloped};
use holerate::{bar, both, none, one, plain_text, rated_text, thin};

/// A block 60 x 40 whose top slopes, about 60 high, with an upright hole in its middle: D12 from the
/// bottom up to a step, then D5. `long` is the length of a conical step, 0 for a flat one. The
/// nearest place of the top to the rim of the step, 6 from the axis on the low side, is `wall` away.
fn stepped(degrees: f64, long: f64, wall: f64) -> String {
    let low = 60.0 - 30.0 * degrees.to_radians().tan();
    let block = Slope {
        size: [60.0, 40.0],
        low,
        degrees,
    };
    let step = block.top(24.0) - wall / degrees.to_radians().cos();
    let wall = vec![[0.0, 6.0], [step, 6.0], [step + long, 2.5], [200.0, 2.5]];
    let end = End::Through;
    sloped(block, [30.0, 20.0], &Bore { wall, end })
}

#[test]
fn a_counterbore_under_a_sloping_face() {
    for degrees in [
        5.0, 10.0, 20.0, 30.0, 40.0, 44.0, 45.0, 46.0, 47.0, 50.0, 55.0,
    ] {
        let name = format!("flat step, slope {degrees}");
        one(&name, &rated_text(&stepped(degrees, 0.0, 0.4)), 0.4);
        none(&name, &rated_text(&stepped(degrees, 0.0, 1.3)));
    }
}

#[test]
fn a_cone_step_under_a_sloping_face() {
    // From 25 degrees on the rim of the D12 is nearer to the top than the narrow end of the cone.
    for degrees in [25.0, 30.0, 40.0, 44.0, 45.0, 46.0, 47.0, 50.0, 55.0] {
        let name = format!("cone step, slope {degrees}");
        one(&name, &rated_text(&stepped(degrees, 1.5, 0.4)), 0.4);
        none(&name, &rated_text(&stepped(degrees, 1.5, 1.3)));
    }
}

#[test]
fn a_counterbore_under_a_conical_face() {
    // A cone, upright D12 from its bottom up to a flat step, D5 on through its side. The nearest place
    // of the side to the rim of the D12, 6 farther out than the axis of the hole, is `wall` away.
    for (r, high, x) in [
        ([40.0, 4.0], 20.0, 22.0),
        ([40.0, 4.0], 30.0, 22.0),
        ([40.0, 4.0], 40.0, 22.0),
        ([40.0, 10.0], 60.0, 25.0),
    ] {
        let grows: f64 = high / (r[0] - r[1]);
        for (wall, thick) in [(0.4, false), (1.3, true)] {
            let step = (r[0] - x - 6.0) * grows - wall * grows.hypot(1.0);
            let bore = Bore {
                wall: vec![[0.0, 6.0], [step, 6.0], [step, 2.5], [200.0, 2.5]],
                end: End::Through,
            };
            let name = format!("{r:?} {high}, {wall}");
            // With the round side cut in halves right through the mouth its axis is not always found:
            // then the wall is said, with the number from the mesh.
            let [a, b] = both(&on_a_cone(r, high, x, &bore));
            if thick {
                none(&name, &a);
                none(&name, &b);
                assert!(a.not_measured.is_empty() && b.not_measured.is_empty());
            } else {
                one(&name, &a, wall);
                assert!(thin(&b).len() + b.not_measured.len() == 1, "{name}");
            }
        }
    }
}

#[test]
fn a_cone_step_under_a_level_mouth() {
    // A block 20 high, D12 from the bottom, a cone 0.8 long to D5: the rim of the D12 is 0.9 under
    // the top, and nothing of the mouth is near. 45 degrees: a chamfer at the far mouth of a hole
    // through a sheet of 1.2 is no thin wall.
    let hole = |outline: Vec<[f64; 2]>, high: f64| {
        let at = [30.0, 20.0];
        plain_text(&part(
            holerate::block(60.0, 40.0, high),
            &[Cut::Hole { at, outline }],
        ))
    };
    let deep = vec![[0.0, 6.0], [19.1, 6.0], [19.9, 2.5], [20.0, 2.5]];
    let walls = thin(&hole(deep, 20.0));
    assert_eq!(walls.len(), 1, "{walls:?}");
    assert!(walls[0] <= 0.9, "{walls:?}");
    let sheet = vec![[0.0, 3.0], [0.5, 2.5], [1.2, 2.5]];
    none("a chamfer at the far mouth", &hole(sheet, 1.2));
    let both = vec![[0.0, 3.0], [0.5, 2.5], [0.7, 2.5], [1.2, 3.0]];
    none("a chamfer at both mouths", &hole(both, 1.2));
}

#[test]
fn a_countersink_in_a_sloping_face_is_its_own_mouth() {
    // D5 from the bottom with a cone at the mouth, 90 degrees or 60 in a steeper face, that starts
    // from 0.2 to 2 mm under the low side of the mouth.
    for (degrees, half) in [
        (5.0, 45.0),
        (20.0, 45.0),
        (30.0, 45.0),
        (40.0, 30.0),
        (44.0, 30.0),
    ] {
        for deep in [0.2, 0.5, 1.0, 2.0] {
            let block = Slope {
                size: [60.0, 40.0],
                low: 30.0,
                degrees,
            };
            let from = block.top(27.5) - deep;
            let wall = vec![
                [0.0, 2.5],
                [from, 2.5],
                [from + 9.0, 2.5 + 9.0 * f64::to_radians(half).tan()],
            ];
            let end = End::Through;
            let text = sloped(block, [30.0, 20.0], &Bore { wall, end });
            none(&format!("slope {degrees}, {deep} deep"), &rated_text(&text));
        }
    }
}

/// A block 20 high with a chamfer `c` x 45 degrees at the edge between its bottom and a side, and a
/// bore from the top beside that side.
fn chamfered(c: f64, x: f64, bore: Bore) -> String {
    let outline = [Piece::Line([0.0, c]), Piece::Line([0.0, 20.0])];
    let hole = Cut::Bore {
        at: [x, 20.0],
        bore,
        from_top: true,
    };
    sided([60.0, 40.0, 20.0], c, &outline, &[hole])
}

#[test]
fn the_end_of_a_blind_hole_beside_a_small_chamfer() {
    // From the corner of the end, `w` from the side and `e` over the bottom, square to the chamfer:
    // (w + e - c) / sqrt 2.
    let blind = |c: f64, w: f64, e: f64| {
        let wall = vec![[e, 3.0], [20.0, 3.0]];
        let end = End::Flat;
        rated_text(&chamfered(c, w + 3.0, Bore { wall, end }))
    };
    for (c, w, e) in [
        (2.5, 1.3, 1.5),
        (2.5, 1.2, 1.5),
        (2.0, 1.1, 1.1),
        (2.6, 1.2, 1.6),
    ] {
        let wall = (w + e - c) / 2.0_f64.sqrt();
        one(&format!("{c} {w} {e}"), &blind(c, w, e), wall);
    }
    none("thick", &blind(2.5, 2.0, 2.3));
    // The same hole right through comes out beside the chamfer: that takes the edge off its mouth.
    let wall = vec![[0.0, 3.0], [20.0, 3.0]];
    let end = End::Through;
    let through = chamfered(2.5, 5.7, Bore { wall, end });
    none("through", &rated_text(&through));
}

#[test]
fn a_wider_part_behind_a_mouth_beside_a_small_chamfer() {
    // D12 from the top to 1.5 over the bottom, 1.3 from the side, and D5 on through the bottom: only
    // the D5 comes out there. (1.3 + 1.5 - 2.5) / sqrt 2 = 0.21.
    let wall = vec![[0.0, 2.5], [1.5, 2.5], [1.5, 6.0], [20.0, 6.0]];
    let end = End::Through;
    let text = chamfered(2.5, 7.3, Bore { wall, end });
    one("D12", &rated_text(&text), 0.3 / 2.0_f64.sqrt());
}

#[test]
fn a_hole_near_the_round_edge_of_a_bar() {
    // D40, 20 high, R3 round at its top edge: the flat top ends 17 from the middle. The shortest way
    // from the rim of the hole is the one across the top.
    let at = |gap: f64| {
        let hole = plain([17.0 - gap - 3.0, 0.0], 6.0, 20.0);
        rated_text(&round_edged(20.0, 20.0, 3.0, &[hole]))
    };
    for gap in [1.2, 1.5, 2.0, 3.0] {
        let a = at(gap);
        none(&format!("{gap}"), &a);
        assert_eq!(a.not_measured, Vec::<String>::new(), "{gap}");
    }
    for gap in [0.3, 0.6, 0.9] {
        let a = at(gap);
        // The number is from the mesh, which can be off by 0.1.
        let said = a.not_measured.join(" ");
        let about = said
            .split("about ")
            .nth(1)
            .and_then(|t| t.split(' ').next());
        let web: f64 = about.and_then(|t| t.parse().ok()).unwrap_or(f64::MAX);
        assert!((web - gap).abs() < 0.1, "{gap}: {said}");
    }
}

#[test]
fn the_floor_of_a_hole_is_no_side_of_another() {
    // A D30 bar with a D10 bore in its middle and a blind D6 cross hole that ends 0.40 before it.
    let bore = |end: End, tip: f64| Bore {
        wall: vec![[5.4 + tip, 3.0], [15.0, 3.0]],
        end,
    };
    let drill = 3.0 / 59.0_f64.to_radians().tan();
    for (name, bore) in [
        ("flat", bore(End::Flat, 0.0)),
        ("drilled", bore(End::Point(118.0), drill)),
    ] {
        let (off, z) = (0.0, 20.0);
        let cuts = [
            plain([0.0, 0.0], 10.0, 40.0),
            Cut::CrossBore { off, z, bore },
        ];
        one(name, &rated_text(&part(bar(15.0, 40.0), &cuts)), 0.4);
    }
}

#[test]
fn the_wall_over_a_step_under_a_sloping_top_is_told_once() {
    // CamCraftLabs#1660: a block 60 x 40, about 50 high, whose top slopes, with an upright hole in
    // its middle: D6 from the bottom up to a flat step, D4 on through the top. The least wall, from
    // the rim of the D6 on the low side, square to the top, is 0.30. MACH-THIN-WALL tells the
    // middle thickness over the step (0.46 at 3 degrees, 0.96 at 12, and nothing at 25), so the
    // place is told once, with the least wall: by MACH-THIN-WALL with a level top, by
    // MACH-HOLE-EDGE under a sloping one.
    let part = |degrees: f64| {
        let low = 50.0 - 30.0 * degrees.to_radians().tan();
        let block = Slope {
            size: [60.0, 40.0],
            low,
            degrees,
        };
        let step = block.top(27.0) - 0.30 / degrees.to_radians().cos();
        let bore = Bore {
            wall: vec![[0.0, 3.0], [step, 3.0], [step, 2.0], [200.0, 2.0]],
            end: End::Through,
        };
        sloped(block, [30.0, 20.0], &bore)
    };
    let told = |degrees: f64| {
        let a = rated_text(&part(degrees));
        let one: Vec<_> = a
            .report
            .findings
            .iter()
            .filter(|f| {
                matches!(f.rule_id.as_str(), "MACH-THIN-WALL" | "MACH-HOLE-EDGE")
                    && f.severity == Severity::Costly
            })
            .collect();
        assert_eq!(one.len(), 1, "{degrees}: {:?}", a.report.findings);
        let f = one[0];
        let measured = f.why.measured.as_deref().expect("measured");
        let number: f64 = measured
            .split(' ')
            .nth(1)
            .expect("a number")
            .trim_end_matches(" mm")
            .parse()
            .expect("a number");
        assert!((number - 0.30).abs() < 0.005, "{degrees}: {measured}");
        f.rule_id.clone()
    };
    assert_eq!(told(0.0), "MACH-THIN-WALL");
    for degrees in [3.0, 12.0, 25.0] {
        assert_eq!(told(degrees), "MACH-HOLE-EDGE");
    }
}
