//! MOLD-WALL-VAR (CamCraftLabs#1589): seeded bars and plates with a raised section, or a thick end,
//! judged by their drawing and not by the mesh. The judge shares no code with the rule: it knows only
//! the numbers that a part was made from. Run it on two commits and compare:
//! `cargo test --release -p mold --test wall_var_bar_judge -- --ignored --nocapture`.
//! Provenance: our own test geometry; the 5 % share, the 90 % ball and the 12.5 % limit that the judge
//! asks for are those of docs/mold-rules/MOLD-WALL-VAR.md.
#[path = "support/one_rule.rs"]
mod one_rule;
#[path = "support/plate.rs"]
#[allow(dead_code)]
mod support;
use one_rule::OneRule;
use support::plate;

/// A bar with a section between two flats, or at the end of the bar (`past` 0).
#[derive(Debug, Clone, Copy)]
struct Bar {
    wall: f64,
    wide: f64,
    lead: f64,
    up: f64,
    high: f64,
    long: f64,
    down: f64,
    past: f64,
}

/// What the drawing says of a part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Says {
    /// The wall jumps by more than the limit.
    Jump,
    /// It does not.
    Even,
    /// Too near to a limit of the rule for a judge to say.
    Near,
}

impl Bar {
    /// The top of the part as (x, z) points.
    fn top(self) -> Vec<[f64; 2]> {
        let from = self.lead + self.up;
        let to = from + self.long;
        let mut top = vec![
            [0.0, self.wall],
            [self.lead, self.wall],
            [from, self.high],
            [to, self.high],
        ];
        if self.past > 0.0 {
            let foot = to + self.down;
            top.extend([[foot, self.wall], [foot + self.past, self.wall]]);
        }
        top
    }

    /// The wall of a stretch `h` high: the shorter side of its cross-section.
    fn thick(self, h: f64) -> f64 {
        h.min(self.wide)
    }

    /// The share of the section in the surface between which a wall can be measured: along the bar, top
    /// and bottom where the top is within 14 degrees of level, and the two sides, each where the part is
    /// not more than twice as long the other way. A slope counts for the section where it is within 10 %
    /// of its thickness.
    fn share(self) -> f64 {
        const STEPS: usize = 200;
        let b = self.thick(self.high);
        let (mut own, mut all) = (0.0, 0.0);
        for w in self.top().windows(2) {
            let (run, rise) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
            let level = rise.abs() <= run * f64::to_radians(14.0).tan();
            for k in 0..STEPS {
                let h = w[0][1] + rise * (k as f64 + 0.5) / STEPS as f64;
                let long = run / STEPS as f64;
                let over = if level && h <= 2.0 * self.wide {
                    long * self.wide
                } else {
                    0.0
                };
                let side = if self.wide <= 2.0 * h { long * h } else { 0.0 };
                all += over + side;
                if self.thick(h) >= 0.9 * b {
                    own += if h <= self.wide { over } else { side };
                }
            }
        }
        own / all
    }

    /// True when a ball `d` wide fits in the section: its middle is over or beside the section's top.
    fn holds(self, d: f64) -> bool {
        let r = d / 2.0;
        let top = self.top();
        let (from, to) = (self.lead + self.up, self.lead + self.up + self.long);
        let off = |x: f64, z: f64, a: [f64; 2], b: [f64; 2]| {
            let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
            let k = ((x - a[0]) * dx + (z - a[1]) * dz) / (dx * dx + dz * dz);
            let k = k.clamp(0.0, 1.0);
            (x - a[0] - k * dx).hypot(z - a[1] - k * dz)
        };
        let end = top[top.len() - 1][0];
        d <= self.wide
            && d <= self.high
            && (0..=60).any(|i| {
                let x = from + (to - from) * f64::from(i) / 60.0;
                x >= r
                    && x <= end - r
                    && (0..=20).any(|j| {
                        let z = r + (self.high - d) * f64::from(j) / 20.0;
                        top.windows(2).all(|w| off(x, z, w[0], w[1]) >= r - 1e-9)
                    })
            })
    }

    fn says(self) -> Says {
        let (a, b) = (self.thick(self.wall), self.thick(self.high));
        // Over the thicker and over the thinner of the two: the nominal wall is between them.
        let (least, most) = ((b - a) / b, (b - a) / a);
        if most < 0.115 {
            return Says::Even;
        }
        if least < 0.135 {
            return Says::Near;
        }
        // The end of a bar is a wall at any share; a section between two flats needs the share and the
        // ball (docs/mold-rules/MOLD-WALL-VAR.md).
        if self.past == 0.0 {
            return Says::Jump;
        }
        let share = self.share();
        if share < 0.04 || !self.holds(0.85 * b) {
            Says::Even
        } else if share > 0.06 && self.holds(0.95 * b) {
            Says::Jump
        } else {
            Says::Near
        }
    }
}

