//! What is left out beside a hole and what is not (MACH-HOLE-EDGE, CamCraftLabs#1618): a drafted wall
//! or the leaning upper part of a side is a side, a small chamfer or round is an edge break; and the
//! end of a bore near the skin of a bar, whatever shape it has. Each wall is worked out by hand in
//! the comment of its test. Provenance: our own tests on our own parts.

#[allow(dead_code)]
mod holepart;
#[allow(dead_code)]
mod holerate;
#[allow(dead_code)]
mod stepgen;

use holepart::{Bore, Cut, Drafted, End, Outside, Piece, drafted, part, plain, sided};
use holerate::{bar, none, one, plain_text, rated_text, thin};

fn tan(degrees: f64) -> f64 {
    degrees.to_radians().tan()
}

fn cos(degrees: f64) -> f64 {
    degrees.to_radians().cos()
}

/// A boss 40 x 30 at its top, R4 there, on a plate 80 x 60 x 10, with a D6 hole `web` (square to the
/// drafted wall) from its side.
fn boss(draft: f64, high: f64, web: f64) -> String {
    let shape = Drafted {
        middle: [40.0, 30.0],
        half: [20.0, 15.0],
        corner: 4.0,
        levels: vec![[10.0, high * tan(draft)], [10.0 + high, 0.0]],
        boss: true,
    };
    let x = 60.0 - web / cos(draft) - 3.0;
    drafted(
        [80.0, 60.0, 10.0],
        &shape,
        &[plain([x, 30.0], 6.0, 10.0 + high)],
    )
}

/// A pocket 30 x 20 at its floor, R4 there, in a block 80 x 60 x 20, with a D6 hole beside it.
fn pocket(draft: f64, deep: f64, web: f64) -> String {
    let more = deep * tan(draft);
    let shape = Drafted {
        middle: [50.0, 30.0],
        half: [15.0, 10.0],
        corner: 4.0,
        levels: vec![[20.0 - deep, 0.0], [20.0, more]],
        boss: false,
    };
    let x = 35.0 - more - web / cos(draft) - 3.0;
    drafted([80.0, 60.0, 20.0], &shape, &[plain([x, 30.0], 6.0, 20.0)])
}

#[test]
fn a_drafted_wall_is_a_side() {
    for draft in [3.0, 5.0, 7.0, 10.0, 15.0, 20.0] {
        for high in [2.0, 5.0, 10.0, 12.0] {
            let name = format!("{draft} degrees, {high}");
            one(
                &format!("boss {name}"),
                &rated_text(&boss(draft, high, 0.5)),
                0.5,
            );
            one(
                &format!("pocket {name}"),
                &rated_text(&pocket(draft, high, 0.5)),
                0.5,
            );
            none(&name, &plain_text(&boss(draft, high, 1.2)));
            none(&name, &plain_text(&pocket(draft, high, 1.2)));
        }
    }
}

#[test]
fn the_leaning_upper_part_of_a_side_is_a_side() {
    // A block 20 high; the upper `deep` mm of its side lean. D6, `web` from that part at the top.
    let at = |lean: f64, deep: f64, web: f64| {
        let over = deep * tan(lean);
        let outline = [Piece::Line([0.0, 20.0 - deep]), Piece::Line([over, 20.0])];
        let x = over + web / cos(lean) + 3.0;
        let hole = plain([x, 20.0], 6.0, 20.0);
        sided([60.0, 40.0, 20.0], 0.0, &outline, &[hole])
    };
    for (lean, deep) in [
        (10.0, 2.0),
        (10.0, 4.0),
        (10.0, 10.0),
        (10.0, 11.0),
        (20.0, 2.0),
        (20.0, 4.0),
        (20.0, 10.0),
        (45.0, 3.0),
        (45.0, 10.0),
        (45.0, 11.0),
    ] {
        let name = format!("lean {lean}, deep {deep}");
        one(&name, &rated_text(&at(lean, deep, 0.5)), 0.5);
        none(&name, &plain_text(&at(lean, deep, 1.2)));
    }
    // A chamfer of a standard size at the same place takes the edge off: the side is 3 mm away.
    for deep in [1.0, 1.6, 2.5] {
        none("chamfer", &plain_text(&at(45.0, deep, 0.4)));
    }
}

