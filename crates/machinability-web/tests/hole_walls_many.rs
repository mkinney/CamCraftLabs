//! Several hundred parts with a hole beside a side, a hole, a slot or a round skin, whose least wall
//! comes from a formula and not from our code (MACH-HOLE-EDGE, CamCraftLabs#1618). For each of them:
//! a wall under the limit is told or said to be not measured, no number is more than 0.05 mm too
//! large, and a wall of 1.5 times the limit or more gives no finding. Each part is rated as it is, and
//! again at an odd angle with its round walls in halves. Drafted walls, edge breaks of other sizes and
//! angles, and bores with an end are in `hole_walls_random.rs`.
//! A wall beside a side or a hole that leans is the way square to it, from the edge where both end.
//! Provenance: our own parts; plane trigonometry.

#[allow(dead_code)]
mod holepart;
#[allow(dead_code)]
mod holerate;
#[allow(dead_code)]
mod stepgen;

use holepart::{Cut, Outside, Rim, part, plain};
use holerate::{bar, block, both, thin};
use machinability::analysis::Analysis;

const LIMIT: f64 = 1.0;
const WALLS: [f64; 9] = [0.2, 0.35, 0.5, 0.75, 0.95, 0.995, 1.5, 2.0, 3.0];
const LEANS: [f64; 8] = [0.0, 10.0, 20.0, 30.0, 40.0, 50.0, 60.0, 70.0];

/// The counts of one family of parts.
#[derive(Default)]
struct Count {
    parts: usize,
    bad: Vec<String>,
}

impl Count {
    fn part(&mut self, name: String, wall: f64, outside: Outside, cuts: &[Cut]) {
        self.parts += 1;
        let [plain, askew] = both(&part(outside, cuts));
        self.check(&name, wall, &plain);
        self.check(&format!("{name}, at an angle, in halves"), wall, &askew);
    }

    fn check(&mut self, name: &str, wall: f64, a: &Analysis) {
        let least = thin(a).into_iter().reduce(f64::min);
        let said = !a.not_measured.is_empty();
        let mut bad = |what: &str| {
            let line = format!("{what}: {name}, wall {wall:.3}, told {least:?}");
            self.bad.push(line);
        };
        match least {
            None if wall < LIMIT - 1e-3 && !said => bad("silent"),
            Some(w) if w > wall + 0.05 => bad("too large"),
            Some(_) if wall >= 1.5 * LIMIT => bad("false"),
            // A number that is too small is no wall of the part.
            Some(w) if w < wall - 0.05 => bad("too small"),
            _ => {}
        }
    }

    fn end(self, at_least: usize) {
        println!("{} parts, {} bad", self.parts, self.bad.len());
        assert!(self.bad.is_empty(), "{}", self.bad.join("\n"));
        assert!(self.parts >= at_least, "{} parts", self.parts);
    }
}

fn cos(degrees: f64) -> f64 {
    degrees.to_radians().cos()
}

fn tan(degrees: f64) -> f64 {
    degrees.to_radians().tan()
}

/// The block whose side leans, and the place of its edge at the top.
fn leaning(lean: f64, high: f64) -> (Outside, f64) {
    let edge = high * tan(lean);
    let size = [edge + 40.0, 40.0, high];
    (Outside::Block { size, lean: edge }, edge)
}

#[test]
fn a_hole_beside_a_side() {
    let mut n = Count::default();
    for wall in WALLS {
        for lean in LEANS {
            for (d, high) in [(6.0, 8.0), (3.0, 15.0)] {
                let (outside, edge) = leaning(lean, high);
                let x = edge + wall / cos(lean) + d / 2.0;
                let name = format!("D{d} lean {lean}");
                n.part(name, wall, outside, &[plain([x, 20.0], d, high)]);
            }
        }
    }
    n.end(128);
}

