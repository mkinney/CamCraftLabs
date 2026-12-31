//! Turned parts for the reach of rounds (CamCraftLabs#1638), and what the check says of them beside
//! the truth of `round_truth`. Provenance: our own test geometry.

use crate::round_truth::{Arc, P2, Truth};
use crate::stepgen::Step;
use crate::turned::faces;
use machinability::Settings;
use machinability::access::{Access, compute};
use machinability::geom::Mesh;
use machinability::settings::parse_directions;
use machinability_web::step;

pub type Outline = Vec<(P2, f64)>;

pub struct Part {
    pub name: String,
    pub solids: Vec<Outline>,
}

/// A round of a part, as the truth has it.
pub struct Known {
    /// Its two faces, a half turn each.
    pub faces: [usize; 2],
    pub arc: Arc,
    /// The share of it that faces the top, and that a tool from the top sees.
    pub facing: f64,
    pub seen: f64,
}

/// What the check says of a round, as shares of its area.
pub struct Told {
    /// Reached by a direction of the list.
    pub reached: f64,
    /// Reached from a direction that the truth says is blocked there, the worst direction.
    pub wrong: f64,
    /// The first direction sees it and the check says no.
    pub missed: f64,
}

pub struct Checked {
    pub told: Vec<Told>,
    /// The setups of the check, and those that are left without the reach that does not exist.
    pub setups: usize,
    pub real_setups: usize,
}

pub fn known(part: &Part) -> (Truth, Vec<Known>) {
    let mut truth = Truth::default();
    let (mut rounds, mut base) = (Vec::new(), 0);
    for outline in &part.solids {
        for (piece, arc) in truth.solid(outline) {
            let first = base + 2 * piece;
            rounds.push(([first, first + 1], arc));
        }
        let round = outline.iter().filter(|c| c.1 > 0.0).count();
        base += 2 * (outline.len() - 1 + round);
    }
    let known = |(faces, arc)| {
        let (facing, seen) = truth.top_view(&arc);
        Known {
            faces,
            arc,
            facing,
            seen,
        }
    };
    let rounds = rounds.into_iter().map(known).collect();
    (truth, rounds)
}

pub fn text(part: &Part) -> String {
    let mut s = Step::new();
    let solids: Vec<Vec<usize>> = part.solids.iter().map(|o| faces(&mut s, o)).collect();
    let solids: Vec<&[usize]> = solids.iter().map(Vec::as_slice).collect();
    s.solids(&solids)
}

pub fn settings(directions: &str) -> Settings {
    Settings {
        directions: parse_directions(directions).expect("directions"),
        ..Settings::default()
    }
}

/// Reads the part on a mesh of `fine` mm and lays the reach of its rounds beside the truth.
pub fn check(part: &Part, truth: &Truth, rounds: &[Known], fine: f64, s: &Settings) -> Checked {
    let brep = step::read_within(&text(part), fine).expect("read");
    let mesh = Mesh::from_brep(&brep);
    let mut acc: Access = compute(&brep, &mesh, s);
    let setups = acc.setups(&brep, s).len();
    let mut told = Vec::new();
    for round in rounds {
        for f in round.faces {
            assert_eq!(brep.faces[f].kind, "torus", "{}: face {f}", part.name);
        }
        let (mut all, mut reached, mut missed) = (0.0, 0.0, 0.0);
        let mut wrong = vec![0.0; s.directions.len()];
        for (sm, m) in acc.samples.iter().zip(acc.mask.iter_mut()) {
            if !round.faces.contains(&sm.face) {
                continue;
            }
            all += sm.w;
            reached += if *m == 0 { 0.0 } else { sm.w };
            for (k, d) in s.directions.iter().enumerate() {
                let says = *m >> k & 1 == 1;
                let up = sm.n[0] * d[0] + sm.n[1] * d[1] + sm.n[2] * d[2];
                let free = up > 0.0 && truth.free(&round.arc, sm.p, *d);
                if says && !free {
                    wrong[k] += sm.w;
                    *m &= !(1 << k);
                }
                missed += if k == 0 && free && !says { sm.w } else { 0.0 };
            }
        }
        told.push(Told {
            reached: reached / all,
            wrong: wrong.into_iter().fold(0.0, f64::max) / all,
            missed: missed / all,
        });
    }
    let real_setups = acc.setups(&brep, s).len();
    Checked {
        told,
        setups,
        real_setups,
    }
}