/// A D30 bar 20 high with a D6 bore square to its axis, `off` from the middle, that ends at y.
fn blind(off: f64, y: f64, end: End) -> String {
    let bore = Bore {
        wall: vec![[-y, 3.0], [15.0, 3.0]],
        end,
    };
    part(bar(15.0, 20.0), &[Cut::CrossBore { off, z: 10.0, bore }])
}

const ENDS: [End; 5] = [
    End::Flat,
    End::Point(118.0),
    End::Point(90.0),
    End::Ball,
    End::Round(0.5),
];

/// The wall at the end of the full bore: from its far side, off + 3 from the middle, to the skin.
fn wall(off: f64, y: f64) -> f64 {
    15.0 - (off + 3.0).hypot(y)
}

#[test]
fn a_blind_cross_hole_near_the_skin() {
    for end in ENDS {
        for (off, y) in [
            (11.5, -3.0),
            (11.5, -2.0),
            (11.5, -1.0),
            (11.5, -0.5),
            (11.2, -3.0),
            (11.2, 0.0),
            (10.7, -3.0),
        ] {
            let name = format!("{end:?} off {off} to {y}");
            one(&name, &rated_text(&blind(off, y, end)), wall(off, y));
        }
        for (off, y) in [(10.6, -3.0), (10.85, -2.0), (10.95, -1.0), (0.0, -14.0)] {
            let name = format!("{end:?} off {off} to {y}");
            none(&name, &rated_text(&blind(off, y, end)));
        }
    }
}

#[test]
fn past_the_middle_of_the_bar_the_wall_ahead_counts_too() {
    // With a flat end at y = 6.5 and its far side 13 from the middle: 15 - 14.53 = 0.47 there, and
    // 2.00 at y = 0. A bore that stops short of the far skin: 15 - sqrt(9 + 14 * 14) = 0.68.
    for (off, y) in [(10.0, 6.5), (0.0, 14.0)] {
        let name = format!("off {off} to {y}");
        one(&name, &rated_text(&blind(off, y, End::Flat)), wall(off, y));
    }
    // The drill point at y = 12.5 is 14.31 deep: 0.69 of the bar is left ahead of it.
    let tip = 12.5 + 3.0 / tan(59.0);
    let a = rated_text(&blind(0.0, 12.5, End::Point(118.0)));
    one("tip", &a, 15.0 - tip);
}

#[test]
fn one_wall_beside_a_cross_hole_is_told_once() {
    // 0.50 at y = 0, and less at the end past it: 0.47 at y = 1 and 0.19 at y = 3.
    for end in ENDS {
        for y in [0.0, 1.0, 3.0] {
            let a = rated_text(&blind(11.5, y, end));
            assert_eq!(thin(&a).len(), 1, "{end:?} {y}: {:?}", thin(&a));
            // A ball about (11.5, y) comes nearer than its rim: 0.12 at y = 3.
            let ball = matches!(end, End::Ball).then(|| 12.0 - 11.5_f64.hypot(y));
            let least = ball.unwrap_or(wall(11.5, y)).min(0.5);
            assert!(
                (thin(&a)[0] - least).abs() < 0.02,
                "{end:?}: {:?}",
                thin(&a)
            );
        }
    }
}