#[test]
fn a_blind_a_wide_and_a_tapered_hole_beside_a_side() {
    let mut n = Count::default();
    for wall in WALLS {
        for lean in LEANS {
            let (outside, edge) = leaning(lean, 12.0);
            let x = |r: f64| edge + wall / cos(lean) + r;
            let blind = Cut::Blind {
                at: [x(3.0), 20.0],
                r: 3.0,
                z: 5.0,
                from_top: true,
            };
            n.part(format!("blind, lean {lean}"), wall, outside, &[blind]);
            // D5 with a rim of D10 at the top: a countersink and a counterbore.
            for deep in [[9.5, 2.5], [8.0, 5.0]] {
                let outline = vec![[0.0, 2.5], [deep[0], 2.5]];
                let more = if deep[1] == 5.0 {
                    vec![[8.0, 5.0]]
                } else {
                    vec![]
                };
                let outline = [outline, more, vec![[12.0, 5.0]]].concat();
                let at = [x(5.0), 20.0];
                let name = format!("rim {deep:?}, lean {lean}");
                n.part(name, wall, outside, &[Cut::Hole { at, outline }]);
            }
            // The narrow end at the top; below it the hole widens less than the side goes away.
            if lean >= 20.0 {
                let outline = vec![[0.0, 5.0], [12.0, 3.0]];
                let at = [x(3.0), 20.0];
                let name = format!("taper, lean {lean}");
                n.part(name, wall, outside, &[Cut::Hole { at, outline }]);
            }
        }
    }
    n.end(200);
}

#[test]
fn a_hole_beside_a_hole() {
    let mut n = Count::default();
    for wall in WALLS {
        // In a V, nearest at the bottom.
        for lean in LEANS {
            let apart = (wall + 2.0) / cos(lean) + 3.0;
            let other = Cut::Leaning {
                at: [20.0 + apart, 20.0],
                r: 2.0,
                lean: f64::to_radians(lean),
            };
            let cuts = [plain([20.0, 20.0], 6.0, 8.0), other];
            n.part(format!("V {lean}"), wall, block(90.0, 40.0, 8.0), &cuts);
        }
        // Square to each other.
        for (d, z) in [(6.0, 15.0), (4.0, 7.0)] {
            let level = Cut::Level {
                y: 20.0 + wall + d,
                z,
                r: d / 2.0,
            };
            let cuts = [plain([30.0, 20.0], d, 30.0), level];
            n.part(
                format!("square, D{d}"),
                wall,
                block(60.0, 45.0, 30.0),
                &cuts,
            );
        }
        // Blind from the two faces, with some depth in common, none, and one above the other.
        for low in [-2.0_f64, 0.1, 0.5, 0.9] {
            let gap = low.min(wall * 0.99).max(0.0);
            let apart = 6.0 + (wall * wall - gap * gap).sqrt();
            let hole = |x: f64, z: f64, from_top: bool| Cut::Blind {
                at: [x, 20.0],
                r: 3.0,
                z,
                from_top,
            };
            let end = if low < 0.0 { 12.0 } else { 10.0 - gap };
            let cuts = [hole(20.0, 10.0, true), hole(20.0 + apart, end, false)];
            n.part(format!("blind {low}"), wall, block(60.0, 40.0, 20.0), &cuts);
        }
        for off in [2.0, 4.5] {
            let hole = |x: f64, z: f64, from_top: bool| Cut::Blind {
                at: [x, 20.0],
                r: 3.0,
                z,
                from_top,
            };
            let cuts = [hole(20.0, 10.0, true), hole(20.0 + off, 10.0 - wall, false)];
            n.part(format!("over {off}"), wall, block(60.0, 40.0, 20.0), &cuts);
        }
        // Two tapers that widen in opposite directions: their walls are parallel.
        let taper = |x: f64, low: f64, high: f64| Cut::Hole {
            at: [x, 20.0],
            outline: vec![[0.0, low], [10.0, high]],
        };
        let apart = 8.0 + wall * f64::hypot(1.0, 0.2);
        let cuts = [taper(20.0, 3.0, 5.0), taper(20.0 + apart, 5.0, 3.0)];
        n.part("tapers".into(), wall, block(60.0, 40.0, 10.0), &cuts);
    }
    n.end(130);
}

