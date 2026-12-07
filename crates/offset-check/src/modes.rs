//! The comparisons of a catalog case, one for each `mode` of the case file:
//! the closed loops of each Z level (`loops`), every cutting move on a
//! reference loop (`on`, for contours with tabs), on one of the rings at each
//! stepover (`rings`, for offset-ring finishing), and no move outside the
//! region (`inside`, for adaptive and trochoidal passes). Source: our own
//! design (CamCraftLabs#24).

use crate::camproj::Op;
use crate::cases::{CaseFile, CatalogCase};
use crate::compare::{Diff, compare};
use crate::coverage::{self, Gouge};
use crate::geom::{Loop, P2};
use crate::offset::{Reference, Region};
use crate::paths::{self, Air, Worst};
use crate::run::{describe, picture, tol};

/// What one comparison found: the numbers, one line for each disagreement,
/// and a picture of the first one.
#[derive(Default)]
pub(crate) struct Found {
    pub(crate) worst: f64,
    pub(crate) details: Vec<String>,
    pub(crate) svg: Option<(String, String)>,
    pub(crate) ok: bool,
    pub(crate) note: String,
}

pub(crate) fn loops_mode(
    f: &CaseFile,
    c: &CatalogCase,
    op: &Op,
    reg: &Region,
    refs: &[(Reference, Vec<Loop>)],
) -> Result<Found, String> {
    if op.levels.is_empty() {
        return Err("the operation has no closed feed loop".into());
    }
    // One closed loop for each chain of feed moves (see camproj.rs): the
    // loops at one Z level together are CamCraft's path for that level.
    let mut by_z: Vec<(f64, Vec<Loop>)> = Vec::new();
    for (z, lp) in &op.levels {
        match by_z.iter_mut().find(|(y, _)| y == z) {
            Some((_, v)) => v.push(lp.clone()),
            None => by_z.push((*z, vec![lp.clone()])),
        }
    }
    let mut fd = Found {
        ok: true,
        note: format!("{} Z levels", by_z.len()),
        ..Found::default()
    };
    for (z, cand) in &by_z {
        for (r, loops) in refs {
            let mut d: Diff = compare(loops, cand, &tol(f));
            if c.direction_free {
                d.pairs.iter_mut().for_each(|p| p.reversed = false);
            }
            fd.worst = fd.worst.max(d.worst());
            if !d.agrees(&tol(f)) {
                fd.ok = false;
                fd.details
                    .extend(describe(&d, r.name(), &format!("CamCraft at Z {z}")));
                fd.svg.get_or_insert_with(|| {
                    picture(&c.name, reg, (r.name(), loops), ("CamCraft", cand), &d)
                });
            }
        }
    }
    Ok(fd)
}

fn open_picture(
    c: &CatalogCase,
    reg: &Region,
    r: Reference,
    l: &[Loop],
    at: Worst,
    ch: &[Loop],
) -> (String, String) {
    use crate::svg::{Layer, render};
    let bound: Vec<Loop> = std::iter::once(reg.outer.clone())
        .chain(reg.holes.iter().cloned())
        .collect();
    let layer = |label, colour, dashed, loops, closed| Layer {
        label,
        colour,
        dashed,
        loops,
        closed,
    };
    let layers = [
        layer("boundary", "#888", true, &bound[..], true),
        layer(r.name(), "#0072b2", false, l, true),
        layer("CamCraft", "#d55e00", true, ch, false),
    ];
    (
        format!("{}.svg", c.name.replace(['/', ' '], "-")),
        render(&c.name, &layers, Some((at.at, at.dist))),
    )
}

/// A thin sample of the chains for a picture: all of a few, the worst kept.
fn picture_chains(op: &Op) -> Vec<Loop> {
    op.chains
        .iter()
        .take(60)
        .map(|ch| ch.moves.iter().flatten().copied().collect::<Vec<P2>>())
        .collect()
}

