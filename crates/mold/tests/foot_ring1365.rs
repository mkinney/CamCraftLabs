//! Provenance: our own regression for the reviews of CamCraftLabs#1381 (for CamCraftLabs#1365): the foot
//! ring of an even cup, basket or box gives no MOLD-WALL-VAR when its tip is round, when its wall has
//! openings that leave it closed at some height, or when the ring has notches; the thick base of a channel
//! that is closed at one end keeps its finding.

#[path = "support/cells.rs"]
mod cells;
mod turned_parts;

use cells::Grid;
use machinability::brep::Brep;
use mold::Settings;
use turned_parts::turned;

/// The ranges of MOLD-WALL-VAR on `part`, upright and at 45 degrees, at 1 and 2 mm.
fn ranges(part: &Brep) -> Vec<(String, Vec<String>)> {
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let mut out = Vec::new();
    for (pull, name) in [([0.0, 0.0, 1.0], "upright"), ([half, 0.0, half], "at 45")] {
        for spacing in [1.0, 2.0] {
            let s = Settings {
                material: "pp".into(),
                spacing,
                pull,
                ..Settings::default()
            };
            let c = mold::check("part", part, &s).expect("check");
            let found = (c.report.findings.iter())
                .filter(|f| f.rule_id == "MOLD-WALL-VAR")
                .map(|f| f.why.measured.clone().unwrap_or_default())
                .collect();
            out.push((format!("{name}, {spacing} mm"), found));
        }
    }
    out
}

fn assert_none(what: &str, part: &Brep) {
    for (run, found) in ranges(part) {
        assert!(found.is_empty(), "{what}, {run}: {found:?}");
    }
}

/// An even cup or box on a foot ring; `tall` is the height of the wall over the floor.
#[derive(Clone, Copy)]
struct Even {
    wall: f64,
    ring: f64,
    high: f64,
    tall: f64,
}

/// A cup of radius 20 with `count` openings `wide` degrees wide between the heights `from` over the floor,
/// and `notches` of 15 degrees in its ring.
fn cup(e: Even, (count, wide, from): (usize, f64, [f64; 2]), notches: usize) -> Brep {
    let mut angles: Vec<f64> = (0..=72).map(|k| f64::from(k) * 5.0).collect();
    let starts = |n: usize| (0..n).map(move |k| k as f64 * 360.0 / n as f64);
    angles.extend(starts(count).flat_map(|a| [a, a + wide]));
    angles.extend(starts(notches).flat_map(|a| [a, a + 15.0]));
    let cut = |a: f64, n: usize, w: f64| starts(n).any(|s| a > s && a < s + w);
    let radii = vec![6.0, 20.0 - e.ring, 20.0 - e.wall, 20.0];
    let floor = e.wall;
    let heights = vec![
        -e.high,
        0.0,
        floor,
        floor + from[0],
        floor + from[1],
        floor + e.tall,
    ];
    Grid::new([radii, angles, heights], true).solid(|[r, a, z]| {
        if z < 0.0 {
            r > 20.0 - e.ring && !cut(a, notches, 15.0)
        } else {
            let open = z > floor + from[0] && z < floor + from[1] && cut(a, count, wide);
            z < floor || (r > 20.0 - e.wall && !open)
        }
    })
}

/// A box of 24 by 50 mm with five vent slots, 1.5 mm wide, in each long side between the heights `from`
/// over the floor.
fn vented_box(e: Even, from: [f64; 2]) -> Brep {
    let (a, b) = (12.0, 25.0);
    let slots = [-6.0, -3.0, 0.0, 3.0, 6.0];
    let across = |h: f64| {
        let half = [h - e.ring, h - e.wall, h];
        half.into_iter().flat_map(|x| [-x, x]).collect::<Vec<_>>()
    };
    let mut ys = across(b);
    ys.extend(slots.iter().flat_map(|s| [s - 0.75, s + 0.75]));
    let floor = e.wall;
    let zs = vec![
        -e.high,
        0.0,
        floor,
        floor + from[0],
        floor + from[1],
        floor + e.tall,
    ];
    Grid::new([across(a), ys, zs], false).solid(|[x, y, z]| {
        let (dx, dy) = (a - x.abs(), b - y.abs());
        if z < 0.0 {
            return dx.min(dy) < e.ring;
        }
        let vent = z > floor + from[0]
            && z < floor + from[1]
            && slots.iter().any(|s| (y - s).abs() < 0.75);
        z < floor || dy < e.wall || (dx < e.wall && !vent)
    })
}

