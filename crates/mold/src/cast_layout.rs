//! The sizing steps of the gravity mold of `mold make` (CamCraftLabs#235): choke, runner and
//! heights settled together, the ingates, the risers on the thick sections and the crucible to
//! check the melt against. `cast_make` places the solids. Provenance: our own code; the limits
//! are in data/mold/rules.json, the choices that no source gives are named where they are made
//! and in docs/decisions/235-mold-casting.md.

use crate::cast::CastFacts;
use crate::cast_feed::{self, Choke};
use crate::cast_findings::{Crucible, FeedCheck};
use crate::cast_junction::Contact;
use crate::data::Row;
use crate::fit::MM_PER_IN;
use crate::make::{Cut, MakeSettings};
use crate::rules::Rules;
use crate::shape::Shape;
use machinability::geom::{V, add, scale, sub};
use serde::Serialize;

/// A vent's depth, mm. No source gives a vent size for a metal mold (CAST-VENT: "No vent size
/// was found"), so this is our own choice, said in the plan's notes.
pub const VENT_DEPTH_MM: f64 = 0.1;

/// The gravity feed system of the plan.
#[derive(Debug, Clone, Serialize)]
pub struct CastPlan {
    pub process: String,
    pub choke: Choke,
    /// The casting's weight in lb (the scaled part).
    pub weight_lb: f64,
    /// The head H for the choke, in in: from the surface of the full basin down to the choke.
    pub sprue_height_in: f64,
    /// Ingates: how many, each one's thickness and width, mm.
    pub gates: usize,
    pub gate_mm: [f64; 2],
    pub feed: FeedCheck,
}

/// The settled choke and runner, in the scaled frame: runner side `h` and choke area `a` (mm,
/// mm2), the height of the choke (the runner's top) and of the mold's top.
pub struct Layout {
    pub h: f64,
    pub a: f64,
    pub choke: Choke,
    pub z_choke: f64,
    pub z_t: f64,
    pub sprue_h_in: f64,
}

/// Choke, runner and heights sized together: the head sets the choke, the choke the runner
/// (CAST-GATING 1:2), the runner the height of the choke (two thirds of it above the parting
/// plane `p`, Chastain p. 84). The mold's top is at least `top`, and high enough for the basin
/// over a sprue of the block's steel (MOLD-BLOCK). A few rounds settle it.
pub fn layout(
    rules: &Rules,
    metal: (&str, &Row),
    weight_lb: f64,
    thinnest_in: f64,
    p: f64,
    top: f64,
) -> Result<Layout, String> {
    let steel = rules.limit("MOLD-BLOCK", "sprue_steel_mm")?;
    let basin = rules.limit("CAST-BASIN", "depth_in")? * MM_PER_IN;
    let cope = rules.limit("CAST-GATING", "runner_cope_thirds")? / 3.0;
    let heights = |h: f64| {
        let z_choke = p + cope * h;
        (z_choke, top.max(z_choke + steel + basin))
    };
    let mut h = 10.0;
    for _ in 0..50 {
        let (z_choke, z_t) = heights(h);
        let sprue_h_in = (z_t - z_choke) / MM_PER_IN;
        let choke = cast_feed::choke(rules, metal, weight_lb, thinnest_in, sprue_h_in)?;
        let h_new = cast_feed::runner_side_mm(rules, choke.area_in2)?;
        if (h_new - h).abs() < 1e-6 {
            return Ok(Layout {
                h: h_new,
                a: choke.area_in2 * MM_PER_IN * MM_PER_IN,
                choke,
                z_choke,
                z_t,
                sprue_h_in,
            });
        }
        h = h_new;
    }
    Err("mold make: the choke and runner did not settle".into())
}

/// The X where the part's surface is first met going +X along Y = y, Z = z (unscaled frame).
pub fn part_edge_x(tris: &[crate::mesh::Tri], lo: f64, hi: f64, y: f64, z: f64) -> Option<f64> {
    let n = ((hi - lo) / 0.05).ceil() as usize;
    (0..=n)
        .map(|i| lo + i as f64 * 0.05)
        .find(|x| crate::make_checks::inside(tris, [*x, y, z]))
}

/// Where the part's -X side stands at Y = y (unscaled frame): the X of its foot, met going +X
/// just above the parting plane `p`, and how high the part stands above `p` there (straight up,
/// 0.5 mm inside the foot). An ingate no thicker than that enters the side and lies over no other
/// face of the part.
pub fn side_at(tris: &[crate::mesh::Tri], lo: V, hi: V, y: f64, p: f64) -> Option<(f64, f64)> {
    const STEP: f64 = 0.05;
    let z0 = p + STEP;
    let x = part_edge_x(tris, lo[0], hi[0], y, z0)?;
    let xi = (x + 0.5).min((x + hi[0]) / 2.0);
    let n = ((hi[2] - z0) / STEP).ceil() as usize;
    let top = (0..=n)
        .map(|i| z0 + i as f64 * STEP)
        .take_while(|z| crate::make_checks::inside(tris, [xi, y, *z]))
        .last()?;
    Some((x, top - p))
}

