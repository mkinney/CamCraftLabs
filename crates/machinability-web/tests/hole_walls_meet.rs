//! A drilling square to a counterbored or a blind hole, that meets it or passes under its end
//! (MACH-HOLE-EDGE, CamCraftLabs#1618): the material between the drilling and a flat step or a floor is
//! a wall, also where the two holes meet, and it is told once. A floor that is no thin wall still
//! gives the note on the edge distance. Each wall is the `w` of its test: the way straight up from the
//! top of the drilling. Provenance: our own tests on our own parts.

#[allow(dead_code)]
mod holepart;
#[allow(dead_code)]
mod holerate;
#[allow(dead_code)]
mod stepgen;

use findings::Severity;
use holepart::{Bore, Crossed, Cut, End, Piece, crossed, sided, slot_by_a_step};
use holerate::{RULE, none, rated_text, thin};
use machinability::analysis::Analysis;

/// A block 60 x 40 x 30 with an upright hole in its middle, narrow up to z = 20 and wide above it, with
/// a step or a cone `cone` high between them. A level hole from the side x = 0 ends in the narrow
/// part, its top `w` under the step.
fn under_a_step([narrow, wide, level]: [f64; 3], w: f64, cone: f64) -> Crossed {
    let (n, r) = (narrow / 2.0, wide / 2.0);
    let wall = vec![[0.0, n], [20.0, n], [20.0 + cone, r], [30.0, r]];
    let end = End::Through;
    Crossed {
        size: [60.0, 40.0, 30.0],
        bar: None,
        at: [30.0, 20.0],
        bore: Bore { wall, end },
        from_top: true,
        r: level / 2.0,
        z: 20.0 - w - level / 2.0,
        off: 0.0,
        piece: Some(0),
        through: false,
    }
}

/// The same block with a blind D20 hole from the top to z = 15 and a D6 hole right through under it.
fn under_a_floor(w: f64) -> Crossed {
    let wall = vec![[15.0, 10.0], [30.0, 10.0]];
    let end = End::Flat;
    Crossed {
        bore: Bore { wall, end },
        r: 3.0,
        z: 12.0 - w,
        piece: None,
        ..under_a_step([8.0, 20.0, 6.0], w, 0.0)
    }
}

/// The notes on the edge distance: "centre 4.30 mm from the side (0.72 x D)" gives 4.30.
fn notes(a: &Analysis) -> Vec<f64> {
    let all = a.report.findings.iter();
    all.filter(|f| f.rule_id == RULE && f.severity == Severity::Note)
        .filter_map(|f| f.why.measured.as_deref()?.split(' ').nth(1)?.parse().ok())
        .collect()
}

fn rate(part: &Crossed) -> Analysis {
    rated_text(&crossed(part))
}

const HOLES: [[f64; 3]; 3] = [[8.0, 20.0, 6.0], [9.0, 15.0, 4.0], [6.6, 11.0, 4.0]];

#[test]
fn a_drilling_that_meets_a_counterbored_hole_under_its_step() {
    for holes in HOLES {
        for w in [0.3, 0.5, 0.9] {
            let a = rate(&under_a_step(holes, w, 0.0));
            assert_eq!(thin(&a), [w], "{holes:?}, {w}");
        }
        none("thick", &rate(&under_a_step(holes, 1.3, 0.0)));
    }
}

#[test]
fn a_drilling_right_through_a_counterbored_hole_under_its_step() {
    for holes in HOLES {
        for w in [0.3, 0.5, 0.9] {
            let part = Crossed {
                through: true,
                ..under_a_step(holes, w, 0.0)
            };
            let walls = thin(&rate(&part));
            assert_eq!(walls, [w], "{holes:?}, {w}");
        }
    }
}

#[test]
fn a_drilling_that_meets_a_hole_under_its_conical_step() {
    // The way straight up to the narrow end of the cone, where the wall is thinnest.
    for holes in HOLES {
        for w in [0.3, 0.5, 0.9] {
            let a = rate(&under_a_step(holes, w, 2.0));
            assert_eq!(thin(&a), [w], "{holes:?}, {w}");
        }
        none("thick", &rate(&under_a_step(holes, 1.3, 2.0)));
    }
}

#[test]
fn a_drilling_into_the_wide_part_has_no_wall_to_the_step_under_it() {
    // The step and the narrow part lie under the drilling, with the open of the hole over them.
    for w in [0.3, 0.9] {
        let part = Crossed {
            z: 20.0 + w + 2.0,
            piece: Some(2),
            ..under_a_step([9.0, 15.0, 4.0], w, 0.0)
        };
        none(&format!("{w}"), &rate(&part));
    }
}