/// The mesh triangle under a measure can lean on a round tip: the way up is that of the floor.
#[test]
fn a_rounded_tip_is_still_a_foot_ring() {
    // Radius 20, 15 mm tall, wall and floor 1.5 mm, the ring 2.25 mm wide and 0.7 of that high.
    let (wide, high) = (2.25, 1.575);
    let half = wide / 2.0;
    for pieces in [5, 8] {
        let mut outline = vec![[6.0, 0.0], [20.0 - wide, 0.0]];
        for k in 0..=pieces {
            let a = std::f64::consts::PI * (1.0 + f64::from(k) / f64::from(pieces));
            outline.push([20.0 - half + half * a.cos(), half - high + half * a.sin()]);
        }
        outline.extend([[20.0, 15.0], [18.5, 15.0], [18.5, 1.5], [6.0, 1.5]]);
        assert_none(&format!("{pieces} pieces"), &turned(&outline, 64));
    }
}

/// The floor can lean too, where the tip is flat: the cup is closed square to the tip.
#[test]
fn a_ring_under_a_sloped_floor_is_still_a_foot_ring() {
    for slope in [-0.05, 0.05] {
        let at = |r: f64| (20.0 - r) * slope;
        let outline = [
            [6.0, at(6.0)],
            [17.0, at(17.0)],
            [17.0, -1.2],
            [20.0, -1.2],
            [20.0, 11.5],
            [18.5, 11.5],
            [18.5, 1.5 + at(18.5)],
            [6.0, 1.5 + at(6.0)],
        ];
        assert_none(&format!("slope {slope}"), &turned(&outline, 64));
    }
}

#[test]
fn openings_in_the_wall_do_not_make_the_foot_ring_a_wall() {
    let e = Even {
        wall: 2.0,
        ring: 4.0,
        high: 1.6,
        tall: 10.0,
    };
    for wide in [30.0, 60.0] {
        let part = cup(e, (1, wide, [1.0, 4.0]), 0);
        assert_none(&format!("an opening of {wide} degrees"), &part);
    }
    assert_none("12 slots", &cup(e, (12, 15.0, [0.0, 4.0]), 0));
    // Closed only 1 mm over the floor and 1 mm under the rim.
    let tall = Even { tall: 20.0, ..e };
    assert_none("tall slots", &cup(tall, (12, 15.0, [1.0, 19.0]), 0));
    assert_none("vented box", &vented_box(e, [2.0, 6.0]));
}

#[test]
fn notches_in_the_ring_do_not_make_it_a_wall() {
    let e = Even {
        wall: 1.5,
        ring: 3.0,
        high: 1.2,
        tall: 13.5,
    };
    for notches in [1, 4] {
        let part = cup(e, (0, 0.0, [1.0, 2.0]), notches);
        assert_none(&format!("{notches} notches"), &part);
    }
}

/// A channel 8 mm wide with walls of 2 mm on a base of 4 mm with a slot 1 mm wide and 2 mm deep along its
/// underside. A wall closes one of its ends, but the other is open at every height.
#[test]
fn a_channel_closed_at_one_end_keeps_its_finding() {
    let xs = vec![-4.0, -2.0, -0.5, 0.5, 2.0, 4.0];
    let grid = Grid::new([xs, vec![0.0, 2.0, 40.0], vec![0.0, 2.0, 4.0, 16.0]], false);
    let part = grid.solid(|[x, y, z]| {
        if z < 2.0 {
            x.abs() > 0.5
        } else {
            z < 4.0 || x.abs() > 2.0 || y < 2.0
        }
    });
    // Upright at 2 mm version 0.3.9 has no finding either.
    let runs = ranges(&part).into_iter();
    for (run, found) in runs.filter(|r| r.0 != "upright, 2 mm") {
        assert!(
            found.len() == 1 && found[0].contains("2.00 to 3.50 mm"),
            "{run}: {found:?}"
        );
    }
}
