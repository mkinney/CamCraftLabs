//! "Widen to a common cutter" (CamCraftLabs#573): the upright walls of a MACH-DEEP-NARROW slot or
//! pocket moved back into the material, evenly on both sides, until the slot is as wide as the
//! smallest common end mill that reaches its depth within the rule's depth to width ratio. One
//! SolidCraft `solid.offset_face` of all the walls, so one Undo takes it back. Refused when a
//! wall behind the slot would get thinner than the thin-wall limits, or when a face beside the
//! floor is not an upright wall or a round end.
//! Provenance: our own geometry. The cutter sizes are the usual stock end mill diameters, the
//! whole millimetres of the metric series and the fractions of the inch series as general
//! machine-shop practice lists them; no catalogue page was read for this list.

use crate::analysis::Analysis;
use crate::brep::{Brep, Face, edge_len};
use crate::geom::{Mesh, V, add, cross, dot, len, scale, sub, unit};
use crate::holefix::{Action, DEEP_NARROW, Edit, finding};
use crate::settings::Settings;
use serde_json::json;

/// Common end mill diameters, mm: metric.
pub const METRIC_MM: [f64; 16] = [
    1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 14.0, 16.0, 18.0, 20.0, 25.0,
];
/// Common end mill diameters, inches as (numerator, denominator).
pub const INCH: [(u32, u32); 13] = [
    (1, 16),
    (3, 32),
    (1, 8),
    (5, 32),
    (3, 16),
    (1, 4),
    (5, 16),
    (3, 8),
    (7, 16),
    (1, 2),
    (5, 8),
    (3, 4),
    (1, 1),
];
/// At most this many points of a wall are probed for the material behind it.
const PROBES: usize = 25;

/// A common cutter: its diameter in mm and its name (`D6` or `3/16 in`).
#[derive(Debug, Clone, PartialEq)]
pub struct Cutter {
    pub d: f64,
    pub name: String,
}

/// Every common cutter, smallest first.
pub fn cutters() -> Vec<Cutter> {
    let mut all: Vec<Cutter> = METRIC_MM
        .iter()
        .map(|&d| Cutter {
            d,
            name: format!("D{d}"),
        })
        .chain(INCH.iter().map(|&(n, k)| Cutter {
            d: 25.4 * f64::from(n) / f64::from(k),
            name: if k == 1 {
                format!("{n} in")
            } else {
                format!("{n}/{k} in")
            },
        }))
        .collect();
    all.sort_by(|a, b| a.d.total_cmp(&b.d));
    all
}

/// The smallest common cutter wider than `width` that reaches `depth` within `ratio` times its
/// diameter, so that the widened slot is no longer deep and narrow.
pub fn cutter_for(width: f64, depth: f64, ratio: f64) -> Option<Cutter> {
    cutters()
        .into_iter()
        .find(|c| c.d > width + 0.01 && depth <= ratio * c.d - 1e-6)
}

/// A point on a face, at its largest triangle (on the true surface of a cylinder).
fn point_on(f: &Face) -> Option<V> {
    let c = centroids(f)
        .into_iter()
        .max_by(|x, y| x.0.total_cmp(&y.0))?
        .1;
    Some(onto(f, c).0)
}

/// Each triangle's area and centroid.
fn centroids(f: &Face) -> Vec<(f64, V)> {
    f.triangles
        .iter()
        .filter_map(|t| {
            let (p, q, r) = (
                *f.vertices.get(t[0])?,
                *f.vertices.get(t[1])?,
                *f.vertices.get(t[2])?,
            );
            let area = len(cross(sub(q, p), sub(r, p))) / 2.0;
            Some((area, scale(add(add(p, q), r), 1.0 / 3.0)))
        })
        .collect()
}

/// `c` on the face's surface and the direction into the material behind it there. A slot's wall
/// faces the slot: the material is behind a plane, and outside a concave cylinder.
fn onto(f: &Face, c: V) -> (V, V) {
    match (f.kind.as_str(), f.origin, f.axis, f.radius) {
        ("cylinder", Some(o), Some(a), Some(r)) => {
            let a = unit(a);
            let on_axis = add(o, scale(a, dot(sub(c, o), a)));
            let radial = unit(sub(c, on_axis));
            (add(on_axis, scale(radial, r)), radial)
        }
        _ => (c, scale(f.normal, -1.0)),
    }
}

/// The thinnest material behind a wall face, mm.
fn behind(mesh: &Mesh, f: &Face) -> Option<f64> {
    let all = centroids(f);
    let step = all.len().div_ceil(PROBES).max(1);
    all.iter()
        .step_by(step)
        .filter_map(|(_, c)| {
            let (p, into) = onto(f, *c);
            mesh.hit(add(p, scale(into, 1e-3)), into)
                .map(|(t, _)| t + 1e-3)
        })
        .min_by(|a, b| a.total_cmp(b))
}

fn f2(x: f64) -> String {
    format!("{x:.2}")
}