/// `count` parts of each family, always the same.
fn parts(count: usize) -> Vec<(&'static str, Bar)> {
    let mut state = 0x1589_1590_2026_1230_u64;
    let mut next = |lo: f64, hi: f64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        lo + (hi - lo) * (state % 1_000_000) as f64 / 1e6
    };
    let mut out = Vec::new();
    for _ in 0..count {
        for (name, wide, long, middle) in [
            ("narrow, short section", (0.8, 1.6), (0.3, 1.5), true),
            ("narrow, long section", (0.8, 1.6), (1.5, 8.0), true),
            ("wide, short section", (3.0, 15.0), (0.3, 1.5), true),
            ("wide, long section", (3.0, 15.0), (1.5, 8.0), true),
            ("narrow, short end", (0.8, 1.6), (0.5, 1.5), false),
            ("narrow, long end", (0.8, 1.6), (1.5, 8.0), false),
            ("wide, long end", (3.0, 15.0), (1.5, 8.0), false),
            // The class of CamCraftLabs#1589: the section is higher than the bar is wide.
            (
                "over the width, short section",
                (1.15, 1.5),
                (0.3, 1.2),
                true,
            ),
            (
                "over the width, long section",
                (1.15, 1.5),
                (1.5, 8.0),
                true,
            ),
            ("over the width, end", (1.15, 1.5), (0.5, 4.0), false),
        ] {
            let wall = next(1.2, 3.0);
            // One section in five is low.
            let low = next(0.0, 1.0) < 0.2;
            let wide = next(wide.0, wide.1);
            let rise = if name.starts_with("over") {
                wide * next(1.02, 1.3)
            } else if low {
                next(1.02, 1.1)
            } else {
                next(1.15, 1.6)
            };
            // Upright, or a slope up to twice as long as the wall is thick.
            let mut slope = || (next(-0.7, 2.0)).max(0.0) * wall;
            let (up, down) = (slope(), slope());
            out.push((
                name,
                Bar {
                    wall,
                    wide: wall * wide,
                    lead: wall * next(3.0, 15.0),
                    up,
                    high: wall * rise,
                    long: wall * next(long.0, long.1),
                    down,
                    past: if middle { wall * next(1.0, 8.0) } else { 0.0 },
                },
            ));
        }
    }
    out
}

/// What the rule says of `bar`: the texts of its findings.
fn found(bar: Bar, spacing: f64) -> Vec<String> {
    OneRule::new(&plate(&bar.top(), (0.0, bar.wide)), spacing).measured("pp")
}

/// The first 100 parts of the sweep at 0.5 mm: how many false findings and how many missed jumps. The
/// limits are the measured counts: the false finding left is a section with a slope on both sides, named by
/// its height as on `main`.
#[test]
fn the_first_parts_are_judged_as_the_drawing_says() {
    let (mut wrong, mut missed) = (Vec::new(), Vec::new());
    for (name, bar) in parts(10) {
        let f = found(bar, 0.5);
        match bar.says() {
            Says::Even if !f.is_empty() => wrong.push(format!("{name}: {bar:.2?}: {f:?}")),
            Says::Jump if f.is_empty() => missed.push(format!("{name}: {bar:.2?}")),
            _ => {}
        }
    }
    assert!(wrong.len() <= 1, "{}: {}", wrong.len(), wrong.join("\n"));
    assert!(missed.is_empty(), "{}: {}", missed.len(), missed.join("\n"));
}

#[test]
#[ignore = "a sweep to compare two commits with"]
fn sweep() {
    let parts = parts(60);
    let lines: Vec<(&str, f64, Says, bool, String)> = std::thread::scope(|s| {
        let jobs: Vec<_> = (parts.chunks(parts.len().div_ceil(4)))
            .map(|some| {
                s.spawn(move || {
                    let mut out = Vec::new();
                    for &(name, bar) in some {
                        for spacing in [1.0, 0.5, 0.25] {
                            let f = found(bar, spacing);
                            let line = format!("{name} | {bar:.2?} at {spacing} | {f:?}");
                            out.push((name, spacing, bar.says(), !f.is_empty(), line));
                        }
                    }
                    out
                })
            })
            .collect();
        let done = jobs.into_iter().map(|j| j.join().expect("a sweep thread"));
        done.flatten().collect()
    });
    let mut table = std::collections::BTreeMap::new();
    for (name, spacing, says, named, line) in &lines {
        println!("RUN {says:?} | {line}");
        let row: &mut [usize; 5] = table.entry((*name, format!("{spacing}"))).or_default();
        match (says, named) {
            (Says::Even, _) => {
                row[0] += 1;
                row[1] += usize::from(*named);
            }
            (Says::Jump, _) => {
                row[2] += 1;
                row[3] += usize::from(!named);
            }
            (Says::Near, _) => row[4] += 1,
        }
    }
    println!("SUM family, spacing: even, false findings, jumps, missed, not judged");
    for (k, row) in table {
        println!("SUM {k:?}: {row:?}");
    }
}
