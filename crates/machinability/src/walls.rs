//! Thin walls and floors, and deep narrow pockets and slots, by ray casting inside and outside the part.
//! Provenance: our own geometry; the limits are rules of thumb (rules.json, settings).

use crate::access::Access;
use crate::brep::Brep;
use crate::geom::{Mesh, V, add, cross, dot, scale, unit};
use crate::rules::{Hit, HitSpec, Rules, hit, p3};
use crate::settings::Settings;
use std::collections::BTreeMap;

/// At most this many samples of a face are probed.
const PROBES: usize = 150;

fn samples_of(acc: &Access, face: usize) -> Vec<usize> {
    let all: Vec<usize> = (0..acc.samples.len())
        .filter(|&i| acc.samples[i].face == face)
        .collect();
    let step = all.len().div_ceil(PROBES).max(1);
    all.into_iter().step_by(step).collect()
}

/// Thickness behind each planar face (median of probes) against the limits.
pub fn thin(rules: &Rules, brep: &Brep, mesh: &Mesh, acc: &Access, s: &Settings) -> Vec<Hit> {
    // face -> (thickness, face on the other side, height)
    let mut flagged: BTreeMap<usize, (f64, Option<usize>, f64)> = BTreeMap::new();
    for f in brep.faces.iter().filter(|f| f.kind == "plane") {
        let idx = samples_of(acc, f.id);
        let mut ts: Vec<(f64, usize)> = idx
            .iter()
            .filter_map(|&i| {
                let sm = acc.samples[i];
                let o = add(sm.p, scale(sm.n, -1e-3));
                mesh.hit(o, scale(sm.n, -1.0))
                    .map(|(t, tri)| (t + 1e-3, mesh.tris[tri].face))
            })
            .collect();
        if ts.is_empty() {
            continue;
        }
        ts.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (t, opp) = ts[ts.len() / 2];
        let h = wall_height(brep, acc, f.id, &idx, s);
        if t < s.min_wall - 1e-6 || (h > 0.0 && h / t > s.max_wall_ratio) {
            flagged.insert(f.id, (t, Some(opp), h));
        }
    }
    let mut out = Vec::new();
    for (&id, &(t, opp, h)) in &flagged {
        // the two faces of one wall give one finding
        if let Some(o) = opp
            && o < id
            && flagged.get(&o).and_then(|x| x.1) == Some(id)
        {
            continue;
        }
        let Some(f) = brep.faces.get(id) else {
            continue;
        };
        let at = brep.centre(f);
        let tall = h > 0.0 && h / t > s.max_wall_ratio;
        let (measure, limit) = if tall {
            (
                format!("height {h:.1} mm, thickness {t:.2} mm: ratio {:.1}", h / t),
                format!("ratio {} or less", s.max_wall_ratio),
            )
        } else {
            (
                format!("thickness {t:.2} mm"),
                format!("{} mm or more", s.min_wall),
            )
        };
        out.push(hit(
            rules,
            HitSpec {
                rule: "MACH-THIN-WALL",
                severity: None,
                what: format!(
                    "face {id} is {t:.2} mm thick{}",
                    if h > 0.0 {
                        format!(" and {h:.1} mm high")
                    } else {
                        String::new()
                    }
                ),
                detail: format!(
                    "face {id}{} near {}",
                    opp.map(|o| format!(" (other side: face {o})"))
                        .unwrap_or_default(),
                    p3(at)
                ),
                measure: Some((measure, limit)),
                extra: String::new(),
                faces: [Some(id), opp].into_iter().flatten().collect(),
                at,
            },
        ));
    }
    out
}

