//! Provenance: our own regression for CamCraftLabs#1365: the thick base of a channel is no foot ring, and
//! keeps the MOLD-WALL-VAR that version 0.3.9 gave. The channels are those of the issue and of the
//! comparison in CamCraftLabs#1376, as the plugin reads them, straight and turned by 30 degrees with
//! their pull. The foot rings of trays, which go round closed on themselves, still give none.

mod flat_step;

use flat_step::{Loops, prism, solid_step, tray};
use mold::Settings;

/// The ranges of MOLD-WALL-VAR on the solid turned by `turn` degrees about y with its pull.
fn ranges(faces: &[Loops], turn: f64, pull: &str, spacing: f64) -> Vec<String> {
    let half = std::f64::consts::FRAC_1_SQRT_2;
    let p = match pull {
        "z" => [0.0, 0.0, 1.0],
        "-z" => [0.0, 0.0, -1.0],
        "x" => [1.0, 0.0, 0.0],
        "45" => [half, 0.0, half],
        _ => panic!("no pull {pull}"),
    };
    let (sin, cos) = turn.to_radians().sin_cos();
    let s = Settings {
        material: "pp".into(),
        spacing,
        pull: [p[0] * cos + p[2] * sin, p[1], p[2] * cos - p[0] * sin],
        ..Settings::default()
    };
    let step = solid_step(faces, turn);
    let c = moldability_plugin::check(&step, &s, &["Part".to_string()], &[]).expect("plugin");
    let found = c.check.report.findings.iter();
    found
        .filter(|f| f.rule_id == "MOLD-WALL-VAR")
        .map(|f| f.why.measured.clone().unwrap_or_default())
        .collect()
}

const PULLS: [&str; 4] = ["z", "-z", "x", "45"];

/// One finding with `range` at each pull, straight and turned, at each of `spacings`.
fn assert_found(what: &str, faces: &[Loops], range: &str, spacings: &[f64]) {
    for pull in PULLS {
        for turn in [0.0, 30.0] {
            for &spacing in spacings {
                let found = ranges(faces, turn, pull, spacing);
                assert!(
                    found.len() == 1 && found[0].contains(range),
                    "{what}, pull {pull} turned {turn} at {spacing}: {found:?}"
                );
            }
        }
    }
}

/// A channel 8 mm wide with walls of 2 mm on a base of 4 mm; `slot` is the underside between the feet.
fn slotted(slot: &[[f64; 2]], tall: f64) -> Vec<[f64; 2]> {
    let mut o = vec![[-4.0, 0.0]];
    o.extend(slot);
    o.extend([
        [4.0, 0.0],
        [4.0, tall],
        [2.0, tall],
        [2.0, 4.0],
        [-2.0, 4.0],
        [-2.0, tall],
        [-4.0, tall],
    ]);
    o
}

/// Point 1 of the issue and the `slotbase` channels: a slot 2 mm deep along the underside of the base.
#[test]
fn a_channel_with_a_slot_along_its_base_keeps_its_finding() {
    for (wide, range) in [(1.0, "2.00 to 3.50 mm"), (2.0, "2.00 to 3.00 mm")] {
        for tall in [12.0, 25.0] {
            let s = wide / 2.0;
            let slot = [[-s, 0.0], [-s, 2.0], [s, 2.0], [s, 0.0]];
            let part = prism(&slotted(&slot, tall), 40.0);
            assert_found(
                &format!("slot {wide}, {tall} tall"),
                &part,
                range,
                &[1.0, 2.0],
            );
        }
    }
}

/// Nor does a slot that ends before the ends of the channel make a foot ring: the recess is closed all
/// round, but the room over the floor is open at the ends of the channel.
#[test]
fn a_channel_with_a_closed_slot_in_its_base_keeps_its_finding() {
    let mut part = prism(&slotted(&[], 25.0), 40.0);
    let at = |z: f64| {
        [
            [-0.5, 3.0, z],
            [0.5, 3.0, z],
            [0.5, 37.0, z],
            [-0.5, 37.0, z],
        ]
    };
    let (low, high) = (at(0.0), at(2.0));
    // The first face is the underside.
    part[0].push(low.to_vec());
    for k in 0..4 {
        let n = (k + 1) % 4;
        part.push(vec![vec![low[n], low[k], high[k], high[n]]]);
    }
    part.push(vec![high.iter().rev().copied().collect()]);
    // At 2 mm version 0.3.9 has no finding on the straight part.
    assert_found("closed slot", &part, "2.00 to 3.50 mm", &[1.0]);
}

/// A channel with side flanges as thick as its walls, `up` above the underside of its base.
struct Channel {
    wall: f64,
    slot: f64,
    floor: f64,
    up: f64,
    flange: f64,
    tall: f64,
    long: f64,
}

impl Channel {
    fn faces(&self) -> Vec<Loops> {
        let (i, o) = (self.slot / 2.0, self.slot / 2.0 + self.wall);
        let (far, up) = (o + self.flange, self.up);
        let mut p = if up > 0.0 {
            vec![[-o, 0.0], [o, 0.0], [o, up]]
        } else {
            vec![[-far, 0.0]]
        };
        p.extend([
            [far, up],
            [far, up + self.wall],
            [o, up + self.wall],
            [o, self.tall],
            [i, self.tall],
            [i, self.floor],
            [-i, self.floor],
            [-i, self.tall],
            [-o, self.tall],
            [-o, up + self.wall],
            [-far, up + self.wall],
        ]);
        if up > 0.0 {
            p.extend([[-far, up], [-o, up]]);
        }
        prism(&p, self.long)
    }
}

