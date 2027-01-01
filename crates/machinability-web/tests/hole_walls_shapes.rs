//! The least wall beside a hole where the way across the hole is not enough (MACH-HOLE-EDGE,
//! CamCraftLabs#1618): sides and holes that lean a lot, a cross hole near the skin of a bar, a hole
//! that is open at one side, tapered holes, blind holes of different depths, a bore off the middle;
//! and the edges that are no thin wall. Each wall is worked out by hand in the comment of its test.
//! Provenance: our own tests on our own parts.

#[allow(dead_code)]
mod holepart;
#[allow(dead_code)]
mod holerate;
#[allow(dead_code)]
mod stepgen;

use holepart::{Cut, Outside, Rim, plain};
use holerate::{bar, block, none, one, plainly, rated, thin};

fn tan(degrees: f64) -> f64 {
    degrees.to_radians().tan()
}

fn cos(degrees: f64) -> f64 {
    degrees.to_radians().cos()
}

#[test]
fn a_side_that_leans_up_to_seventy_degrees() {
    // A D6 hole through a block 100 x 40 x 8 whose side leans. At the top the hole is `web` /
    // cos(lean) from the edge of the side, so `web` square to the side.
    let at = |lean: f64, web: f64, high: f64| {
        let over = high * tan(lean);
        let outside = Outside::Block {
            size: [100.0, 40.0, high],
            lean: over,
        };
        let x = over + web / cos(lean) + 3.0;
        rated(outside, &[plain([x, 20.0], 6.0, high)])
    };
    for (lean, web, high) in [
        (60.0, 0.3, 8.0),
        (46.0, 0.3, 8.0),
        (44.0, 0.5, 8.0),
        (44.0, 0.9, 8.0),
        (30.0, 0.5, 8.0),
        (30.0, 0.9, 8.0),
        (20.0, 0.9, 20.0),
        (10.0, 0.9, 20.0),
        (70.0, 0.9, 8.0),
    ] {
        one(&format!("lean {lean}"), &at(lean, web, high), web);
    }
    for lean in [10.0, 44.0, 60.0, 70.0] {
        none(&format!("thick, lean {lean}"), &at(lean, 1.05, 8.0));
    }
}

#[test]
fn two_holes_in_a_v() {
    // Nearest at the bottom: the axes are (0.90 + 3 + 3 cos) / cos apart there, so that the way from
    // the rim of the upright hole square to the axis of the other is 3.90.
    let at = |lean: f64, web: f64| {
        let apart = (web + 3.0) / cos(lean) + 3.0;
        let other = Cut::Leaning {
            at: [20.0 + apart, 20.0],
            r: 3.0,
            lean: lean.to_radians(),
        };
        rated(
            block(100.0, 40.0, 10.0),
            &[plain([20.0, 20.0], 6.0, 10.0), other],
        )
    };
    for lean in [10.0, 20.0, 30.0, 40.0, 55.0] {
        one(&format!("lean {lean}"), &at(lean, 0.9), 0.9);
        none(&format!("thick, lean {lean}"), &at(lean, 1.05));
    }
}

#[test]
fn a_cross_hole_near_the_skin_of_a_bar() {
    // D30, 20 high, D6 square to the axis and right through: 15 - 11.5 - 3 = 0.50.
    let at = |off: f64| {
        let cut = Cut::Cross {
            off: -off,
            z: 10.0,
            r: 3.0,
        };
        rated(bar(15.0, 20.0), &[cut])
    };
    let a = at(11.5);
    one("0.50", &a, 0.5);
    let mut what = a.report.findings.iter().map(|f| f.what.as_str());
    assert!(what.any(|w| w.contains(": hole D6.0") && w.contains("web of 0.50 mm")));
    one("0.20", &at(11.8), 0.2);
    one("0.95", &at(11.05), 0.95);
    // Through the middle, or not that far off it, the mouth alone is thin: no finding.
    for off in [0.0, 5.0, 9.0, 10.95] {
        none(&format!("off {off}"), &at(off));
    }
}

#[test]
fn a_hole_that_is_open_at_one_side() {
    // D10, 5.5 from the side y = 0, open at x = 0: 0.50 while the axis is in the block, and else from
    // the corner of the opening, 5.5 - sqrt(25 - x * x).
    let size = [40.0, 30.0, 10.0];
    let at = |x: f64, y: f64| {
        rated(
            Outside::Open {
                size,
                at: [x, y],
                r: 5.0,
            },
            &[],
        )
    };
    for x in [0.0, 1.0, 4.0, 4.3, 4.35, 4.5, 4.7, 4.9] {
        one(&format!("x {x}"), &at(x, 5.5), 0.5);
        none(&format!("thick, x {x}"), &at(x, 6.05));
    }
    for x in [-1.0_f64, -2.0, -3.0] {
        let reach = (25.0 - x * x).sqrt();
        one(&format!("x {x}"), &at(x, reach + 0.5), 0.5);
        none(&format!("thick, x {x}"), &at(x, reach + 1.05));
    }
    // The opening alone is no thin wall.
    none("alone", &at(4.5, 15.0));
}

