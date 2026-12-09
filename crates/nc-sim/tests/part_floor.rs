//! Part B of the 770MX set (`lane/nc-sim-machine/11-part-b-round-pocket.nc`,
//! CamCraftLabs#172) cuts its whole pocket floor to the depth its header claims: a
//! flat end mill swept along the simulated path, sampled on a grid. Our own check.

mod common;

use nc_sim::{Move, MoveKind, simulate};

const FILE: &str = "11-part-b-round-pocket.nc";
/// Tool T31 in the program header: a 0.25 in flat end mill.
const TOOL_R: f64 = 0.125;
/// Header: pocket 0.8 in across, 0.100 in deep, centred on the 1.5 in stock.
const CENTRE: [f64; 2] = [0.75, 0.75];
const POCKET_R: f64 = 0.4;
const DEPTH: f64 = -0.1;
const STEP: f64 = 0.002;

/// Points along each cutting move (not the G53 retract), in work coordinates.
fn path_points(moves: &[Move], skip_line: usize) -> Vec<[f64; 3]> {
    let mut pts = Vec::new();
    let mut prev: Option<[f64; 3]> = None;
    for m in moves {
        let end = [m.end[0], m.end[1], m.end[2]];
        if m.line == skip_line {
            prev = None;
            continue;
        }
        let Some(p) = prev else {
            prev = Some(end);
            continue;
        };
        if m.kind == MoveKind::Arc {
            let (c, ccw) = m.arc.expect("arc centre");
            let r = (p[0] - c[0]).hypot(p[1] - c[1]);
            let a0 = (p[1] - c[1]).atan2(p[0] - c[0]);
            let a1 = (end[1] - c[1]).atan2(end[0] - c[0]);
            let tau = std::f64::consts::TAU;
            let mut sweep = if ccw { a1 - a0 } else { a0 - a1 };
            sweep = sweep.rem_euclid(tau);
            if sweep < 1e-9 {
                sweep = tau; // same start and end: a full circle
            }
            let n = ((r * sweep / STEP).ceil() as usize).max(1);
            for i in 0..=n {
                let t = i as f64 / n as f64;
                let a = if ccw { a0 + sweep * t } else { a0 - sweep * t };
                let z = p[2] + (end[2] - p[2]) * t;
                pts.push([c[0] + r * a.cos(), c[1] + r * a.sin(), z]);
            }
        } else {
            let len = ((end[0] - p[0]).powi(2) + (end[1] - p[1]).powi(2) + (end[2] - p[2]).powi(2))
                .sqrt();
            let n = ((len / STEP).ceil() as usize).max(1);
            for i in 0..=n {
                let t = i as f64 / n as f64;
                pts.push([0, 1, 2].map(|k| p[k] + (end[k] - p[k]) * t));
            }
        }
        prev = Some(end);
    }
    pts
}

/// Lowest tool tip over the point (x, y), or 0 (the stock top) if never under the tool.
fn floor_at(pts: &[[f64; 3]], x: f64, y: f64) -> f64 {
    pts.iter()
        .filter(|p| (p[0] - x).hypot(p[1] - y) <= TOOL_R)
        .map(|p| p[2])
        .fold(0.0, f64::min)
}

#[test]
fn part_b_cuts_the_whole_pocket_floor_to_full_depth_and_no_deeper() {
    let dir =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../lane/nc-sim-machine");
    let text = std::fs::read_to_string(dir.join(FILE)).expect("program file");
    let retract = text
        .lines()
        .position(|l| l.trim() == "G53 G0 Z0")
        .expect("retract line")
        + 1;
    let (rules, machine) = common::rules_and_machine();
    let run = simulate(&text, &rules, &machine);
    let pts = path_points(&run.moves, retract);
    assert!(
        pts.iter().all(|p| p[2] >= DEPTH - 1e-9),
        "nothing below the floor"
    );
    let mut high = (DEPTH, 0.0, 0.0);
    let n = 80;
    for i in 0..=n {
        for j in 0..=n {
            let dx = -POCKET_R + 2.0 * POCKET_R * i as f64 / n as f64;
            let dy = -POCKET_R + 2.0 * POCKET_R * j as f64 / n as f64;
            // The floor inside the wall, less a margin for the grid and the sampling.
            if dx.hypot(dy) > POCKET_R - 0.01 {
                continue;
            }
            let z = floor_at(&pts, CENTRE[0] + dx, CENTRE[1] + dy);
            if z > high.0 {
                high = (z, dx, dy);
            }
        }
    }
    assert!(
        high.0 <= DEPTH + 1e-6,
        "floor at Z{:.4} at {:+.3}, {:+.3} from the pocket centre, not Z{DEPTH}",
        high.0,
        high.1,
        high.2
    );
    // The wall: nothing cut outside the pocket radius.
    for p in pts.iter().filter(|p| p[2] < 0.0) {
        let r = (p[0] - CENTRE[0]).hypot(p[1] - CENTRE[1]) + TOOL_R;
        assert!(r <= POCKET_R + 1e-6, "cut reaches r = {r:.4}");
    }
}