/// A ring groove in the top face of a plate, 12 mm high. Its mouth, 8 mm wide from the radius `r` on,
/// goes through lips `lip` thick; under them it is wider by `over` on both sides, down to 3 mm from
/// the bottom, where its foot is rounded by `foot`. The edges of the mouth are rounded by `top`.
pub fn ring_slot(r: f64, lip: f64, over: f64, foot: f64, top: f64) -> Part {
    let (far, under) = (r + 8.0, 12.0 - lip);
    Part {
        name: format!("ring slot at R{r}, lip {lip} over {over}, foot R{foot}, mouth R{top}"),
        solids: vec![vec![
            ([0.0, 0.0], 0.0),
            ([far + 12.0, 0.0], 0.0),
            ([far + 12.0, 12.0], 0.0),
            ([far, 12.0], top),
            ([far, under], 0.0),
            ([far + over, under], 0.0),
            ([far + over, 3.0], foot),
            ([r - over, 3.0], foot),
            ([r - over, under], 0.0),
            ([r, under], 0.0),
            ([r, 12.0], top),
            ([0.0, 12.0], 0.0),
        ]],
    }
}

/// The same groove with walls that lean over it by `over` from its foot to its mouth.
pub fn ring_dovetail(over: f64, foot: f64, top: f64) -> Part {
    Part {
        name: format!("ring dovetail, over {over}, foot R{foot}, mouth R{top}"),
        solids: vec![vec![
            ([0.0, 0.0], 0.0),
            ([40.0, 0.0], 0.0),
            ([40.0, 12.0], 0.0),
            ([28.0, 12.0], top),
            ([28.0 + over, 3.0], foot),
            ([20.0 - over, 3.0], foot),
            ([20.0, 12.0], top),
            ([0.0, 12.0], 0.0),
        ]],
    }
}

/// A blind bore of radius `bore` in a plate, its foot rounded by `foot`, under a lip `lip` thick that
/// stands `over` into it. The edge of the mouth is rounded by `top`.
pub fn lipped_bore(bore: f64, lip: f64, over: f64, foot: f64, top: f64) -> Part {
    let mut outline = vec![
        ([0.0, 0.0], 0.0),
        ([bore + 15.0, 0.0], 0.0),
        ([bore + 15.0, 10.0], 0.0),
        ([bore - over, 10.0], top),
    ];
    if over > 0.0 {
        outline.push(([bore - over, 10.0 - lip], 0.0));
        outline.push(([bore, 10.0 - lip], 0.0));
    }
    outline.push(([bore, 2.0], foot));
    outline.push(([0.0, 2.0], 0.0));
    Part {
        name: format!("bore R{bore}, lip {lip} over {over}, foot R{foot}, mouth R{top}"),
        solids: vec![outline],
    }
}

/// A post of diameter `d`, 20 mm high, its top edge rounded by `r`, and over it a cap that is
/// `thick` thick and leaves `gap` between them. The cap's own top edge is rounded by `top`.
pub fn capped_post(d: f64, r: f64, gap: f64, thick: f64, top: f64) -> Part {
    let (inner, outer) = (d / 2.0 + gap, d / 2.0 + gap + thick);
    Part {
        name: format!("post D{d} R{r}, cap {thick} thick, gap {gap}, edge R{top}"),
        solids: vec![
            vec![
                ([0.0, 0.0], 0.0),
                ([d / 2.0, 0.0], 0.0),
                ([d / 2.0, 20.0], r),
                ([0.0, 20.0], 0.0),
            ],
            vec![
                ([0.0, 20.0 + gap], 0.0),
                ([inner, 20.0 + gap], r + gap),
                ([inner, 0.0], 0.0),
                ([outer, 0.0], 0.0),
                ([outer, 20.0 + gap + thick], top),
                ([0.0, 20.0 + gap + thick], 0.0),
            ],
        ],
    }
}