#[test]
fn a_cone_step_and_a_flat_step_in_a_cross_hole() {
    // D6 as far as y = -2, then a step to D3 that goes on to y = 6. The wall beside the D6 is
    // thickest at the step: 15 - sqrt(14.5 * 14.5 + 4) = 0.36.
    for from in [2.0, 1.0] {
        let bore = Bore {
            wall: vec![[-6.0, 1.5], [from, 1.5], [2.0, 3.0], [15.0, 3.0]],
            end: End::Flat,
        };
        let cut = Cut::CrossBore {
            off: 11.5,
            z: 10.0,
            bore,
        };
        let a = rated_text(&part(bar(15.0, 20.0), &[cut]));
        one(&format!("from {from}"), &a, wall(11.5, 2.0));
    }
}

#[test]
fn a_mouth_with_a_countersink_is_no_thin_wall() {
    // D6 square to a D30 bar, blind at y = 5, with 45 degrees at the mouth from y = -`from` on. Near
    // the mouth the cone is thin, as each mouth is; the wall is the one at y = 0.
    let sunk = |off: f64, from: f64| {
        let bore = Bore {
            wall: vec![[-5.0, 3.0], [from, 3.0], [15.0, 18.0 - from]],
            end: End::Point(118.0),
        };
        let cut = Cut::CrossBore { off, z: 20.0, bore };
        plain_text(&part(bar(15.0, 40.0), &[cut]))
    };
    for (off, from) in [(0.0, 13.5), (5.0, 12.0), (9.0, 8.0), (9.0, 7.0)] {
        none(&format!("off {off} from {from}"), &sunk(off, from));
    }
}

#[test]
fn a_drill_point_over_a_flat_side() {
    // A block 20 high, D6 from the top, its tip 0.40 above the bottom.
    let at = |left: f64| {
        let bore = Bore {
            wall: vec![[left + 3.0 / tan(59.0), 3.0], [20.0, 3.0]],
            end: End::Point(118.0),
        };
        let size = [60.0, 40.0, 20.0];
        let cut = Cut::Bore {
            at: [30.0, 20.0],
            bore,
            from_top: true,
        };
        rated_text(&part(Outside::Block { size, lean: 0.0 }, &[cut]))
    };
    one("0.40", &at(0.4), 0.4);
    none("1.20", &at(1.2));
}

#[test]
fn a_side_that_leans_more_than_75_degrees() {
    // The side leans `lean` degrees over the whole height of 3 mm, thin at the top edge: from there
    // the way across is the shortest one.
    let at = |lean: f64, web: f64| {
        let over = 3.0 * tan(lean);
        let hole = plain([over + web + 1.5, 20.0], 3.0, 3.0);
        rated_text(&part(
            Outside::Block {
                size: [over + 40.0, 40.0, 3.0],
                lean: over,
            },
            &[hole],
        ))
    };
    for lean in [77.0, 80.0, 85.0] {
        one(&format!("lean {lean}"), &at(lean, 0.6), 0.6);
        none(&format!("thick, lean {lean}"), &at(lean, 1.2));
    }
}

#[test]
fn a_hole_that_touches_a_side_is_not_left_out() {
    // The end of the bore, or its wall, just reaches the other side: nothing is left there.
    let block = || Outside::Block {
        size: [40.0, 30.0, 20.0],
        lean: 0.0,
    };
    let bore = |t: f64, end| Bore {
        wall: vec![[t, 3.0], [20.0, 3.0]],
        end,
    };
    let point = 3.0 / 59.0_f64.to_radians().tan();
    let down = |bore| Cut::Bore {
        at: [20.0, 15.0],
        bore,
        from_top: true,
    };
    for (name, cut) in [
        ("ball", down(bore(3.0, End::Ball))),
        ("point", down(bore(point, End::Point(118.0)))),
        ("side", plain([3.0, 15.0], 6.0, 20.0)),
    ] {
        for a in [
            plain_text(&part(block(), std::slice::from_ref(&cut))),
            holerate::askew_text(&part(block(), &[cut])),
        ] {
            let said = thin(&a).iter().any(|w| *w < 0.05) || !a.not_measured.is_empty();
            assert!(said, "{name}: {:?} {:?}", thin(&a), a.not_measured);
        }
    }
}
