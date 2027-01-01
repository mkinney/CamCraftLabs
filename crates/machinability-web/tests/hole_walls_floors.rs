//! Small holes that open on the floor or on a step of a wider hole (MACH-HOLE-EDGE,
//! CamCraftLabs#1618). The way along that floor from the small hole to the wall of the wide one is no
//! wall, however short it is: over it is the open of the wide hole, under it the part is solid. Beside
//! each such part one with a real thin wall at the same small hole, which stays told. Each part is
//! rated as it is, turned with its round walls in halves, and both in a mirror.
//! Provenance: our own tests on our own parts.

#[allow(dead_code)]
mod holepart;
#[allow(dead_code)]
mod holerate;
#[allow(dead_code)]
mod stepgen;

use holepart::{Bore, Crossed, Cut, End, Floored, Piece, Small, crossed, floored, slotted};
use holerate::{four_ways, plain_text, thin};

const HIGH: f64 = 30.0;
/// The floor of the wide hole.
const FLOOR: f64 = 14.0;
/// The ways along the floor of the triage, and two over the limit.
const GAPS: [f64; 6] = [0.2, 0.4, 0.75, 0.95, 1.3, 2.5];
/// Real walls under the limit.
const WALLS: [f64; 3] = [0.3, 0.5, 0.9];
/// A wide hole and a small one.
const PAIRS: [[f64; 2]; 5] = [
    [12.0, 3.0],
    [20.0, 4.0],
    [25.0, 6.0],
    [16.0, 2.0],
    [24.0, 4.0],
];

fn bore(wall: &[[f64; 2]], end: End) -> Bore {
    let wall = wall.to_vec();
    Bore { wall, end }
}

/// A plain small hole D`d` from the floor to the bottom, its middle `off` from that of the wide one.
fn small(off: [f64; 2], d: f64) -> Small {
    Small {
        at: [30.0 + off[0], 25.0 + off[1]],
        step: None,
        bore: bore(&[[0.0, d / 2.0], [FLOOR, d / 2.0]], End::Through),
        round: 0.0,
    }
}

/// A block 60 x 50 x 30 with a flat blind hole D`wide` in its middle, and small holes in its floor.
fn block(wide: f64, small: Vec<Small>) -> Floored {
    Floored {
        size: [60.0, 50.0, HIGH],
        side: (0.0, vec![Piece::Line([0.0, HIGH])]),
        at: [30.0, 25.0],
        wide: bore(&[[FLOOR, wide / 2.0], [HIGH, wide / 2.0]], End::Flat),
        from_top: true,
        small,
        more: Vec::new(),
    }
}

/// The walls that are told are `want`, the thinnest first, in each of the four ways.
fn told(at: &str, part: &Floored, want: &[f64]) {
    told_text(at, &floored(part), want);
}

fn told_text(at: &str, text: &str, want: &[f64]) {
    let ways = ["as it is", "turned", "in a mirror", "turned in a mirror"];
    for (a, way) in four_ways(text).iter().zip(ways) {
        let mut walls = thin(a);
        walls.sort_by(f64::total_cmp);
        let same = walls.len() == want.len();
        let same = same && walls.iter().zip(want).all(|(a, b)| (a - b).abs() < 0.011);
        assert!(same, "{at}, {way}: {walls:?} for {want:?}");
        assert!(a.not_measured.is_empty(), "{at}: {:?}", a.not_measured);
    }
}

#[test]
fn a_small_hole_in_a_floor_near_the_wall() {
    for [wide, d] in PAIRS {
        for gap in GAPS {
            let off = (wide - d) / 2.0 - gap;
            let part = block(wide, vec![small([off, 0.0], d)]);
            told(&format!("D{wide} / D{d}, {gap}"), &part, &[]);
        }
    }
}

#[test]
fn four_small_holes_in_one_floor() {
    for gap in GAPS {
        let off = (24.0 - 4.0) / 2.0 - gap;
        let at = [[off, 0.0], [0.0, off], [-off, 0.0], [0.0, -off]];
        let part = block(24.0, at.map(|o| small(o, 4.0)).to_vec());
        told(&format!("{gap}"), &part, &[]);
    }
}

/// A counterbored hole D8 / D24 with its step at the height `FLOOR`, and a D3 hole in the step.
fn pinned(off: f64) -> Floored {
    let wall = [[0.0, 4.0], [FLOOR, 4.0], [FLOOR, 12.0], [HIGH, 12.0]];
    let pin = Small {
        step: Some(1),
        ..small([off, 0.0], 3.0)
    };
    Floored {
        wide: bore(&wall, End::Through),
        ..block(24.0, vec![pin])
    }
}

