//! Rounds of many turned parts beside a truth that is worked out by another method and shares no
//! code with the check (`round_truth`, CamCraftLabs#1638).

mod round_parts;
mod round_truth;
#[allow(dead_code)] // the other test files use the rest
mod stepgen;
#[allow(dead_code)] // the part of one solid is for the other test files
#[path = "../../moldability-web/tests/turned/mod.rs"]
mod turned;

use round_parts::{
    Part, capped_post, check, known, lipped_bore, ring_dovetail, ring_slot, settings,
};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Two rounds of a groove start straight under its other edge, at the same radius to the last digit:
/// on the coarse mesh 3 % of them lie under that edge, with one direction and with six.
const UNDER_THE_EDGE: usize = 4;

fn parts() -> Vec<Part> {
    let mut out = Vec::new();
    for lip in [0.05, 0.5, 3.0] {
        for over in [0.05, 0.4, 2.0] {
            for foot in [0.1, 0.3, 1.0] {
                for top in [0.0, 0.3, 1.5] {
                    if top < lip {
                        out.push(ring_slot(20.0, lip, over, foot, top));
                        out.push(lipped_bore(15.0, lip, over, foot, top));
                    }
                }
                // Other widths give other steps to the meshes of the faces that meet.
                out.push(ring_slot(12.0, lip, over + 1.0, foot, 0.0));
                out.push(ring_slot(25.0, lip, over + 1.0, foot, 0.0));
                out.push(lipped_bore(16.0, lip, over, foot, 0.0));
            }
        }
    }
    for foot in [0.2, 0.5, 1.0] {
        for over in [0.3, 1.0, 4.0] {
            for top in [0.0, 1.0] {
                out.push(ring_dovetail(over, foot, top));
            }
        }
    }
    for (gap, thick, top) in [
        (0.0, 5.0, 0.0),
        (0.0, 5.0, 4.0),
        (0.0, 0.05, 0.0),
        (0.0, 0.5, 0.4),
        (0.05, 2.0, 1.5),
        (1.0, 3.0, 2.0),
    ] {
        for r in [0.5, 1.5, 3.175, 6.35] {
            out.push(capped_post(30.0, r, gap, thick, top));
        }
    }
    // Open ones: nothing hangs over them.
    for bore in [4.0, 10.0, 20.0, 60.0] {
        for (foot, top) in [(0.3, 0.3), (1.0, 3.175), (1.9, 6.0), (1.9, 0.0), (0.5, 7.4)] {
            out.push(lipped_bore(bore, 0.0, 0.0, foot, top));
        }
    }
    for r in [12.0, 20.0, 45.0] {
        for (foot, top) in [
            (0.3, 0.3),
            (1.0, 3.175),
            (5.0, 4.99),
            (3.0, 7.0),
            (8.0, 1.0),
        ] {
            out.push(stepped_post(r, foot, top));
        }
    }
    out.extend(grooves());
    // A round whose torus cuts through itself is not read at all (CamCraftLabs#1656).
    out.retain(|part| {
        let rounds = known(part).1;
        (rounds.iter()).all(|r| r.arc.middle[0] > r.arc.radius.abs() + 0.01)
    });
    out
}

/// A flange of radius `r + 15` with a post of radius `r` on it, 10 mm high: its foot is rounded by
/// `foot` and its top edge by `top`, so that with 10 mm in all the two rounds touch.
fn stepped_post(r: f64, foot: f64, top: f64) -> Part {
    Part {
        name: format!("stepped post R{r}, foot R{foot}, top R{top}"),
        solids: vec![vec![
            ([0.0, 0.0], 0.0),
            ([r + 15.0, 0.0], 0.0),
            ([r + 15.0, 5.0], 1.0),
            ([r, 5.0], foot),
            ([r, 15.0], top),
            ([0.0, 15.0], 0.0),
        ]],
    }
}

/// Discs with a groove round them, one side of it standing `back` mm in from the other.
fn grooves() -> Vec<Part> {
    let mut out = Vec::new();
    for back in [0.0, 0.05, 0.5, 3.0] {
        for (foot, edge) in [(0.2, 0.5), (0.9, 1.0), (1.8, 2.0)] {
            for deep in [5.0, 10.0] {
                let (big, high) = (30.0, 30.0 - back);
                out.push(Part {
                    name: format!("groove {deep} deep, back {back}, foot R{foot}, edges R{edge}"),
                    solids: vec![vec![
                        ([0.0, 0.0], 0.0),
                        ([big, 0.0], 0.0),
                        ([big, 6.0], edge),
                        ([big - deep, 6.0], foot),
                        ([big - deep, 10.0], foot),
                        ([high, 10.0], edge),
                        ([high, 16.0], edge),
                        ([0.0, 16.0], 0.0),
                    ]],
                });
            }
        }
    }
    out
}

