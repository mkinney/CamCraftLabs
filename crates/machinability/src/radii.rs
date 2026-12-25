//! Inside radii: below the smallest tool, and too deep for the tool that fits. A round along a floor
//! is told as a floor edge with the tool that makes it, and measured by the depth of the pocket
//! (CamCraftLabs#1287). Provenance: a rotating tool leaves its own radius in an inside corner
//! (machining texts, rules/MACH-SMALL-RADIUS.json, MACH-DEEP-RADIUS.json); the geometry is our own.

use crate::access::Access;
use crate::brep::Brep;
use crate::chamfers::ToolLine;
use crate::cyl::{self, CylGroup};
use crate::geom::{Mesh, len, sub};
use crate::rounds::{Fit, Kind, fit};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::Settings;
use crate::text::{f1, f2, faces_near, sentences, tr};

const SMALL: &str = "MACH-SMALL-RADIUS";
const DEEP: &str = "MACH-DEEP-RADIUS";

/// The findings, and one tool line for each radius of the floor edges that are no finding.
#[derive(Default)]
pub struct Radii {
    pub hits: Vec<Hit>,
    pub tools: Vec<ToolLine>,
    /// The faces of all floor edges.
    pub floor: Vec<usize>,
}

type Round = (CylGroup, Fit);

fn is_floor(r: &Round) -> bool {
    r.1.kind == Kind::FloorEdge
}

/// Inside radii (arcs that do not go round) against the smallest tool and the depth.
/// Arcs of one radius and kind that lie close together (the corners at one end of a slot) are one
/// finding.
pub fn check(
    rules: &Rules,
    brep: &Brep,
    mesh: &Mesh,
    acc: &Access,
    set: &[usize],
    s: &Settings,
) -> Radii {
    let mut clusters: Vec<Vec<Round>> = Vec::new();
    for g in cyl::groups(brep).into_iter().filter(|g| !g.is_hole()) {
        let r: Round = (g.clone(), fit(mesh, acc, set, s, &g));
        let near = |c: &Vec<Round>| {
            c.iter().any(|o| {
                is_floor(o) == is_floor(&r)
                    && (o.0.radius - g.radius).abs() < 1e-3
                    // The reach is a heuristic cut, and two corners that lie exactly on it
                    // (the snap-root parts: 3.0 mm apart at r 0.5) stay two findings, not one:
                    // a turn of the part moves the distance by a rounding error, so a distance
                    // at the cut, within that error, does not cluster (CamCraftLabs#1255).
                    && len(sub(o.0.centre, g.centre)) < 4.0 * g.radius + 1.0 - 1e-9
            })
        };
        match clusters.iter_mut().find(|c| near(c)) {
            Some(c) => c.push(r),
            None => clusters.push(vec![r]),
        }
    }
    let mut out = Radii::default();
    let mut plain: Vec<(f64, Vec<usize>)> = Vec::new();
    for c in &clusters {
        let found = findings(rules, c, s);
        let floor = c.iter().filter(|r| is_floor(r));
        out.floor.extend(floor.flat_map(|r| r.0.faces.clone()));
        if let ([], Some(first)) = (
            found.as_slice(),
            c.first().filter(|r| is_floor(r) && r.1.reached),
        ) {
            let r = first.0.radius;
            let ids = c.iter().flat_map(|g| g.0.faces.clone());
            match plain.iter_mut().find(|p| (p.0 - r).abs() < 1e-3) {
                Some(p) => p.1.extend(ids),
                None => plain.push((r, ids.collect())),
            }
        }
        out.hits.extend(found);
    }
    out.tools
        .extend(plain.into_iter().map(|(r, faces)| ToolLine {
            rule_id: DEEP.to_string(),
            text: tr!("corner.floor.tool", r = f2(r), faces = list(&faces)),
            faces,
        }));
    out
}

fn list(faces: &[usize]) -> String {
    let ids: Vec<String> = faces.iter().map(usize::to_string).collect();
    ids.join(", ")
}

/// The findings of one cluster.
fn findings(rules: &Rules, c: &[Round], s: &Settings) -> Vec<Hit> {
    let mut out = Vec::new();
    let Some(first) = c.first() else { return out };
    let (r, at, floor) = (first.0.radius, first.0.centre, is_floor(first));
    let ids: Vec<usize> = c.iter().flat_map(|g| g.0.faces.clone()).collect();
    let place = faces_near(&list(&ids), &p3(at));
    let tool = if floor {
        tr!("corner.floor.why", r = f2(r))
    } else {
        String::new()
    };
    if r < s.tool_min_radius - 1e-6 {
        let what = if floor {
            "corner.floor.what"
        } else {
            "corner.small.what"
        };
        out.push(hit(
            rules,
            HitSpec {
                rule: SMALL,
                severity: None,
                what: tr!(what, r = f2(r)),
                detail: place.clone(),
                measure: Some((
                    tr!("corner.small.measure", r = f2(r)),
                    tr!("corner.small.limit", r = s.tool_min_radius),
                )),
                extra: tool.clone(),
                faces: ids.clone(),
                at,
            },
        ));
    }
    let deeper = |a: Fit, b: Fit| if b.ratio() > a.ratio() { b } else { a };
    let f = c.iter().map(|g| g.1).fold(first.1, deeper);
    if f.too_deep(s) {
        let what = if floor {
            "corner.floor.deep"
        } else {
            "corner.deep.what"
        };
        let (d, depth) = (f1(f.tool), f1(f.depth));
        let reach = if !floor {
            tr!("corner.deep.why", d = d, depth = depth)
        } else if r < s.tool_min_radius - 1e-6 {
            tr!("corner.floor.ball", d = d, depth = depth)
        } else {
            tr!("corner.floor.room", d = d, depth = depth)
        };
        let thicker = if f.thicker {
            tr!("corner.floor.thicker")
        } else {
            String::new()
        };
        out.push(hit(
            rules,
            HitSpec {
                rule: DEEP,
                severity: None,
                what: tr!(what, r = f2(r), depth = f1(f.depth)),
                detail: place,
                measure: Some((
                    tr!("corner.deep.measure", ratio = f1(f.ratio())),
                    format!("{} x", s.max_depth_ratio),
                )),
                extra: sentences(&[tool, reach, thicker]),
                faces: ids,
                at,
            },
        ));
    }
    out
}
