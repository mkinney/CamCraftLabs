//! MACH-NEAR-TRAVEL (CamCraftLabs#278): points off as the part nears the machine travel, per
//! axis, and on Z the room left for the tool above the part and its workholding.
//! Provenance: our own rule and curve (docs/decisions/278-near-travel.md); sources in rules.json.

use crate::brep::Brep;
use crate::geom::{V, add, scale};
use crate::rules::{Hit, HitSpec, Rules, hit};
use crate::settings::{DEFAULT_TOOL_LENGTH, DEFAULT_WORKHOLDING, Settings, z_default};
use crate::text::{f0, f1, tr};
use serde::Serialize;

pub const RULE: &str = "MACH-NEAR-TRAVEL";

/// Share of an axis that a part may use before points come off. At 100 % and more the
/// finding costs the full weight of a `costly` rule; between the two the points grow in a
/// straight line (decision 278).
pub const THRESHOLD: f64 = 0.7;

/// The part in the machine, for the envelope drawing of the page and for the rule.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Envelope {
    /// Machine travel X, Y, Z in mm.
    pub travel: V,
    /// Part size along the machine X, Y, Z in mm (the part as modelled, Z up, or with the side up that
    /// the tool comes from; X and Y are swapped when it lies a quarter round on the table).
    pub part: V,
    /// True when the part is turned a quarter turn about Z to use less of X and Y.
    pub turned: bool,
    /// Workholding (vise or fixture) height under the part, in mm.
    pub workholding: f64,
    /// Tool and holder length below the spindle, in mm.
    pub tool: f64,
    /// Z used: part height + workholding + tool and holder, in mm.
    pub z_used: f64,
    /// Room left above the part for the tool and holder, in mm (Z travel - part - workholding).
    pub z_room: f64,
    /// Share of each axis used (Z: `z_used` / Z travel).
    pub share: V,
    /// The share past which points come off.
    pub threshold: f64,
    /// Axes whose share is past the threshold (the ones the drawing marks).
    pub tight: [bool; 3],
}

/// Points off for one axis at `share`: 0 up to the threshold, the full `weight` at 100 %.
pub fn points(share: f64, weight: f64) -> f64 {
    ((share - THRESHOLD) / (1.0 - THRESHOLD)).clamp(0.0, 1.0) * weight
}

/// The size of the part as it stands in the machine: the side that the tool comes from is up
/// (CamCraftLabs#1642). With sides that are not opposite, each setup has its own height, and the part
/// counts as it lies in the file.
fn standing(size: V, directions: &[V]) -> V {
    let along = |k: usize| directions.iter().all(|d| d[k].abs() > 1.0 - 1e-9);
    match directions {
        [] => size,
        _ if along(0) => [size[2], size[1], size[0]],
        _ if along(1) => [size[0], size[2], size[1]],
        _ => size,
    }
}

/// The part in the machine, or None when no travel is given, or when a travel is not a length
/// above 0 (the shares would divide by it; the CLI, MCP and page refuse such a travel).
pub fn envelope(size: V, s: &Settings) -> Option<Envelope> {
    let travel = s
        .travel
        .filter(|t| t.iter().all(|x| x.is_finite() && *x > 0.0))?;
    let size = standing(size, &s.directions);
    let share_of = |p: V| [p[0] / travel[0], p[1] / travel[1]];
    let straight = share_of(size);
    let quarter = share_of([size[1], size[0], size[2]]);
    let worst = |a: [f64; 2]| a[0].max(a[1]);
    let turned = worst(quarter) + 1e-9 < worst(straight);
    let part = if turned {
        [size[1], size[0], size[2]]
    } else {
        size
    };
    let workholding = s
        .workholding_height
        .unwrap_or_else(|| z_default(DEFAULT_WORKHOLDING, travel[2]));
    let tool = s
        .tool_length
        .unwrap_or_else(|| z_default(DEFAULT_TOOL_LENGTH, travel[2]));
    let z_used = part[2] + workholding + tool;
    let share = [part[0] / travel[0], part[1] / travel[1], z_used / travel[2]];
    Some(Envelope {
        travel,
        part,
        turned,
        workholding,
        tool,
        z_used,
        z_room: travel[2] - part[2] - workholding,
        share,
        threshold: THRESHOLD,
        tight: share.map(|x| x > THRESHOLD),
    })
}

