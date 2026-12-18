//! The cavity layout and the naturally balanced runner of a mold with two or four cavities
//! (CamCraftLabs#579): two cavities in line, fed from the middle, and four as an H. Every cavity
//! is the same part moved (never turned) and gated by an edge gate on its side that faces the
//! sprue, so the runner is symmetric about the sprue and the flow length from the sprue to each
//! gate is the same ("natural balance": Campo Table 10-7 pp. 648-649; Gastrow p. 6). The sprue
//! sits at the centre of the layout, which is the centre of the cavity forces for a part that is
//! symmetric about its gates (Menges 4.5 pp. 138-140). The last runner is the wall + 1.0 mm and at
//! least 2.0 mm (Campo Table 10-8 p. 649); the runner before a split into two is d x 2^(1/3)
//! (Jones pp. 349-352); each is rounded up to a ball end mill size.
//! Provenance: our own geometry; the rules and our own picks are in
//! docs/decisions/579-multi-cavity.md.

use crate::fit::MM_PER_IN;
use crate::mesh::Tri;
use serde::Serialize;

/// A point on the parting plane, mm.
pub type P = [f64; 2];

/// The ball end mill sizes, in inches, that a runner is rounded up to: the fractional-inch sizes
/// of common cutter catalogues from 1/32 to 3/4 in. Our own pick: Jones says to size runners to
/// standard cutters but gives no list.
pub const BALL_IN: [f64; 18] = [
    1.0 / 32.0,
    3.0 / 64.0,
    1.0 / 16.0,
    5.0 / 64.0,
    3.0 / 32.0,
    7.0 / 64.0,
    1.0 / 8.0,
    9.0 / 64.0,
    5.0 / 32.0,
    3.0 / 16.0,
    7.0 / 32.0,
    1.0 / 4.0,
    5.0 / 16.0,
    3.0 / 8.0,
    7.0 / 16.0,
    1.0 / 2.0,
    5.0 / 8.0,
    3.0 / 4.0,
];

/// The smallest ball end mill of `BALL_IN` at or above `d_mm`, in mm.
pub fn ball_up(d_mm: f64) -> Result<f64, String> {
    if !(d_mm.is_finite() && d_mm > 0.0) {
        return Err(format!(
            "mold make: a runner of {d_mm} mm is not a size above zero"
        ));
    }
    BALL_IN
        .iter()
        .map(|i| i * MM_PER_IN)
        .find(|b| *b >= d_mm - 1e-9)
        .ok_or(format!(
            "mold make: a runner of {d_mm:.2} mm is larger than the largest ball end mill (3/4 in)"
        ))
}

/// The runner diameters, from the gate toward the sprue: the last runner (to one gate) is the
/// wall + `over_wall` and at least `min` (Campo), and each runner before a split into two
/// branches is d x 2^(1/3) of the branch as it is cut (Jones); `levels` sizes in all.
pub fn diameters(wall: f64, over_wall: f64, min: f64, levels: usize) -> Result<Vec<f64>, String> {
    let mut d = vec![ball_up((wall + over_wall).max(min))?];
    while d.len() < levels {
        let branch = d.last().copied().unwrap_or(min);
        d.push(ball_up(branch * 2f64.cbrt())?);
    }
    Ok(d)
}

/// The cavities and the runner of the plan, for the plan's JSON and the tests.
#[derive(Debug, Clone, Serialize)]
pub struct Layout {
    pub cavities: u32,
    /// `in-line` (two cavities) or `H` (four).
    pub kind: String,
    /// The move of each cavity from the part's own place (after the shrinkage), mm.
    pub offsets: Vec<[f64; 3]>,
    /// The side of the part that each cavity is gated on: -1 its -X side, +1 its +X side.
    pub gate_side: Vec<f64>,
    /// The sprue's axis on the parting plane.
    pub sprue: P,
    /// The centre of the cavity forces: the mean of the cavities' area centres on the plane.
    pub force_centre: P,
    /// The runner diameters from the gate toward the sprue, mm: the last runner, then (four
    /// cavities) the runner that feeds two.
    pub runner_mm: Vec<f64>,
    /// The runner's centre-line length from the sprue's axis to each cavity's gate, mm.
    pub flow_mm: Vec<f64>,
    /// The least steel between two cavities, mm.
    pub gap_mm: f64,
}

/// One straight runner on the parting plane, centre line from `a` to `b`; its solid runs `ext`
/// on past `b` to fill the outer corner of a turn.
#[derive(Debug, Clone)]
pub struct Seg {
    pub piece: String,
    pub a: P,
    pub b: P,
    pub d: f64,
    pub ext: f64,
}

impl Seg {
    pub fn len(&self) -> f64 {
        (self.b[0] - self.a[0]).hypot(self.b[1] - self.a[1])
    }
}

