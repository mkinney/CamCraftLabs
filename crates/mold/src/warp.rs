//! MOLD-SHRINK-ANISO (CamCraftLabs#645): a fibre-filled resin shrinks less along the flow than
//! across it, but the cavity takes one scale factor, so a long part with a one-way flow warps.
//! The flow direction is an estimate from the part's long axis and the gates, not a fill study.
//! Provenance: our own code; the rule and its sources (Beaumont, Malloy) are in
//! data/mold/rules.json, the resin's shrinkage note (DARCOM-P 706-314) and the along-flow share
//! (Beaumont, PDF p. 42) in materials.json.

use crate::hit::{Hit, HitSpec, face_list, hit};
use crate::material::Material;
use crate::rules::Rules;
use findings::Severity;
use machinability::brep::Brep;
use machinability::geom::{V, add, cross, dot, scale, unit};

const RULE: &str = "MOLD-SHRINK-ANISO";

/// The lowest and highest projection of the part's points on `d`.
fn span(brep: &Brep, d: V) -> (f64, f64) {
    brep.faces
        .iter()
        .flat_map(|f| f.vertices.iter())
        .fold((f64::MAX, f64::MIN), |(lo, hi), v| {
            (lo.min(dot(*v, d)), hi.max(dot(*v, d)))
        })
}