#[test]
fn a_pin_hole_in_the_step_of_a_counterbore() {
    for gap in GAPS {
        told(&format!("{gap}"), &pinned(12.0 - 1.5 - gap), &[]);
    }
}

#[test]
fn a_pin_hole_in_a_step_near_the_narrow_bore_is_told() {
    for w in WALLS {
        told(&format!("{w}"), &pinned(4.0 + 1.5 + w), &[w]);
    }
}

/// D8 to z = 9, D18 to z = 18, D30 above, and D2 holes in its steps: the piece, its height, how far
/// from the middle.
fn three_steps(pins: &[(usize, f64, f64)]) -> Floored {
    let wall = [
        [0.0, 4.0],
        [9.0, 4.0],
        [9.0, 9.0],
        [18.0, 9.0],
        [18.0, 15.0],
        [HIGH, 15.0],
    ];
    let pin = |&(step, top, x): &(usize, f64, f64)| Small {
        step: Some(step),
        bore: bore(&[[0.0, 1.0], [top, 1.0]], End::Through),
        ..small([x, 0.0], 2.0)
    };
    Floored {
        wide: bore(&wall, End::Through),
        ..block(30.0, pins.iter().map(pin).collect())
    }
}

#[test]
fn a_pin_hole_in_each_of_two_steps() {
    for gap in GAPS {
        let low = (1, 9.0, 9.0 - 1.0 - gap);
        let high = (3, 18.0, -(15.0 - 1.0 - gap));
        // 2.5 from the D18 part the lower one is 0.5 from the D8 part.
        let want: &[f64] = if gap == 2.5 { &[0.5] } else { &[] };
        told(&format!("{gap}"), &three_steps(&[low, high]), want);
    }
}

#[test]
fn a_pin_hole_in_the_upper_step_beside_the_middle_bore_is_told() {
    for w in WALLS {
        let pin = (3, 18.0, 9.0 + 1.0 + w);
        told(&format!("{w}"), &three_steps(&[pin]), &[w]);
    }
}

#[test]
fn a_sunk_or_a_blind_small_hole_in_a_floor() {
    for gap in GAPS {
        for end in [End::Flat, End::Point(118.0), End::Ball] {
            let mut hole = small([10.0 - 2.0 - gap, 0.0], 4.0);
            hole.bore = bore(&[[6.0, 2.0], [FLOOR, 2.0]], end);
            told(&format!("{end:?} {gap}"), &block(20.0, vec![hole]), &[]);
        }
        // The countersink D6 comes `gap` near the wall.
        let mut hole = small([10.0 - 3.0 - gap, 0.0], 4.0);
        hole.bore = sunk();
        told(&format!("sunk {gap}"), &block(20.0, vec![hole]), &[]);
    }
}

/// D4 from the bottom to the floor, sunk to D6 there.
fn sunk() -> Bore {
    let wall = [[0.0, 2.0], [FLOOR - 1.0, 2.0], [FLOOR, 3.0]];
    bore(&wall, End::Through)
}

#[test]
fn a_floor_with_a_round_to_the_wall() {
    // The flat floor ends 1.0 before the wall: the small hole is `gap` from the round.
    for gap in GAPS {
        let mut part = block(20.0, vec![small([9.0 - 2.0 - gap, 0.0], 4.0)]);
        part.wide = bore(&[[FLOOR + 1.0, 10.0], [HIGH, 10.0]], End::Round(1.0));
        told(&format!("{gap}"), &part, &[]);
    }
}

#[test]
fn a_small_hole_in_the_floor_of_a_slot_near_its_round_end() {
    // The slot R6 is 20 long between its middles.
    for gap in GAPS {
        let plain = bore(&[[0.0, 1.5], [FLOOR, 1.5]], End::Through);
        for (hole, r) in [(plain, 1.5), (sunk(), 3.0)] {
            let at = [40.0 + 6.0 - r - gap, 25.0];
            let slot = ([20.0, 40.0], 25.0, 6.0);
            let text = slotted([60.0, 50.0, HIGH], slot, FLOOR, &[(at, hole)]);
            told_text(&format!("R{r}, {gap}"), &text, &[]);
        }
    }
}

#[test]
fn a_small_hole_near_the_outer_side_below_the_floor_is_told() {
    // Up to z = 9 the side stands 12 mm farther in: 5 mm of the part lie between it and the floor.
    for w in WALLS {
        for gap in [0.2, 0.75, 1.3] {
            let hole = small([-(10.0 - 2.0 - gap), 0.0], 4.0);
            let x = hole.at[0] - 2.0 - w;
            let side = [[x, 9.0], [x - 12.0, 9.0], [x - 12.0, HIGH]];
            let part = Floored {
                side: (x, side.map(Piece::Line).to_vec()),
                ..block(20.0, vec![hole])
            };
            told(&format!("{w}, {gap}"), &part, &[w]);
        }
    }
}