/// What keeps a comparison honest at the ends of a path: the air beyond an
/// open side, and the gouge test for leads.
#[derive(Clone, Copy)]
pub(crate) struct Guard<'a> {
    pub(crate) air: Option<Air>,
    pub(crate) gouge: Option<&'a Gouge>,
}

/// The share of each ring that a `rings` case wants cut when the case file
/// says nothing: the rest allows for the links between rings and the leads.
const RING_COVERAGE: f64 = 0.9;

/// `on` and `rings`: each cutting chain, lead-in and lead-out cut off, lies
/// on the reference loops. In `rings` mode each ring is also cut.
pub(crate) fn on_mode(
    f: &CaseFile,
    c: &CatalogCase,
    op: &Op,
    reg: &Region,
    refs: &[(Reference, Vec<Loop>)],
    link_max: f64,
    guard: Guard,
) -> Found {
    let Guard { air, gouge } = guard;
    let (t, d) = (f.tolerance.hausdorff, f.tolerance.density);
    let lead = c.max_lead_moves.unwrap_or(2);
    let rings = c.mode == "rings";
    let mut fd = Found {
        ok: !op.chains.is_empty(),
        ..Found::default()
    };
    if op.chains.is_empty() {
        fd.details
            .push("the operation has no cutting move at one Z".into());
    }
    let (mut cut, mut cut_links, mut in_air) = (0, 0, 0);
    let mut covers = Vec::new();
    for (r, loops) in refs {
        let mut by_z: Vec<(f64, Vec<Vec<P2>>)> = Vec::new();
        for ch in &op.chains {
            let ground: Vec<Vec<P2>> = ch
                .moves
                .iter()
                .filter(|m| !air.is_some_and(|a| a.has(m)))
                .cloned()
                .collect();
            in_air += ch.moves.len() - ground.len();
            let kept = paths::cut_leads(&ground, loops, t, d, lead, gouge);
            cut += ground.len() - kept.len();
            let (polys, links) = paths::without_links(kept, loops, t, d, link_max);
            cut_links += links;
            if rings || c.min_coverage.is_some() {
                let own: Vec<Vec<P2>> = polys.iter().map(|p| p.to_vec()).collect();
                match by_z.iter_mut().find(|(z, _)| *z == ch.z) {
                    Some((_, v)) => v.extend(own),
                    None => by_z.push((ch.z, own)),
                }
            }
            let w = paths::off_reference(&polys, loops, d);
            fd.worst = fd.worst.max(w.dist);
            if polys.is_empty() || w.dist > t {
                fd.ok = false;
                fd.details.push(format!(
                    "{} chain of {} moves at Z {}: {:.4} mm from the {} reference at ({:.3}, {:.3})",
                    if polys.is_empty() { "a" } else { "the" },
                    ch.moves.len(),
                    ch.z,
                    w.dist,
                    r.name(),
                    w.at[0],
                    w.at[1]
                ));
                fd.svg
                    .get_or_insert_with(|| open_picture(c, reg, *r, loops, w, &picture_chains(op)));
            }
        }
        if rings {
            // Each ring is cut: a missing ring leaves the wall its stock.
            let min = c.min_coverage.unwrap_or(RING_COVERAGE);
            // Each Z level is judged on its own: a ring missing at one
            // step-down leaves the wall between two levels its stock.
            let mut lowest = 1.0_f64;
            for (z, own) in &by_z {
                let level: Vec<&[P2]> = own.iter().map(Vec::as_slice).collect();
                let each = coverage::coverage_each(loops, &level, t, 0.1, air);
                lowest = each.iter().copied().fold(lowest, f64::min);
                for (i, cv) in each.iter().enumerate().filter(|(_, cv)| **cv < min) {
                    fd.ok = false;
                    fd.details.push(format!(
                        "ring {} of {} of the {} reference is cut for {:.1}% of its length at Z {}; at least {:.0}% is needed",
                        i + 1,
                        each.len(),
                        r.name(),
                        cv * 100.0,
                        z,
                        min * 100.0
                    ));
                }
            }
            if by_z.is_empty() {
                fd.ok = false;
                fd.details.push(format!(
                    "no cut at any Z for the {} reference rings",
                    r.name()
                ));
                lowest = 0.0;
            }
            covers.push(format!("{} lowest ring {:.1}%", r.name(), lowest * 100.0));
        } else if let Some(min) = c.min_coverage {
            let best = by_z
                .iter()
                .map(|(_, p)| {
                    let v: Vec<&[P2]> = p.iter().map(Vec::as_slice).collect();
                    coverage::coverage(loops, &v, t, 0.1)
                })
                .fold(0.0, f64::max);
            covers.push(format!("{} {:.1}%", r.name(), best * 100.0));
            if best < min {
                fd.ok = false;
                fd.details.push(format!(
                    "no Z level covers {:.0}% of the {} reference; the best covers {:.1}%",
                    min * 100.0,
                    r.name(),
                    best * 100.0
                ));
            }
        }
    }
    fd.note = format!(
        "{} chains, {} lead moves cut off, {} ring links, {} moves in the air beyond an open side{}",
        op.chains.len(),
        cut / refs.len().max(1),
        cut_links / refs.len().max(1),
        in_air / refs.len().max(1),
        if covers.is_empty() {
            String::new()
        } else {
            format!(", coverage: {}", covers.join(", "))
        }
    );
    fd
}