#[test]
fn a_floor_or_a_step_keeps_the_note_on_the_edge_distance() {
    for w in [1.3, 2.0, 4.0] {
        // D6: the axis is `w` + 3 from the flat face over it, and 1.5 x D is 9.
        let floor = rate(&under_a_floor(w));
        assert!(notes(&floor).contains(&(w + 3.0)), "floor {w}");
        let step = rate(&under_a_step([8.0, 20.0, 6.0], w, 0.0));
        assert!(notes(&step).contains(&(w + 3.0)), "step {w}");
    }
}

#[test]
fn the_note_to_another_side_stays_beside_a_thin_wall() {
    // The side of a block 24 high is at x = 10 up to z = 6 and at x = 7.2 above that. A hole at
    // x = 12.3, D3 up to z = 10 and D5.5 above: 0.80 from the D3 to the lower part, and the axis is
    // 5.10 from the upper part, where 1.5 x D is 8.25.
    let line = [[10.0, 6.0], [7.2, 6.0], [7.2, 24.0]].map(Piece::Line);
    let wall = vec![[0.0, 1.5], [10.0, 1.5], [10.0, 2.75], [24.0, 2.75]];
    let end = End::Through;
    let hole = Cut::Bore {
        at: [12.3, 20.0],
        bore: Bore { wall, end },
        from_top: true,
    };
    let a = rated_text(&sided([50.0, 40.0, 24.0], 10.0, &line, &[hole]));
    assert_eq!(thin(&a), [0.8]);
    assert_eq!(notes(&a), [5.1]);
}

#[test]
fn a_thin_floor_over_a_drilling_is_told_once() {
    for w in [0.3, 0.9] {
        assert_eq!(thin(&rate(&under_a_floor(w))), [w]);
    }
}

/// A D60 bar 30 high with that upright hole in its end.
fn in_a_bar(part: Crossed) -> Crossed {
    Crossed {
        bar: Some(30.0),
        at: [0.0; 2],
        ..part
    }
}

#[test]
fn the_note_in_a_round_bar() {
    for w in [1.3, 2.0, 4.0] {
        let floor = rate(&in_a_bar(under_a_floor(w)));
        assert!(notes(&floor).contains(&(w + 3.0)), "floor {w}");
        none("floor", &floor);
    }
}

#[test]
fn the_wall_in_a_round_bar() {
    for w in [0.3, 0.5, 0.9] {
        let floor = rate(&in_a_bar(under_a_floor(w)));
        assert_eq!(thin(&floor), [w], "floor {w}");
        for cone in [0.0, 2.0] {
            let step = rate(&in_a_bar(under_a_step([8.0, 20.0, 6.0], w, cone)));
            assert_eq!(thin(&step), [w], "step {w}, cone {cone}");
        }
    }
}

#[test]
fn a_wall_is_told_beside_a_thinner_one_of_the_other_hole() {
    // A blind D20 hole 0.30 from the skin of a bar, and 0.60 under it a cross hole: the finding of the
    // D20 hole names the skin, and the other wall needs a finding of its own. (A wide cross hole in a
    // thin bar is a round cut for the check, a narrow one in a thick bar a hole.)
    for (bar, r) in [(30.0, 3.0), (14.0, 6.0)] {
        let part = Crossed {
            bar: Some(bar),
            at: [0.0, bar - 10.3],
            r,
            z: 15.0 - 0.6 - r,
            ..under_a_floor(0.6)
        };
        let mut walls = thin(&rate(&part));
        walls.sort_by(f64::total_cmp);
        assert_eq!(walls, [0.3, 0.6], "bar R{bar}");
    }
}

#[test]
fn the_end_of_a_slot_is_told_when_its_flat_wall_is_not() {
    // A slot R5, 30 long between its middles, 0.50 from a side. When the side ends 6 mm after the
    // start of its flat wall, most of that wall is thick, and MACH-THIN-WALL, which takes the middle
    // value over a face, says nothing.
    for (near, told) in [(26.0, false), (65.0, true)] {
        let a = rated_text(&slot_by_a_step(near, 0.5));
        let mut all = a.report.findings.iter();
        assert_eq!(all.any(|f| f.rule_id == "MACH-THIN-WALL"), told, "{near}");
        let want: &[f64] = if told { &[] } else { &[0.5] };
        assert_eq!(thin(&a), want, "{near}");
    }
}