/// The walls of the slot of `floor`: the faces beside it that stand along `d` and face the slot
/// (`inside` is a point in the slot). A face beside the floor that stands along `d` but faces
/// away is an open end and is left as it is.
fn walls(brep: &Brep, floor: usize, d: V, inside: V, number: usize) -> Result<Vec<usize>, String> {
    let mut out: Vec<usize> = Vec::new();
    for e in brep.edges.iter().filter(|e| e.faces.contains(&floor)) {
        for &k in e.faces.iter().filter(|k| **k != floor) {
            if out.contains(&k) {
                continue;
            }
            let f = brep
                .faces
                .get(k)
                .ok_or_else(|| format!("finding {number}: face {k} is not in the part"))?;
            let wall = match (f.kind.as_str(), f.axis, f.concave) {
                ("plane", ..) if dot(f.normal, d).abs() < 1e-3 => {
                    dot(sub(inside, brep.centre(f)), f.normal) > 0.0
                }
                ("cylinder", Some(a), Some(true)) if dot(unit(a), d).abs() > 0.9999 => true,
                _ => {
                    return Err(format!(
                        "finding {number}: face {k} beside the floor is not an upright wall or a round end ({}); widen the slot where it was made",
                        f.kind
                    ));
                }
            };
            if wall {
                out.push(k);
            }
        }
    }
    Ok(out)
}

/// The material that moving `walls` back by `delta` takes away, mm^3: each wall's area, the
/// round ends' growth and the corners between two plane walls (more at a corner of the slot,
/// less at a corner that points into it).
fn removed(brep: &Brep, walls: &[usize], d: V, delta: f64) -> f64 {
    let mut v = 0.0;
    for &k in walls {
        let Some(f) = brep.faces.get(k) else { continue };
        v += f.area * delta;
        if let ("cylinder", Some(r)) = (f.kind.as_str(), f.radius) {
            let h = brep.extent(f, d);
            if h > 1e-9 && r > 0.0 {
                let turn = f.area / (r * h);
                v += turn * h * delta * delta / 2.0;
            }
        }
    }
    for e in brep.edges.iter().filter(|e| e.line) {
        let [x, y] = match e.faces.as_slice() {
            [x, y] if walls.contains(x) && walls.contains(y) => [*x, *y],
            _ => continue,
        };
        let (Some(a), Some(b)) = (brep.faces.get(x), brep.faces.get(y)) else {
            continue;
        };
        if a.kind != "plane" || b.kind != "plane" {
            continue;
        }
        let turn = dot(a.normal, b.normal).clamp(-1.0, 1.0).acos();
        if turn < 1e-3 {
            continue;
        }
        let sign = if crate::corners::is_concave(a, b, e.mid) {
            1.0
        } else {
            -1.0
        };
        v += sign * (turn / 2.0).tan() * delta * delta * edge_len(e);
    }
    v
}

/// The fix of a MACH-DEEP-NARROW finding `number`, or why it cannot be done here.
pub fn widen(
    brep: &Brep,
    a: &Analysis,
    mesh: &Mesh,
    number: usize,
    s: &Settings,
) -> Result<Edit, String> {
    finding(a, number, &[DEEP_NARROW])?;
    let mark = a.marks.get(number - 1).ok_or("a finding without a mark")?;
    let floor = *mark.faces.first().ok_or("a finding without faces")?;
    let f = brep
        .faces
        .get(floor)
        .ok_or_else(|| format!("finding {number}: its floor is not in the part"))?;
    let d = unit(f.normal);
    let (_, width, depth, probe) = crate::walls::across(mesh, mark.at, d)
        .ok_or_else(|| format!("finding {number}: no wall found on both sides of the floor"))?;
    let c = cutter_for(width, depth, s.max_depth_ratio).ok_or_else(|| {
        format!(
            "finding {number}: no common cutter up to 25 mm (1 in) reaches {} mm within {} x its diameter",
            f2(depth),
            s.max_depth_ratio
        )
    })?;
    let delta = (c.d - width) / 2.0;
    let walls = walls(brep, floor, d, add(mark.at, scale(d, 0.05)), number)?;
    if probe.iter().any(|w| !walls.contains(w)) {
        return Err(format!(
            "finding {number}: the walls across the slot are not beside its floor; widen it where it was made"
        ));
    }
    let mut points = Vec::new();
    for &k in &walls {
        let w = brep
            .faces
            .get(k)
            .ok_or_else(|| format!("finding {number}: face {k} is not in the part"))?;
        let t = behind(mesh, w)
            .ok_or_else(|| format!("finding {number}: no material found behind face {k}"))?;
        let left = t - delta;
        let h = brep.extent(w, d);
        if left < s.min_wall || h > s.max_wall_ratio * left {
            return Err(format!(
                "finding {number}: no room to widen: the wall behind face {k} is {} mm thick, and widening the slot to {} ({} mm) leaves {} mm, below the thin-wall limits ({} mm, height at most {} x the thickness)",
                f2(t),
                c.name,
                f2(c.d),
                f2(left),
                s.min_wall,
                s.max_wall_ratio
            ));
        }
        points.push(point_on(w).ok_or_else(|| format!("finding {number}: face {k} has no mesh"))?);
    }
    let reach = f
        .vertices
        .iter()
        .map(|v| len(sub(*v, mark.at)))
        .fold(0.0, f64::max);
    Ok(Edit {
        action: Action::Widen,
        number,
        rule: DEEP_NARROW.into(),
        gone_rule: DEEP_NARROW.into(),
        at: mark.at,
        axis: None,
        near: reach + delta + 0.5,
        // A negative offset moves a face into the material (SolidCraft `solid.offset_face`:
        // "positive: outward"), so the slot gets wider.
        commands: vec![json!({"command": "solid.offset_face", "params": {
            "faces": points, "distance": -delta}})],
        volume_change: -removed(brep, &walls, d, delta),
        volume_most: None,
        text: format!(
            "slot {} mm wide made {} mm wide for a {} end mill, {} mm deep: {:.1} x the cutter",
            f2(width),
            f2(c.d),
            c.name,
            f2(depth),
            depth / c.d
        ),
    })
}