#[test]
fn a_hole_and_a_slot() {
    let mut n = Count::default();
    for wall in WALLS {
        for lean in LEANS {
            // The round end of a slot beside a side that leans.
            let (outside, edge) = leaning(lean, 10.0);
            let from = edge + wall / cos(lean) + 4.0;
            let cut = Cut::Slot {
                x: [from, from + 12.0],
                y: 20.0,
                r: 4.0,
            };
            n.part(format!("slot, lean {lean}"), wall, outside, &[cut]);
        }
        for turn in [0.0, 0.4, 0.8, 1.2] {
            // A hole round the end of a slot, `turn` radians off its line.
            let cut = Cut::Slot {
                x: [15.0, 30.0],
                y: 20.0,
                r: 5.0,
            };
            let far = 5.0 + wall + 3.0;
            let at = [30.0 + far * f64::cos(turn), 20.0 + far * f64::sin(turn)];
            let cuts = [cut, plain(at, 6.0, 12.0)];
            n.part(
                format!("slot end {turn}"),
                wall,
                block(60.0, 45.0, 12.0),
                &cuts,
            );
        }
        for r in [16.0, 30.0] {
            // The corner between the end and the flat of a slot is as near to the skin of a bar as
            // its end: the slot lies `y` off the middle.
            let y = 3.0;
            let x = ((r - wall - 4.0) * (r - wall - 4.0) - y * y).sqrt();
            let cut = Cut::Slot {
                x: [0.0, x],
                y,
                r: 4.0,
            };
            n.part(format!("slot in R{r}"), wall, bar(r, 10.0), &[cut]);
        }
    }
    n.end(112);
}

#[test]
fn a_hole_beside_a_round_skin() {
    let mut n = Count::default();
    for wall in WALLS {
        for (r, hole) in [(8.0, 1.5), (15.0, 3.0), (30.0, 4.0), (60.0, 2.0)] {
            // Along the bar, low and high, and across it.
            for high in [6.0, 45.0] {
                let at = [(r - wall - hole) * 0.6, (r - wall - hole) * 0.8];
                let name = format!("along R{r} high {high}");
                n.part(name, wall, bar(r, high), &[plain(at, 2.0 * hole, high)]);
            }
            let cross = Cut::Cross {
                off: hole + wall - r,
                z: 8.0,
                r: hole,
            };
            n.part(format!("across R{r}"), wall, bar(r, 16.0), &[cross]);
        }
        // A bore off the middle.
        for off in [0.5, 2.5, 5.0] {
            let bore = 20.0 - wall - off;
            let cuts = [plain([off, 0.0], 2.0 * bore, 40.0)];
            n.part(format!("bore {off} off"), wall, bar(20.0, 40.0), &cuts);
        }
        // A cone, thinnest at its narrow end.
        for lean in [5.0, 15.0, 30.0, 45.0] {
            let r = [15.0 + 8.0 * tan(lean), 15.0];
            let x = 15.0 - wall / cos(lean) - 3.0;
            let name = format!("cone {lean}");
            let outside = Outside::Round { r, high: 8.0 };
            n.part(name, wall, outside, &[plain([x, 0.0], 6.0, 8.0)]);
        }
    }
    n.end(150);
}

#[test]
fn a_hole_that_is_open_and_an_edge_break() {
    let mut n = Count::default();
    let size = [40.0, 30.0, 10.0];
    for wall in WALLS {
        // Open at x = 0, near the side y = 0: arcs of 106 to 337 degrees.
        for x in [-3.0_f64, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0, 4.0, 4.5, 4.9] {
            let reach = if x < 0.0 { (25.0 - x * x).sqrt() } else { 5.0 };
            let at = [x, reach + wall];
            n.part(
                format!("open {x}"),
                wall,
                Outside::Open { size, at, r: 5.0 },
                &[],
            );
        }
        for c in [0.5, 1.0, 2.0] {
            // The break leaves some of the top beside the hole.
            if wall <= c {
                continue;
            }
            for rim in [Rim::Chamfer(c), Rim::Round(c)] {
                let cuts = [plain([3.0 + wall, 15.0], 6.0, 10.0)];
                n.part(
                    format!("break {c}"),
                    wall,
                    Outside::Rimmed { size, rim },
                    &cuts,
                );
            }
        }
    }
    n.end(96);
}