/// `inside`: no cutting move leaves the region of the reference loops by
/// more than the tolerance; the reach is the largest distance from the
/// reference boundary to the nearest move.
pub(crate) fn inside_mode(
    f: &CaseFile,
    c: &CatalogCase,
    op: &Op,
    reg: &Region,
    refs: &[(Reference, Vec<Loop>)],
    air: Option<Air>,
) -> Found {
    let (t, d) = (f.tolerance.hausdorff, f.tolerance.density);
    // The passes stop one tool reach short of the model edge at an open end.
    let margin = op.tool_diameter / 2.0 + op.stock_to_leave;
    let polys: Vec<&[P2]> = op
        .chains
        .iter()
        .flat_map(|ch| ch.moves.iter().map(Vec::as_slice))
        .collect();
    let mut fd = Found {
        ok: !polys.is_empty(),
        ..Found::default()
    };
    if polys.is_empty() {
        fd.details
            .push("the operation has no cutting move at one Z".into());
    }
    let mut reaches = Vec::new();
    for (r, loops) in refs {
        let out = paths::outside_region(&polys, loops, d);
        fd.worst = fd.worst.max(out.dist);
        // An open end has no wall: the boundary in the air beyond it is left
        // out; the walls that remain are measured.
        let reach = paths::reach(loops, &polys, d.max(0.25), air, margin);
        reaches.push(format!("{} {:.3}", r.name(), reach.dist));
        let far = c.reach.is_some_and(|lim| reach.dist > lim);
        if out.dist > t || far {
            fd.ok = false;
            fd.details.push(if out.dist > t {
                format!(
                    "a move is {:.4} mm outside the {} region at ({:.3}, {:.3})",
                    out.dist,
                    r.name(),
                    out.at[0],
                    out.at[1]
                )
            } else {
                format!(
                    "no move comes within {:.3} mm of the {} boundary at ({:.3}, {:.3}); the limit is {:?}",
                    reach.dist,
                    r.name(),
                    reach.at[0],
                    reach.at[1],
                    c.reach
                )
            });
            fd.svg.get_or_insert_with(|| {
                open_picture(
                    c,
                    reg,
                    *r,
                    loops,
                    if out.dist > t { out } else { reach },
                    &picture_chains(op),
                )
            });
        }
    }
    fd.note = if reaches.is_empty() {
        format!("{} moves", polys.len())
    } else {
        format!("{} moves; reach {}", polys.len(), reaches.join(", "))
    };
    fd
}