/// The long axis of the part seen along the pull: at right angles to its narrowest width, so
/// that a turned part gives the same answer. Steps of 1 degree.
fn long_axis(brep: &Brep, pull: V) -> V {
    let helper = if pull[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = unit(cross(pull, helper));
    let w = cross(pull, u);
    let dir = |deg: u32| {
        let a = f64::from(deg).to_radians();
        add(scale(u, a.cos()), scale(w, a.sin()))
    };
    let width = |d: V| {
        let (lo, hi) = span(brep, d);
        hi - lo
    };
    let narrow = (0..180)
        .map(dir)
        .min_by(|a, b| width(*a).total_cmp(&width(*b)))
        .unwrap_or(u);
    unit(cross(pull, narrow))
}

/// The area of the convex outline of the points `p` (monotone chain).
fn hull_area(mut p: Vec<[f64; 2]>) -> f64 {
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let turn = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    let mut hull: Vec<[f64; 2]> = Vec::new();
    for _ in 0..2 {
        let start = hull.len();
        for &q in &p {
            while hull.len() >= start + 2
                && turn(hull[hull.len() - 2], hull[hull.len() - 1], q) <= 0.0
            {
                hull.pop();
            }
            hull.push(q);
        }
        hull.pop();
        p.reverse();
    }
    let n = hull.len();
    let twice: f64 = (0..n)
        .map(|i| turn([0.0, 0.0], hull[i], hull[(i + 1) % n]))
        .sum();
    twice.abs() / 2.0
}

/// The share of its convex outline that the part covers, seen along the pull: 1 for a plate or
/// a box, much less for an L, a cross or a ring. A closed surface covers each place from both
/// sides, so half of the projected area of all triangles is the covered area.
fn outline_share(brep: &Brep, pull: V) -> f64 {
    let pull = unit(pull);
    let helper = if pull[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u = unit(cross(pull, helper));
    let w = cross(pull, u);
    let mut covered = 0.0;
    let mut points = Vec::new();
    for f in &brep.faces {
        for t in &f.triangles {
            let [a, b, c] = t.map(|i| f.vertices.get(i).copied().unwrap_or_default());
            let n = cross(add(b, scale(a, -1.0)), add(c, scale(a, -1.0)));
            covered += dot(n, pull).abs() / 4.0;
        }
        points.extend(f.vertices.iter().map(|v| [dot(*v, u), dot(*v, w)]));
    }
    covered / hull_area(points).max(1e-9)
}

/// Where the flow starts, and the part's nominal wall.
pub struct Gating<'a> {
    pub set: &'a [V],
    /// The gate of MOLD-GATE's advice, used when none is set.
    pub suggested: Option<V>,
    pub wall: Option<f64>,
}

/// The finding for a fibre-filled resin, if the part is long enough for it. Costly only for a
/// thin flat or box-like part with a one-way flow; the rest is a note.
pub fn check(
    rules: &Rules,
    brep: &Brep,
    mat: &Material,
    gating: &Gating,
    pull: V,
) -> Result<Option<Hit>, String> {
    let Some(glass) = &mat.glass else {
        return Ok(None);
    };
    // The along-flow share of the across-flow shrinkage, from the material's row
    // (CamCraftLabs#645): the cavity takes (1 + s) across the flow and (1 + f s) along it.
    let share = match mat.shrink_flow.as_ref().and_then(|c| c.value) {
        Some(v) => v,
        None => {
            return Err(format!(
                "material '{}': MOLD-SHRINK-ANISO needs the shrink_flow share",
                mat.name
            ));
        }
    };
    let flow_cite = mat
        .shrink_flow
        .as_ref()
        .map_or(String::new(), |c| c.cite(rules));
    let min_mm = rules.limit(RULE, "flow_mm")?;
    let end_share = rules.limit(RULE, "end_share")?;
    let axis = long_axis(brep, pull);
    let (lo, hi) = span(brep, axis);
    let long = hi - lo;
    // The flow length along the long axis, and the end it runs to, when it runs one way.
    let suggested: Vec<V> = gating.suggested.into_iter().collect();
    let gates = if gating.set.is_empty() {
        &suggested
    } else {
        gating.set
    };
    let one_way = match gates {
        [g] => {
            let at = dot(*g, axis);
            if at - lo <= end_share * long {
                Some((hi - at, hi))
            } else if hi - at <= end_share * long {
                Some((at - lo, lo))
            } else {
                None
            }
        }
        _ => None,
    };
    let flow = one_way.map_or(long, |(mm, _)| mm);
    if flow <= min_mm {
        return Ok(None);
    }
    let end = one_way.map_or(hi, |(_, end)| end);
    let far = brep
        .faces
        .iter()
        .flat_map(|f| f.vertices.iter().map(move |v| (f.id, *v)))
        .min_by(|a, b| {
            (dot(a.1, axis) - end)
                .abs()
                .total_cmp(&(dot(b.1, axis) - end).abs())
        });
    let Some((face, at)) = far else {
        return Ok(None);
    };
    let wall_share = rules.limit(RULE, "wall_share")?;
    let cover = rules.limit(RULE, "outline_share")?;
    let flat =
        gating.wall.is_some_and(|t| t <= wall_share * long) && outline_share(brep, pull) >= cover;
    let (severity, what) = match one_way {
        _ if !flat => (
            Some(Severity::Note),
            format!(
                "{} shrinks less along the flow than across it, and this is not a thin flat or box-like part, so the flow may not be one direction: check the warp with a fill study",
                mat.name
            ),
        ),
        Some(_) => (
            None,
            format!(
                "one scale factor cannot fit {}: it shrinks less along the flow than across it, and the flow runs about {flow:.0} mm one way, so expect warp",
                mat.name
            ),
        ),
        None => (
            Some(Severity::Note),
            format!(
                "{} shrinks less along the flow than across it, and with this gate place the flow is not one direction: check the warp with a fill study",
                mat.name
            ),
        ),
    };
    let gate = if gating.set.is_empty() {
        "No gate is set: the suggested gate (MOLD-GATE) is used. "
    } else {
        ""
    };
    Ok(Some(hit(
        rules,
        HitSpec {
            rule: RULE,
            severity,
            what,
            detail: format!("far end of the flow, {}", face_list(&[face])),
            measure: Some((
                format!("flow {flow:.1} mm"),
                format!("warp risk above {min_mm:.0} mm"),
            )),
            extra: format!(
                "{gate}{name}: {note} ({gite}). The cavity takes (1 + s) across the flow and (1 + {share} s) along it, s the shrinkage across the flow; the share is from {fcite}. The table gives an average linear shrinkage per resin, not a number for each direction (OPEN-RESIN-SHRINK).",
                gate = gate,
                name = mat.name,
                note = glass.text.as_deref().unwrap_or_default(),
                gite = glass.cite(rules),
                share = share,
                fcite = flow_cite,
            ),
            first_fix: None,
            faces: vec![face],
            at,
        },
    )))
}
