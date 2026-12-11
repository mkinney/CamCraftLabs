//! MACH-NEAR-TRAVEL (CamCraftLabs#278): points off as the part nears the machine travel, per
//! axis, and on Z the room left for the tool above the part and its workholding.
//! Provenance: our own rule and curve (docs/decisions/278-near-travel.md); sources in rules.json.

use crate::brep::Brep;
use crate::geom::{V, add, scale};
use crate::rules::{Hit, HitSpec, Rules, hit};
use crate::settings::{DEFAULT_TOOL_LENGTH, DEFAULT_WORKHOLDING, Settings, z_default};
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
    /// Part size along the machine X, Y, Z in mm (the part as modelled, Z up; X and Y are
    /// swapped when the part is turned a quarter turn on the table).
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

/// The part in the machine, or None when no travel is given, or when a travel is not a length
/// above 0 (the shares would divide by it; the CLI, MCP and page refuse such a travel).
pub fn envelope(size: V, s: &Settings) -> Option<Envelope> {
    let travel = s
        .travel
        .filter(|t| t.iter().all(|x| x.is_finite() && *x > 0.0))?;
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

fn pct(x: f64) -> String {
    format!("{:.0}%", x * 100.0)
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
    let turned = if e.turned {
        ", part turned a quarter turn on the table"
    } else {
        ""
    };
    let mut out = Vec::new();
    for (k, axis) in ["X", "Y"].iter().enumerate() {
        if !e.tight[k] {
            continue;
        }
        let what = format!(
            "{axis}: {:.0} of {:.0} mm, {}",
            e.part[k],
            e.travel[k],
            pct(e.share[k])
        );
        out.push(one(rules, &e, k, what, String::new(), turned, at, weight));
    }
    if e.tight[2] {
        let left = e.z_room - e.tool;
        let what = if e.z_room < 0.0 {
            format!(
                "Z: {:.0} of {:.0} mm, {}; the part on its workholding is already {:.0} mm past the Z travel, with no room for the {:.0} mm tool and holder",
                e.z_used,
                e.travel[2],
                pct(e.share[2]),
                -e.z_room,
                e.tool
            )
        } else if left >= 0.0 {
            format!(
                "Z: {:.0} of {:.0} mm, {}; {:.0} mm left above the part for the tool, {:.0} mm more than the {:.0} mm tool and holder",
                e.z_used,
                e.travel[2],
                pct(e.share[2]),
                e.z_room,
                left,
                e.tool
            )
        } else {
            format!(
                "Z: {:.0} of {:.0} mm, {}; {:.0} mm left above the part for the tool, {:.0} mm short of the {:.0} mm tool and holder",
                e.z_used,
                e.travel[2],
                pct(e.share[2]),
                e.z_room,
                -left,
                e.tool
            )
        };
        let extra = format!(
            "Z used: part {:.0} mm + workholding {:.0} mm + tool and holder {:.0} mm.",
            e.part[2], e.workholding, e.tool
        );
        out.push(one(rules, &e, 2, what, extra, turned, at, weight));
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn one(
    rules: &Rules,
    e: &Envelope,
    k: usize,
    what: String,
    extra: String,
    turned: &str,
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
            detail: format!("whole part, {} axis{turned}", ["X", "Y", "Z"][k]),
            measure: Some((
                format!("{measured:.1} mm ({})", pct(e.share[k])),
                format!(
                    "{:.1} mm ({} of {:.1} mm)",
                    e.threshold * e.travel[k],
                    pct(e.threshold),
                    e.travel[k]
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
mod tests {
    use super::*;

    fn with(travel: V, workholding: f64, tool: f64) -> Settings {
        Settings {
            travel: Some(travel),
            workholding_height: Some(workholding),
            tool_length: Some(tool),
            ..Settings::default()
        }
    }

    #[test]
    fn the_z_defaults_take_at_most_a_quarter_of_a_short_z_each() {
        // a router with 152 mm of Z: 38 mm vise and 38 mm tool, not 100 + 100 (more than Z)
        let short = Settings {
            travel: Some([800.0, 800.0, 152.0]),
            ..Settings::default()
        };
        let Some(e) = envelope([300.0, 300.0, 2.0], &short) else {
            panic!("envelope")
        };
        assert_eq!((e.workholding, e.tool), (38.0, 38.0));
        assert_eq!(e.tight, [false, false, false], "a 2 mm plate: {e:?}");
        // a mill with 500 mm of Z keeps the 100 mm defaults
        let tall = Settings {
            travel: Some([800.0, 800.0, 500.0]),
            ..Settings::default()
        };
        let Some(e) = envelope([10.0, 10.0, 10.0], &tall) else {
            panic!("envelope")
        };
        assert_eq!((e.workholding, e.tool), (100.0, 100.0));
        // given values are used as given, also on a short Z
        let Some(e) = envelope(
            [10.0, 10.0, 10.0],
            &with([800.0, 800.0, 152.0], 100.0, 100.0),
        ) else {
            panic!("envelope")
        };
        assert_eq!((e.workholding, e.tool), (100.0, 100.0));
    }

    #[test]
    fn points_start_at_the_threshold_and_reach_the_weight_at_the_full_travel() {
        assert_eq!(points(0.5, 8.0), 0.0);
        assert_eq!(points(THRESHOLD, 8.0), 0.0);
        assert!((points(0.9, 8.0) - 8.0 * 2.0 / 3.0).abs() < 1e-9);
        assert_eq!(points(1.0, 8.0), 8.0);
        assert_eq!(points(1.3, 8.0), 8.0, "capped at the weight");
    }

    #[test]
    fn no_travel_no_envelope() {
        assert_eq!(envelope([10.0, 10.0, 10.0], &Settings::default()), None);
    }

    #[test]
    fn a_travel_of_zero_gives_no_envelope_and_no_endless_share() {
        for bad in [0.0, -5.0, f64::NAN, f64::INFINITY] {
            let s = with([500.0, 500.0, bad], 10.0, 10.0);
            assert_eq!(envelope([10.0, 10.0, 10.0], &s), None, "Z travel {bad}");
            assert_eq!(drawn([10.0, 10.0, 10.0], &s, true), None, "Z travel {bad}");
        }
    }

    #[test]
    fn the_part_is_turned_when_that_uses_less_of_x_and_y() {
        // 90 x 30 on a 100 x 60 table: straight uses 90 % of X; turned, 30 % of X and 150 % of Y
        let e = envelope([90.0, 30.0, 10.0], &with([100.0, 60.0, 500.0], 0.0, 0.0));
        assert!(e.as_ref().is_some_and(|e| !e.turned), "{e:?}");
        // 50 x 90 on a 100 x 60 table: turned it uses 90 % of X and 83 % of Y, not 150 % of Y
        let e = envelope([50.0, 90.0, 10.0], &with([100.0, 60.0, 500.0], 0.0, 0.0));
        let Some(e) = e else { panic!("envelope") };
        assert!(e.turned);
        assert_eq!(e.part, [90.0, 50.0, 10.0]);
        assert_eq!(e.tight, [true, true, false]);
    }

    #[test]
    fn z_counts_the_part_the_workholding_and_the_tool() {
        let e = envelope(
            [10.0, 10.0, 120.0],
            &with([500.0, 500.0, 300.0], 60.0, 100.0),
        );
        let Some(e) = e else { panic!("envelope") };
        assert_eq!(e.z_used, 280.0);
        assert_eq!(e.z_room, 120.0, "300 - 120 - 60 left above the part");
        assert!((e.share[2] - 280.0 / 300.0).abs() < 1e-12);
        assert_eq!(e.tight, [false, false, true]);
    }
}