#[derive(Default)]
struct Sum {
    open: usize,
    half: usize,
    hidden: usize,
    /// A hidden round of which the check reaches more than 2 %, from the top or from any side.
    hidden_reached: usize,
    false_undercuts: usize,
    false_setups: usize,
    worst_hidden: f64,
    /// How far the reach of a half hidden round is off from the top.
    worst_half: f64,
    bad: Vec<String>,
}

/// The part `part` on both meshes, from the top and from six sides.
fn sweep(part: &Part, sum: &mut Sum) {
    let (truth, rounds) = known(part);
    let hidden = |r: &round_parts::Known| r.facing > 0.02 && r.seen < 1e-9;
    for r in rounds.iter().filter(|r| r.facing > 0.02) {
        match r.seen {
            _ if hidden(r) => sum.hidden += 1,
            s if s > r.facing - 1e-3 => sum.open += 1,
            _ => sum.half += 1,
        }
    }
    for mesh in [0.1, 0.01] {
        for directions in ["top", "6"] {
            let got = check(part, &truth, &rounds, mesh, &settings(directions));
            let at = format!("{}, mesh {mesh}, {directions}", part.name);
            if got.setups > got.real_setups {
                sum.false_setups += 1;
                let line = format!("setups {at}: {} for {}", got.setups, got.real_setups);
                sum.bad.push(line);
            }
            for (r, told) in rounds.iter().zip(&got.told) {
                if hidden(r) {
                    sum.worst_hidden = sum.worst_hidden.max(told.wrong);
                }
                if directions == "top" && !hidden(r) && r.seen < r.facing - 1e-3 {
                    sum.worst_half = sum.worst_half.max((told.reached - r.seen).abs());
                }
                let through = hidden(r) && told.wrong > 0.02;
                let undercut = r.seen > 0.999 && told.reached < 0.98;
                sum.hidden_reached += usize::from(through);
                sum.false_undercuts += usize::from(undercut);
                if through || undercut {
                    sum.bad.push(format!(
                        "round {at}: R{:.3}, seen {:.3}, reached {:.3}, wrongly {:.3}, missed {:.3}",
                        r.arc.radius, r.seen, told.reached, told.wrong, told.missed
                    ));
                }
            }
        }
    }
}

#[test]
fn what_the_check_says_of_rounds_is_what_a_tool_sees() {
    let parts = parts();
    let next = AtomicUsize::new(0);
    let work = || {
        let mut sum = Sum::default();
        while let Some(part) = parts.get(next.fetch_add(1, Ordering::Relaxed)) {
            sweep(part, &mut sum);
        }
        sum
    };
    let sums: Vec<Sum> = std::thread::scope(|scope| {
        let all: Vec<_> = (0..4).map(|_| scope.spawn(work)).collect();
        all.into_iter().map(|t| t.join().expect("sweep")).collect()
    });
    let count = |of: fn(&Sum) -> usize| sums.iter().map(of).sum::<usize>();
    let (open, half, hidden) = (count(|s| s.open), count(|s| s.half), count(|s| s.hidden));
    let bad = [
        count(|s| s.hidden_reached),
        count(|s| s.false_setups),
        count(|s| s.false_undercuts),
    ];
    let worst = |of: fn(&Sum) -> f64| sums.iter().map(of).fold(0.0, f64::max);
    let (most, half_off) = (worst(|s| s.worst_hidden), worst(|s| s.worst_half));
    for line in sums.iter().flat_map(|s| &s.bad) {
        println!("{line}");
    }
    println!(
        "{} parts: {open} open rounds, {half} half hidden, {hidden} hidden; hidden called reached, \
         false setups, false undercuts: {bad:?}; the most of a hidden one {most:.4}, \
         a half hidden one is off by {half_off:.3}",
        parts.len()
    );
    assert!(open + half + hidden >= 300 && open.min(half).min(hidden) >= 50);
    assert_eq!(bad[..2], [0, 0]);
    assert!(bad[2] <= UNDER_THE_EDGE);
    assert!(half_off < 0.25);
}