/// The envelope as the page draws it: when MACH-TRAVEL fired, MACH-NEAR-TRAVEL takes no points,
/// so no axis is marked tight (the drawing's costly colour means "points come off here").
pub fn drawn(size: V, s: &Settings, travel_failed: bool) -> Option<Envelope> {
    let mut e = envelope(size, s)?;
    if travel_failed {
        e.tight = [false; 3];
    }
    Some(e)
}

const AXES: [&str; 3] = ["X", "Y", "Z"];

/// A share in percent, without the sign.
fn pct(x: f64) -> String {
    f0(x * 100.0)
}

/// Where a finding is: the axis `k` of the machine, and that the part is turned on the table.
fn place(k: usize, turned: bool) -> String {
    let id = if turned { "near.at_turned" } else { "near.at" };
    tr!(id, axis = AXES[k])
}

/// The axis of a finding of this rule, from its location: the one whose [`place`] it is.
pub fn axis_of(detail: Option<&str>) -> Option<usize> {
    let d = detail?;
    (0..AXES.len()).find(|&k| [false, true].iter().any(|&turned| place(k, turned) == d))
}

/// One finding for each axis past the threshold, with its own points. None when the part does
/// not fit the travel at all: MACH-TRAVEL says that.
pub fn check(rules: &Rules, brep: &Brep, s: &Settings, travel_failed: bool) -> Vec<Hit> {
    let (lo, hi) = brep.bbox();
    let size = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    let Some(e) = envelope(size, s) else {
        return Vec::new();
    };
    if travel_failed {
        return Vec::new();
    }
    let weight = rules.weights.costly;
    let at = scale(add(lo, hi), 0.5);
    let mut out = Vec::new();
    for (k, axis) in AXES.iter().enumerate().take(2) {
        if !e.tight[k] {
            continue;
        }
        let what = tr!(
            "near.what",
            axis = *axis,
            used = f0(e.part[k]),
            travel = f0(e.travel[k]),
            percent = pct(e.share[k])
        );
        out.push(one(rules, &e, k, (what, String::new()), at, weight));
    }
    if e.tight[2] {
        let left = e.z_room - e.tool;
        let (used, travel, percent) = (f0(e.z_used), f0(e.travel[2]), pct(e.share[2]));
        let tool = f0(e.tool);
        let what = if e.z_room < 0.0 {
            tr!(
                "near.z.past.what",
                used = used,
                travel = travel,
                percent = percent,
                past = f0(-e.z_room),
                tool = tool
            )
        } else {
            let (id, by) = if left >= 0.0 {
                ("near.z.more.what", left)
            } else {
                ("near.z.short.what", -left)
            };
            tr!(
                id,
                used = used,
                travel = travel,
                percent = percent,
                room = f0(e.z_room),
                by = f0(by),
                tool = tool
            )
        };
        let extra = tr!(
            "near.z.why",
            part = f0(e.part[2]),
            workholding = f0(e.workholding),
            tool = tool
        );
        out.push(one(rules, &e, 2, (what, extra), at, weight));
    }
    out
}

/// The finding of axis `k` with its `what` and the numbers for its reason.
fn one(
    rules: &Rules,
    e: &Envelope,
    k: usize,
    (what, extra): (String, String),
    at: V,
    weight: f64,
) -> Hit {
    let measured = if k == 2 { e.z_used } else { e.part[k] };
    let mut h = hit(
        rules,
        HitSpec {
            rule: RULE,
            severity: None,
            what,
            detail: place(k, e.turned),
            measure: Some((
                tr!(
                    "near.measure",
                    used = f1(measured),
                    percent = pct(e.share[k])
                ),
                tr!(
                    "near.limit",
                    limit = f1(e.threshold * e.travel[k]),
                    percent = pct(e.threshold),
                    travel = f1(e.travel[k])
                ),
            )),
            extra,
            faces: Vec::new(),
            at,
        },
    );
    h.points = Some(points(e.share[k], weight));
    h
}

#[cfg(test)]
#[path = "near_tests.rs"]
mod tests;