/// Height of a wall: its smallest extent along the tool directions that reach it from the side.
fn wall_height(brep: &Brep, acc: &Access, face: usize, idx: &[usize], s: &Settings) -> f64 {
    let Some(f) = brep.faces.get(face) else {
        return 0.0;
    };
    let mut best = f64::MAX;
    for (k, d) in s.directions.iter().enumerate() {
        if dot(f.normal, *d).abs() > 0.05 || idx.is_empty() {
            continue;
        }
        let hit = idx.iter().filter(|&&i| acc.mask[i] >> k & 1 == 1).count();
        let e = brep.extent(f, *d);
        if hit * 2 >= idx.len() && e > 1e-6 {
            best = best.min(e);
        }
    }
    if best == f64::MAX { 0.0 } else { best }
}

/// Pockets and slots: from a floor that a direction reaches, the width between the walls
/// and the height of the walls.
pub fn deep(rules: &Rules, brep: &Brep, mesh: &Mesh, acc: &Access, s: &Settings) -> Vec<Hit> {
    let mut out = Vec::new();
    let hole_faces: Vec<usize> = crate::cyl::groups(brep)
        .iter()
        .filter(|g| g.is_hole())
        .flat_map(|g| g.faces.clone())
        .collect();
    for f in brep.faces.iter().filter(|f| f.kind == "plane") {
        let Some((k, d)) = s
            .directions
            .iter()
            .enumerate()
            .find(|(_, d)| dot(f.normal, **d) > 0.9999)
        else {
            continue;
        };
        let reference = if d[2].abs() < 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let u = unit(cross(*d, reference));
        let v = cross(*d, u);
        // the bottom of a hole is judged by the hole rules
        let hole_bottom = brep
            .edges
            .iter()
            .filter(|e| e.faces.contains(&f.id))
            .all(|e| e.faces.iter().all(|i| *i == f.id || hole_faces.contains(i)));
        if hole_bottom {
            continue;
        }
        // Each probe gives the narrower of the two directions across the floor; the median probe counts.
        let mut probes: Vec<(f64, f64, f64, V)> = Vec::new(); // ratio, width, depth, point
        for i in samples_of(acc, f.id)
            .into_iter()
            .filter(|&i| acc.mask[i] >> k & 1 == 1)
        {
            let o = add(acc.samples[i].p, scale(*d, 0.05));
            let mut best: Option<(f64, f64, f64, V)> = None;
            for axis in [u, v] {
                let (Some(a), Some(b)) = (
                    wall(mesh, o, axis, *d),
                    wall(mesh, o, scale(axis, -1.0), *d),
                ) else {
                    continue;
                };
                let (width, depth) = (a.0 + b.0, a.1.min(b.1));
                if width > 1e-6 && best.is_none_or(|w| width < w.1) {
                    best = Some((depth / width, width, depth, acc.samples[i].p));
                }
            }
            probes.extend(best);
        }
        probes.sort_by(|a, b| a.0.total_cmp(&b.0));
        if let Some(&(ratio, width, depth, at)) = probes.get(probes.len() / 2)
            && ratio > s.max_depth_ratio
        {
            out.push(hit(
                rules,
                HitSpec {
                    rule: "MACH-DEEP-NARROW",
                    severity: None,
                    what: format!("pocket or slot floor (face {}) is {depth:.1} mm deep and {width:.1} mm wide", f.id),
                    detail: format!("face {} near {}", f.id, p3(at)),
                    measure: Some((format!("depth {ratio:.1} x width"), format!("{} x", s.max_depth_ratio))),
                    extra: format!("A tool narrower than {width:.1} mm must reach {depth:.1} mm."),
                    faces: vec![f.id],
                    at,
                },
            ));
        }
    }
    out
}

/// Distance from `o` to the wall along `dir`, and the height of that wall along `up`.
fn wall(mesh: &Mesh, o: V, dir: V, up: V) -> Option<(f64, f64)> {
    let (t, _) = mesh.hit(o, dir)?;
    let inside = add(o, add(scale(dir, t), scale(dir, 0.01)));
    let (h, _) = mesh.hit(inside, up)?;
    Some((t, h + 0.05))
}
