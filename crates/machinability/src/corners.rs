//! Sharp inside corners: zero radius. The rounded ones are in radii.rs.
//! Provenance: a rotating tool leaves its own radius in an inside corner (machining texts, rules.json);
//! the geometry is our own.

use crate::access::Access;
use crate::brep::{Brep, Face, edge_dir, edge_len};
use crate::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::{Settings, label};
use crate::text::{f1, tr};

/// Sharp inside corners: a concave edge between two planes that runs along a tool axis,
/// with the void closed on at least three sides across that axis.
pub fn sharp(rules: &Rules, brep: &Brep, mesh: &Mesh, acc: &Access, s: &Settings) -> Vec<Hit> {
    let mut out = Vec::new();
    let frame = brep.frame();
    for e in &brep.edges {
        let [fa, fb] = match e.faces.as_slice() {
            [a, b] => [*a, *b],
            _ => continue,
        };
        let (Some(a), Some(b)) = (brep.faces.get(fa), brep.faces.get(fb)) else {
            continue;
        };
        if !e.line || a.kind != "plane" || b.kind != "plane" || edge_len(e) < 0.5 {
            continue;
        }
        if len(cross(a.normal, b.normal)) < 0.02 || !is_concave(a, b, e.mid) {
            continue;
        }
        // The corner counts for a direction that runs along the edge and that reaches both walls.
        let d = edge_dir(e);
        let Some((_, axis)) = s.directions.iter().enumerate().find(|(k, t)| {
            dot(**t, d).abs() > 0.9999
                && acc.face_reach(fa, *k) >= 0.5
                && acc.face_reach(fb, *k) >= 0.5
        }) else {
            continue;
        };
        if !enclosed(frame, mesh, e.mid, a.normal, b.normal, *axis) {
            continue;
        }
        out.push(hit(
            rules,
            HitSpec {
                rule: "MACH-SHARP-CORNER",
                severity: None,
                what: tr!(
                    "corner.sharp.what",
                    a = fa,
                    b = fb,
                    length = f1(edge_len(e)),
                    axis = label(*axis)
                ),
                detail: tr!("corner.sharp.at", a = fa, b = fb, at = p3(e.mid)),
                measure: Some((
                    tr!("corner.sharp.measure"),
                    tr!("corner.sharp.limit", r = s.tool_min_radius),
                )),
                extra: tr!("corner.sharp.why", r = s.tool_min_radius),
                faces: vec![fa, fb],
                at: e.mid,
            },
        ));
    }
    out
}

/// True when the void beside the corner is closed on at least three of four sides in the
/// plane across the tool axis: a pocket, slot end or window, not a rib or a step.
fn enclosed(frame: Option<V>, mesh: &Mesh, mid: V, n1: V, n2: V, axis: V) -> bool {
    let p = add(mid, scale(unit(add(n1, n2)), 0.05));
    // The four sides lie square to the tool along the part's own directions, not along the
    // axes of the file (CamCraftLabs#1212).
    let reference = if axis[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        frame.unwrap_or([1.0, 0.0, 0.0])
    };
    let u = unit(cross(axis, reference));
    let v = cross(axis, u);
    [u, scale(u, -1.0), v, scale(v, -1.0)]
        .iter()
        .filter(|d| mesh.blocked(p, **d))
        .count()
        >= 3
}

/// True when face `b` bends towards the front of face `a` at the edge midpoint.
pub(crate) fn is_concave(a: &Face, b: &Face, mid: V) -> bool {
    let near = |f: &Face| {
        f.triangles
            .iter()
            .filter_map(|t| {
                let v = [
                    f.vertices.get(t[0])?,
                    f.vertices.get(t[1])?,
                    f.vertices.get(t[2])?,
                ];
                let d = v
                    .iter()
                    .map(|p| len(sub(**p, mid)))
                    .fold(f64::MAX, f64::min);
                let c = scale(add(add(*v[0], *v[1]), *v[2]), 1.0 / 3.0);
                Some((d, c))
            })
            .min_by(|x, y| x.0.total_cmp(&y.0))
            .map(|(_, c)| c)
    };
    near(b).is_some_and(|c| dot(sub(c, mid), a.normal) > 1e-6)
}