#[test]
fn tapered_holes_count_with_their_radius_at_each_depth() {
    let taper = |x: f64, low: f64, high: f64| Cut::Hole {
        at: [x, 20.0],
        outline: vec![[0.0, low], [10.0, high]],
    };
    // D6 to D10 and D10 to D6, 10.5 apart: 2.5 across at each depth.
    let pair = |apart: f64| {
        let cuts = [taper(20.0, 3.0, 5.0), taper(20.0 + apart, 5.0, 3.0)];
        rated(block(60.0, 40.0, 10.0), &cuts)
    };
    none("2.50", &pair(10.5));
    // 8.6 apart: 0.60 across, and square to the walls, which lean by atan(0.2), 0.59.
    one("0.59", &pair(8.6), 0.59);
    // Both wide at the top: 5 + 5 of 10.5 apart.
    let same = [taper(20.0, 3.0, 5.0), taper(30.5, 3.0, 5.0)];
    one("0.50", &rated(block(60.0, 40.0, 10.0), &same), 0.5);
    // The narrow end at the thin place: R3 at the top, where the side that leans 45 degrees is
    // 0.70 / cos 45 = 0.99 across from it.
    let lean = Outside::Block {
        size: [60.0, 40.0, 10.0],
        lean: 10.0,
    };
    let x = 10.0 + 0.7 / cos(45.0) + 3.0;
    one("0.70", &rated(lean, &[taper(x, 5.0, 3.0)]), 0.7);
}

#[test]
fn blind_holes_that_share_no_depth() {
    // Ends at z = 10 and 9.7, axes 6.3 apart: sqrt(0.3 * 0.3 + 0.3 * 0.3) = 0.42 from rim to rim.
    let pair = |apart: f64, low: f64| {
        let hole = |x, z, from_top| Cut::Blind {
            at: [x, 20.0],
            r: 3.0,
            z,
            from_top,
        };
        let cuts = [hole(20.0, 10.0, true), hole(20.0 + apart, low, false)];
        rated(block(60.0, 40.0, 20.0), &cuts)
    };
    one("0.42", &pair(6.3, 9.7), 0.424);
    one("0.30", &pair(6.3, 10.3), 0.3);
    // One above the other, 3 off: 0.40 between the two flat ends. In line MACH-THIN-WALL has it.
    one("0.40", &pair(3.0, 9.6), 0.4);
    let a = pair(0.0, 9.6);
    none("in line", &a);
    let floor = |f: &findings::Finding| f.rule_id == "MACH-THIN-WALL";
    assert!(a.report.findings.iter().any(floor));
    // Two drill points in line, 0.40 from tip to tip, and 1.05.
    let points = |low: f64| {
        let hole = |z: f64, from_top: bool| Cut::Drilled {
            at: [20.0, 20.0],
            r: 3.0,
            z,
            from_top,
        };
        let cuts = [hole(10.0, true), hole(low, false)];
        rated(block(60.0, 40.0, 20.0), &cuts)
    };
    one("points", &points(9.6), 0.4);
    none("points apart", &points(8.95));
    // sqrt(0.75 * 0.75 + 0.75 * 0.75) = 1.06.
    none("1.06", &pair(6.75, 9.25));
}

#[test]
fn a_bore_off_the_middle_of_a_bar() {
    // D24 in D30, 2.5 off: 15 - 12 - 2.5 = 0.50, whatever the height.
    for high in [10.0, 40.0] {
        let a = rated(bar(15.0, high), &[plain([2.5, 0.0], 24.0, high)]);
        assert_eq!(thin(&a).len(), 1, "{high}: {:?}", a.report.findings);
        assert!((thin(&a)[0] - 0.5).abs() < 0.011, "{high}: {:?}", thin(&a));
    }
    // In the middle MACH-THIN-CYL-WALL has the wall, and it is told once.
    let a = rated(bar(12.7, 40.0), &[plain([0.0, 0.0], 24.0, 40.0)]);
    none("0.70", &a);
    let tube = |f: &&findings::Finding| f.rule_id == "MACH-THIN-CYL-WALL";
    assert_eq!(a.report.findings.iter().filter(tube).count(), 1);
}

#[test]
fn a_hole_in_a_round_corner() {
    // D6 in an R8 outside corner, on the line from its middle to the corner: 8 - 4.4 - 3 = 0.60, and
    // 8 - 3.9 - 3 = 1.10. The flat sides are 8 - 3.11 - 3 = 1.89 away.
    for high in [10.0, 20.0] {
        let at = |off: f64| {
            let x = 8.0 - off / 2.0_f64.sqrt();
            let size = [60.0, 40.0, high];
            let hole = plain([x, x], 6.0, high);
            rated(Outside::Cornered { size, r: 8.0 }, &[hole])
        };
        one(&format!("0.60, {high} high"), &at(4.4), 0.6);
        none(&format!("1.10, {high} high"), &at(3.9));
    }
}

#[test]
fn an_edge_break_is_no_thin_wall() {
    // A D6 hole 1.20 or 1.50 from the side: a chamfer or a round takes the edge between the side and
    // the top off and leaves 0.20 to 0.70 of the top. The wall is the one below it.
    let size = [40.0, 30.0, 10.0];
    for (rim, web) in [
        (Rim::Chamfer(1.0), 1.5),
        (Rim::Chamfer(1.0), 1.2),
        (Rim::Chamfer(0.5), 1.2),
        (Rim::Round(1.0), 1.5),
        (Rim::Round(1.0), 1.2),
    ] {
        let at = |web: f64| {
            let hole = plain([3.0 + web, 15.0], 6.0, 10.0);
            plainly(Outside::Rimmed { size, rim }, &[hole])
        };
        none("break", &at(web));
    }
    // A thin wall below it is told, once.
    for rim in [Rim::Chamfer(0.3), Rim::Round(0.3)] {
        let hole = plain([3.6, 15.0], 6.0, 10.0);
        let a = plainly(Outside::Rimmed { size, rim }, &[hole]);
        one("0.60", &a, 0.6);
    }
}