/// The ingates: their Y positions, width and thickness, and the X where each ends (0.5 mm into
/// the part's -X side), mm.
pub struct Gates {
    pub ys: Vec<f64>,
    pub width: f64,
    pub thick: f64,
    pub ends: Vec<f64>,
}

/// The least ingate thickness, mm: below it the part's -X side is too low for an ingate.
pub const GATE_MIN_MM: f64 = 0.5;

/// Ingates off the top of the runner, from the parting plane up, together 5 x the choke
/// (CAST-GATING): two at the quarter points of the part's width when they fit in a third of it
/// each, else one in the middle up to 0.9 of the width (our own layout choices). `side(y)` gives
/// the -X side at Y = y (scaled): its foot's X and its height. Each ingate is no thicker than the
/// side under all its width, so it enters the side and is not cut over the part's top. A side too
/// small for 5 x the choke gives the CAST-GATING finding.
pub fn gates(
    rules: &Rules,
    a: f64,
    h: f64,
    clo: V,
    chi: V,
    side: &dyn Fn(f64) -> Option<(f64, f64)>,
) -> Result<Gates, String> {
    let need = rules.limit("CAST-GATING", "permanent_gate_ratio")? * a;
    let width = chi[1] - clo[1];
    let cy = (clo[1] + chi[1]) / 2.0;
    let g0 = 2.0 * h / 3.0;
    // The side under a gate of width `w` at `y`: its furthest foot and its least height, over
    // nine points across the gate.
    let under = |y: f64, w: f64| -> Option<(f64, f64)> {
        (0..9)
            .map(|i| side(y - w / 2.0 + w * i as f64 / 8.0))
            .try_fold((f64::MIN, f64::MAX), |(x, t), s| {
                s.map(|(sx, st)| (x.max(sx), t.min(st)))
            })
    };
    let two = [cy - width / 4.0, cy + width / 4.0];
    let pair = two
        .iter()
        .map(|y| side(*y).map(|s| s.1))
        .try_fold(f64::MAX, |m, t| t.map(|t| m.min(t)));
    let fit = pair.and_then(|t| {
        let gt = g0.min(t);
        let gw = need / (2.0 * gt);
        (gw <= width / 3.0).then_some(())?;
        let u: Vec<(f64, f64)> = two.iter().map(|y| under(*y, gw)).collect::<Option<_>>()?;
        let thick = u.iter().fold(gt, |m, s| m.min(s.1));
        Some(Gates {
            ys: two.to_vec(),
            width: gw,
            thick,
            ends: u.iter().map(|s| s.0 + 0.5).collect(),
        })
    });
    let g = match fit {
        Some(g) => g,
        None => {
            let no_side =
                || format!("mold make: no -X side of the part at Y {cy:.2} for the ingate");
            let tall = side(cy).ok_or_else(no_side)?.1;
            let gt = g0.min(tall);
            let gw = (need / gt.max(GATE_MIN_MM)).min(0.9 * width);
            let (x, t) = under(cy, gw).ok_or_else(no_side)?;
            Gates {
                ys: vec![cy],
                width: gw,
                thick: (need / gw).min(tall).max(gt).min(t),
                ends: vec![x + 0.5],
            }
        }
    };
    if g.thick < GATE_MIN_MM {
        return Err(format!(
            "mold make: the part's -X side stands only {:.2} mm above the parting plane where the ingate enters; an ingate needs {GATE_MIN_MM} mm",
            g.thick
        ));
    }
    Ok(g)
}

/// An open riser: where it stands on the part (scaled), its diameter and height, mm.
pub type Riser = (V, f64, f64);

/// Open risers on the thick sections, up to the mold's top `z_t`, each with 1.2 x the modulus
/// of the section it feeds (CAST-RISER): the larger of the casting's (volume over area) and half
/// the section (a plate's; our own reading), scaled by `k`. Returns them and the largest
/// modulus fed.
pub fn risers(
    rules: &Rules,
    facts: &CastFacts,
    k: f64,
    sc: &dyn Fn(V) -> V,
    z_t: f64,
) -> Result<(Vec<Riser>, f64), String> {
    let mr = rules.limit("CAST-RISER", "modulus_ratio")?;
    let mut out = Vec::new();
    let mut modulus = facts.modulus_mm * k;
    for f in facts.feeders.iter().filter(|f| !f.faces.is_empty()) {
        let at = sc(f.at);
        let mc = facts.modulus_mm.max(f.section / 2.0) * k;
        modulus = modulus.max(mc);
        let hr = z_t - at[2];
        let d = cast_feed::riser_diameter(mr * mc, hr).ok_or(format!(
            "mold make: the riser at {} cannot reach a modulus of {:.2} mm under the mold's top",
            crate::hit::p3(at),
            mr * mc
        ))?;
        out.push((at, d, hr));
    }
    Ok((out, modulus))
}