/// Point 2 of the issue and the `channel` and `nchan` channels. The rule needs enough samples on the
/// narrow floor, so not each pull and spacing has a finding: these are the runs of each part that the
/// earlier rule finds. Each part but the one with the 2.4 mm slot lost two or more of them.
#[test]
fn a_narrow_channel_with_side_flanges_keeps_its_finding() {
    let all = |[wall, slot, floor]: [f64; 3], [up, flange, tall, long]: [f64; 4]| Channel {
        wall,
        slot,
        floor,
        up,
        flange,
        tall,
        long,
    };
    let runs: [(Channel, &str, &[&str]); 9] = [
        (
            all([1.5, 3.0, 2.25], [0.0, 10.0, 25.0, 40.0]),
            "1.50 to 2.25 mm",
            &["x 0@1", "45 0@1", "x 30@2", "45 30@2"],
        ),
        (
            all([1.5, 3.0, 2.625], [0.0, 5.0, 25.0, 20.0]),
            "1.50 to 2.6",
            &["0@1", "0@2", "30@1"],
        ),
        (
            all([2.0, 2.4, 2.7], [0.0, 5.0, 25.0, 30.0]),
            "2.00 to 2.70 mm",
            &["0@1", "x 30@2", "45 30@2"],
        ),
        (
            all([2.0, 3.0, 2.7], [0.0, 5.0, 25.0, 30.0]),
            "2.00 to 2.70 mm",
            &["0@1", "30@1", "30@2"],
        ),
        (
            all([2.0, 3.0, 3.0], [0.0, 6.0, 25.0, 30.0]),
            "2.00 to 3.00 mm",
            &["0@1", "30@1", "x 30@2", "45 30@2"],
        ),
        (
            all([2.0, 3.0, 3.5], [0.0, 5.0, 25.0, 20.0]),
            "2.00 to 3.50 mm",
            &["0@1", "30@1"],
        ),
        (
            all([2.0, 2.0, 3.0], [0.0, 10.0, 12.0, 20.0]),
            "2.00 to 3.00 mm",
            &["45 0@1", "0@2", "x 30@2", "45 30@2"],
        ),
        (
            all([1.5, 3.0, 2.25], [0.5, 10.0, 25.0, 60.0]),
            "1.50 to 2.25 mm",
            &["0@1", "30@1", "30@2"],
        ),
        (
            all([1.5, 3.0, 2.625], [0.5, 5.0, 25.0, 20.0]),
            "1.50 to 2.6",
            &["0@1", "x 0@2", "45 0@2", "x 30@1", "45 30@1", "30@2"],
        ),
    ];
    for (channel, range, found_at) in &runs {
        let faces = channel.faces();
        for run in *found_at {
            // "pull turn@spacing", or "turn@spacing" for each pull.
            let (pulls, rest) = match run.split_once(' ') {
                Some((pull, rest)) => (vec![pull], rest),
                None => (PULLS.to_vec(), *run),
            };
            let (turn, spacing) = rest.split_once('@').expect("turn@spacing");
            let (turn, spacing) = (turn.parse().expect("turn"), spacing.parse().expect("mm"));
            for pull in pulls {
                let found = ranges(&faces, turn, pull, spacing);
                assert!(
                    found.len() == 1 && found[0].contains(range),
                    "wall {}, slot {}, floor {}, flanges {} up, pull {pull} {run}: {found:?}",
                    channel.wall,
                    channel.slot,
                    channel.floor,
                    channel.up
                );
            }
        }
    }
}

/// The foot ring of an even tray goes round its floor, with straight sides and corners: no finding.
/// Wall, ring width as a share of it, and height of the side.
#[test]
fn the_foot_ring_of_an_even_tray_gives_no_finding() {
    for (wall, k, tall) in [
        (1.5, 2.0, 3.75),
        (1.5, 2.0, 6.0),
        (2.0, 2.0, 5.0),
        (2.0, 2.0, 8.0),
        (1.5, 2.0, 12.0),
        (2.0, 1.5, 10.0),
        (2.5, 1.6, 15.0),
    ] {
        let inner = 15.0 - k * wall;
        let high = 0.4 * k * wall;
        let outline = [
            [inner, 0.0],
            [inner, -high],
            [15.0, -high],
            [15.0, wall + tall],
            [15.0 - wall, wall + tall],
            [15.0 - wall, wall],
        ];
        let part = tray(&outline, 10.0, 25.0);
        for pull in PULLS {
            for turn in [0.0, 30.0] {
                for spacing in [1.0, 2.0] {
                    let found = ranges(&part, turn, pull, spacing);
                    assert!(
                        found.is_empty(),
                        "wall {wall}, ring {k}x, {tall} tall, pull {pull} turned {turn} at {spacing}: {found:?}"
                    );
                }
            }
        }
    }
}