/// What the layout is sized from, all on the parting plane in the part's frame after the
/// shrinkage, mm.
pub struct Room {
    /// The part's footprint.
    pub lo: P,
    pub hi: P,
    /// The part's area centre.
    pub centre: P,
    /// Where an edge gate meets the part on its -X and on its +X side.
    pub gate_minus: P,
    pub gate_plus: P,
    pub land: f64,
    /// Steel between the sprue or a runner and a cavity (MOLD-BLOCK).
    pub steel: f64,
    /// The least steel between two cavities.
    pub gap: f64,
    /// The sprue's largest radius.
    pub sprue_r: f64,
    /// Runner diameters, as `diameters` gives them.
    pub d: Vec<f64>,
    /// The length of a cold-slug well in runner diameters (MOLD-COLD-SLUG).
    pub well: f64,
}

/// The layout: the runner pieces, the cold-slug wells at the junctions on the plane (from the
/// junction outward) and the runner's end at each cavity's gate.
pub struct Tree {
    pub layout: Layout,
    pub segs: Vec<Seg>,
    pub wells: Vec<Seg>,
    /// Where the runner ends at each cavity's gate (the gate's land starts there).
    pub ends: Vec<P>,
}

/// The area centre of the part's shadow on the parting plane: the faces that look up (each
/// point of a closed part's shadow lies under one of them, unless the part overhangs itself).
pub fn area_centre(tris: &[Tri]) -> Option<P> {
    let (mut a, mut x, mut y) = (0.0, 0.0, 0.0);
    for t in tris {
        let s = ((t[1][0] - t[0][0]) * (t[2][1] - t[0][1])
            - (t[2][0] - t[0][0]) * (t[1][1] - t[0][1]))
            / 2.0;
        if s > 0.0 {
            a += s;
            x += s * (t[0][0] + t[1][0] + t[2][0]) / 3.0;
            y += s * (t[0][1] + t[1][1] + t[2][1]) / 3.0;
        }
    }
    (a > 0.0 && x.is_finite() && y.is_finite()).then(|| [x / a, y / a])
}

fn seg(piece: String, a: P, b: P, d: f64, ext: f64) -> Seg {
    Seg {
        piece,
        a,
        b,
        d,
        ext,
    }
}

/// The layout of `n` (2 or 4) cavities.
pub fn tree(n: u32, r: &Room) -> Result<Tree, String> {
    let d1 = r.d.first().copied().ok_or("mold make: no runner size")?;
    let (r1, k, c) = (d1 / 2.0, r.steel, r.centre);
    let (gm, gp) = (r.gate_minus, r.gate_plus);
    let (lx, ly) = (r.hi[0] - r.lo[0], r.hi[1] - r.lo[1]);
    let at = |p: P| [c[0] + p[0], c[1] + p[1]];
    // The cavities on the left are gated on their +X side, those on the right on their -X side:
    // each gate faces the sprue. `xg` is the gate's distance from the sprue along X.
    let room_x = |xp: f64| {
        (xp + k + gm[0] - r.lo[0])
            .max(xp + k + r.hi[0] - gp[0])
            .max((r.gap + lx + gm[0] - gp[0]) / 2.0)
    };
    let (kind, offsets, sides, segs, wells, ends, runner_mm) = match n {
        2 => {
            // The sprue between the two cavities, with the steel of MOLD-BLOCK round it.
            let xg = room_x(r.sprue_r).max(r.land + d1);
            let offs = vec![[-xg - gp[0], -gp[1]], [xg - gm[0], -gm[1]]];
            let ends = vec![at([-xg + r.land, 0.0]), at([xg - r.land, 0.0])];
            let segs = (0..2)
                .filter_map(|i| Some((i, *ends.get(i)?)))
                .map(|(i, e)| seg(format!("Runner to cavity {}", i + 1), c, e, d1, 0.0))
                .collect();
            (
                "in-line",
                offs,
                vec![1.0, -1.0],
                segs,
                Vec::new(),
                ends,
                vec![d1],
            )
        }
        4 => {
            let d2 = r.d.get(1).copied().ok_or("mold make: no runner size")?;
            let (r2, w2) = (d2 / 2.0, d2 * r.well);
            // The two column runners at +-xp, with steel between them and the sprue.
            let xp = r.sprue_r + k + r1;
            let xg = room_x(xp + r1).max(xp + r.land + d1);
            // The rows clear the primary runner, its wells and the sprue at y = 0.
            let hb = r.sprue_r.max(r2) + k;
            let yg = [gm, gp]
                .iter()
                .map(|g| (hb + g[1] - r.lo[1]).max(hb + r.hi[1] - g[1]))
                .fold((ly + r.gap) / 2.0, f64::max);
            let offs = vec![
                [-xg - gp[0], yg - gp[1]],
                [-xg - gp[0], -yg - gp[1]],
                [xg - gm[0], yg - gm[1]],
                [xg - gm[0], -yg - gm[1]],
            ];
            let mut segs = vec![
                seg(
                    "Runner to the left column".into(),
                    c,
                    at([-xp, 0.0]),
                    d2,
                    0.0,
                ),
                seg(
                    "Runner to the right column".into(),
                    c,
                    at([xp, 0.0]),
                    d2,
                    0.0,
                ),
            ];
            let mut ends = Vec::new();
            for (i, (sx, sy)) in [(-1.0, 1.0), (-1.0, -1.0), (1.0, 1.0), (1.0, -1.0)]
                .into_iter()
                .enumerate()
            {
                let (j, turn) = (at([sx * xp, 0.0]), at([sx * xp, sy * yg]));
                let end = at([sx * (xg - r.land), sy * yg]);
                segs.push(seg(format!("Runner branch {}", i + 1), j, turn, d1, r1));
                segs.push(seg(
                    format!("Runner to cavity {}", i + 1),
                    turn,
                    end,
                    d1,
                    0.0,
                ));
                ends.push(end);
            }
            let wells = [-1.0, 1.0]
                .map(|sx| {
                    let j = at([sx * xp, 0.0]);
                    seg(
                        "Cold-slug well".into(),
                        j,
                        at([sx * (xp + w2), 0.0]),
                        d2,
                        0.0,
                    )
                })
                .to_vec();
            let sides = vec![1.0, 1.0, -1.0, -1.0];
            ("H", offs, sides, segs, wells, ends, vec![d1, d2])
        }
        _ => return Err(format!("mold make: {n} cavities: use 1, 2 or 4")),
    };
    // The flow length to each gate: the runner pieces from the sprue to its end.
    let flow_mm = ends
        .iter()
        .map(|e| path_len(&segs, c, *e))
        .collect::<Option<Vec<f64>>>()
        .ok_or("mold make: the runner does not reach every gate")?;
    // The sprue stays at the part's own area centre; each cavity moves so that its gate sits
    // where the runner ends.
    let offsets: Vec<[f64; 3]> = offsets
        .iter()
        .map(|o| {
            let q = at(*o);
            [q[0], q[1], 0.0]
        })
        .collect();
    let m = offsets.len() as f64;
    let force_centre = [
        c[0] + offsets.iter().map(|o| o[0]).sum::<f64>() / m,
        c[1] + offsets.iter().map(|o| o[1]).sum::<f64>() / m,
    ];
    Ok(Tree {
        layout: Layout {
            cavities: n,
            kind: kind.into(),
            offsets,
            gate_side: sides,
            sprue: c,
            force_centre,
            runner_mm,
            flow_mm,
            gap_mm: r.gap,
        },
        segs,
        wells,
        ends,
    })
}