/// Where the risers and the ingates meet the part, in the part's own frame: the mold's frame is
/// the part scaled by `k` about `origin`. An ingate ends 0.5 mm inside the part's -X side.
pub fn contacts(risers: &[Riser], g: &Gates, (origin, k): (V, f64)) -> Vec<Contact> {
    let back = |q: V| add(origin, scale(sub(q, origin), 1.0 / k));
    let risers = risers.iter().map(|(at, d, _)| Contact {
        name: "riser",
        at: back(*at),
        into: [0.0, 0.0, -1.0],
        across: [1.0, 0.0, 0.0],
        width: d / k,
    });
    let gates = g.ys.iter().zip(&g.ends).map(|(y, end)| Contact {
        name: "ingate",
        at: back([end - 0.5, *y, origin[2] + g.thick / 2.0]),
        into: [1.0, 0.0, 0.0],
        across: if g.thick <= g.width {
            [0.0, 0.0, 1.0]
        } else {
            [0.0, 1.0, 0.0]
        },
        width: g.thick.min(g.width) / k,
    });
    risers.chain(gates).collect()
}

/// The volume of the feed system: sprue, well, runners, ingates and risers, mm3.
pub fn feed_volume(cuts: &[Cut]) -> f64 {
    let feed = [
        "CAST-SPRUE",
        "CAST-WELL",
        "CAST-GATING",
        "CAST-RUNNER-END",
        "CAST-RISER",
    ];
    cuts.iter()
        .filter(|c| feed.contains(&c.rule.as_str()))
        .map(|c| c.shape.volume() + c.start.as_ref().map_or(0.0, Shape::volume))
        .sum()
}

/// The shrinkage in per cent: the one given, or the middle of the metal's (CAST-SHRINK).
pub fn shrink(given: Option<f64>, metal: (&str, &Row)) -> Result<f64, String> {
    match given {
        Some(x) if x.is_finite() && (0.0..10.0).contains(&x) => Ok(x),
        Some(x) => Err(format!(
            "mold make: shrinkage {x} % is not between 0 and 10"
        )),
        None => crate::cast_part::shrink_pct(metal.1)
            .map(|(x, _)| x)
            .ok_or(format!("mold make: no shrinkage for {}", metal.0)),
    }
}

/// The crucible of the settings, if any.
pub fn crucible(s: &MakeSettings) -> Result<Option<Crucible>, String> {
    match (&s.crucible, s.crucible_cm3) {
        (Some(_), Some(_)) => Err("mold make: give --crucible or --crucible-cm3, not both".into()),
        (Some(id), None) => Ok(Some(Crucible::Row(id.trim().to_ascii_lowercase()))),
        (None, Some(c)) if c.is_finite() && c > 0.0 => Ok(Some(Crucible::Cm3(c))),
        (None, Some(c)) => Err(format!("mold make: crucible volume {c} cm3 is not above 0")),
        (None, None) => Ok(None),
    }
}

/// The notes of a gravity plan: how the choke was sized and the choices that no source gives.
pub fn notes(lay: &Layout, g: &Gates, basin: [f64; 2], vent_width: f64) -> Vec<String> {
    vec![
        format!(
            "CAST-SPRUE: choke {:.1} mm2 ({:.3} in2): {}",
            lay.a, lay.choke.area_in2, lay.choke.how
        ),
        format!(
            "CAST-GATING: runner {:.2} mm square, two thirds above the parting plane; {} ingate(s) {:.2} mm wide and {:.2} mm thick off its top, each as long as the runner is deep (our own choice)",
            lay.h,
            g.ys.len(),
            g.width,
            g.thick
        ),
        format!(
            "CAST-BASIN: {:.1} mm deep, {:.1} mm square in plan (the plan size is our own choice); the sprue stands at its +X side",
            basin[0], basin[1]
        ),
        format!(
            "CAST-VENT: no source gives a vent size, so the vents are {VENT_DEPTH_MM} mm deep and {vent_width} mm wide (MOLD-VENT width): our own choice, check them; the open risers vent too"
        ),
        "Gravity: MOLD-SHOT, MOLD-CLAMP and the injection flow do not apply; the pour is checked by CAST-MELT. No ejector pins: the casting is taken out by hand.".into(),
    ]
}