#[test]
fn two_small_holes_in_one_floor_near_each_other_are_told() {
    for w in WALLS {
        let y = (4.0 + w) / 2.0;
        for gap in [0.2, 0.75, 1.3] {
            let x = ((10.0_f64 - 2.0 - gap).powi(2) - y * y).sqrt();
            let two = [[x, y], [x, -y]].map(|o| small(o, 4.0));
            told(&format!("{w}, {gap}"), &block(20.0, two.to_vec()), &[w]);
        }
    }
}

#[test]
fn two_sunk_holes_in_one_floor_are_told_at_their_rims() {
    // The land between the two countersinks lies in the floor too: under it both go on.
    for w in WALLS {
        let x = 3.0 + w / 2.0;
        let two = [[x, 0.0], [-x, 0.0]].map(|o| Small {
            bore: sunk(),
            ..small(o, 4.0)
        });
        told(&format!("{w}"), &block(20.0, two.to_vec()), &[w]);
    }
}

#[test]
fn a_small_hole_beside_a_deeper_blind_bore_is_told() {
    for w in WALLS {
        // The wall between the two wide holes is `gap` less, and has a finding of its own.
        let gap = 0.15;
        let hole = small([10.0 - 2.0 - gap, 0.0], 4.0);
        let at = [hole.at[0] + 2.0 + w + 3.0, 25.0];
        let beside = |bore: Bore, from_top: bool| Floored {
            more: vec![Cut::Bore { at, bore, from_top }],
            ..block(20.0, vec![hole.clone()])
        };
        for end in [End::Flat, End::Point(118.0)] {
            let part = beside(bore(&[[8.0, 3.0], [HIGH, 3.0]], end), true);
            told(&format!("{w} {end:?}"), &part, &[w - gap, w]);
        }
        // From the bottom, under the floor of the wide hole: only the small one is near.
        let part = beside(bore(&[[-9.0, 3.0], [0.0, 3.0]], End::Flat), false);
        told(&format!("{w} from the bottom"), &part, &[w]);
    }
}

#[test]
fn a_small_hole_beside_a_bore_hardly_deeper_than_the_floor() {
    // The two are beside each other over this much only (mm).
    for deep in [0.2, 0.04, 0.01] {
        for w in WALLS {
            let gap = 0.15;
            let hole = small([10.0 - 2.0 - gap, 0.0], 4.0);
            let at = [hole.at[0] + 2.0 + w + 3.0, 25.0];
            let bore = bore(&[[FLOOR - deep, 3.0], [HIGH, 3.0]], End::Flat);
            let from_top = true;
            let part = Floored {
                more: vec![Cut::Bore { at, bore, from_top }],
                ..block(20.0, vec![hole])
            };
            told(&format!("{w}, {deep} deeper"), &part, &[w - gap, w]);
        }
    }
}

#[test]
fn the_round_end_of_a_hole_beside_a_drilling_is_still_named() {
    // A D8 hole from the bottom with a ball end about z = 16, and a D4 drilling 6.38 over that middle
    // and 3 beside it: sqrt(6.38 * 6.38 + 3 * 3) - 4 - 2 = 1.05. On its mesh, which can be 0.1 off, a
    // ball is not judged: no finding, and a sentence that it is not measured.
    let part = Crossed {
        size: [60.0, 40.0, HIGH],
        bar: None,
        at: [30.0, 20.0],
        bore: bore(&[[-16.0, 4.0], [0.0, 4.0]], End::Ball),
        from_top: false,
        r: 2.0,
        z: 22.38,
        off: 3.0,
        piece: None,
        through: false,
    };
    for a in four_ways(&crossed(&part)) {
        assert_eq!(thin(&a), Vec::<f64>::new());
        assert_eq!(a.not_measured.len(), 1);
    }
}

#[test]
fn the_sprue_of_boss_pim_gets_one_finding() {
    // The D3 hole starts in the flat end of the D12.1 hole, 0.76 inside its wall. The ledge between the
    // sprue and the parting face is a note (hole_ledges.rs); the wall of 0.57 was found before
    // CamCraftLabs#1618 too.
    let data = "/../../data/mold/make/boss-pim.halves.step";
    let path = format!("{}{data}", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).expect("the file is there");
    let a = plain_text(&text);
    assert_eq!(thin(&a), [0.57], "{:?}", a.report.findings);
}