/// The length of the chain of runner pieces from `from` to `to` (each piece starts where the
/// one before it ends), or None when no chain joins them.
fn path_len(segs: &[Seg], from: P, to: P) -> Option<f64> {
    let same = |a: P, b: P| (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9;
    let mut at = to;
    let mut total = 0.0;
    for _ in 0..=segs.len() {
        if same(at, from) {
            return Some(total);
        }
        let s = segs.iter().find(|s| same(s.b, at))?;
        total += s.len();
        at = s.a;
    }
    None
}

/// The notes of the layout for the plan.
pub fn notes(lay: &Layout, wall: f64, r_foot: f64, entry: f64) -> Vec<String> {
    let sizes: Vec<String> = lay.runner_mm.iter().map(|d| format!("{d:.2}")).collect();
    let flow = lay.flow_mm.first().copied().unwrap_or(0.0);
    let mut out = vec![
        format!(
            "MOLD-RUNNER: {} cavities in an {} layout, the sprue in the middle; {flow:.1} mm of runner from the sprue to each gate (natural balance, Campo; Gastrow). Runner {} mm from the gate toward the sprue: the last runner is the {wall:.2} mm wall + 1.0 mm, at least 2.0 mm (Campo), x 2^(1/3) before each split (Jones), rounded up to a ball end mill.",
            lay.cavities,
            lay.kind,
            sizes.join(" then ")
        ),
        "MOLD-RUNNER: a naturally balanced runner can still fill the cavities unevenly (Gastrow, Fig. 1.11): check with short shots, and balance by the runner sizes, not the gates (Jones).".into(),
        "MOLD-GATE: each cavity has one edge gate at the parting plane on its side that faces the sprue; MOLD-VENT: one vent at its far side. Move them if the last place to fill is elsewhere.".into(),
    ];
    let e = (lay.force_centre[0] - lay.sprue[0]).hypot(lay.force_centre[1] - lay.sprue[1]);
    if e > 0.01 {
        out.push(format!(
            "MOLD-CLAMP: the centre of the cavity forces is {e:.1} mm from the sprue (the part is not symmetric about its gates); Menges puts the sprue at that centre, so the mold may open on one side first."
        ));
    }
    let foot = 2.0 * r_foot;
    let need = lay.runner_mm.last().copied().unwrap_or(0.0) * 2f64.cbrt();
    if foot < need {
        out.push(format!(
            "MOLD-SPRUE: the sprue foot ({foot:.2} mm, entry {entry:.2} mm) is below the {need:.2} mm that two branches of the runner call for (Jones); a longer fixed half or a larger taper opens it"
        ));
    }
    out
}
