//! Where the vents of a silicone mold rise (CamCraftLabs#236): "vents at the high points"
//! (RESIN-BOX, docs/decisions/226-mold-research.md). A high point is a place on the part's
//! surface that nothing nearby on the surface rises above: a flat top, the crown of a dome, the
//! tip of a peak. Air is trapped there when the cavity fills from the gate below.
//! Provenance: our own code.

use crate::catalog::t;
use crate::make_feed::ejectors;
use crate::rules::Rules;
use machinability::brep::Brep;
use machinability::geom::{Mesh, V, cross, sub, unit};
use std::collections::HashMap;

/// Two surface points closer than this in Z are at one height, mm.
const FLAT_MM: f64 = 1e-5;
/// Vertices are welded across faces on a grid of this size, mm.
const WELD_MM: f64 = 1e-4;

/// A triangle faces up when its outward normal has a Z part above this; the side wall of a
/// pocket (Z part 0) and the roof of a pocket open downward (below 0) do not.
const UP_NZ: f64 = 1e-6;
/// Tolerances of the plateau tests, mm: above the parting plane, at a vent's height, inside a
/// plateau's xy box, and the start of the up-ray clear of the surface.
const ABOVE_MM: f64 = 1e-6;
const SAME_Z_MM: f64 = 1e-3;
const IN_BOX_MM: f64 = 1e-6;
const RAY_START_MM: f64 = 1e-3;

/// A point a vent rises from. `on_face` is true for the middle of a flat face that can take a
/// pin: the vent opens onto the face there. Otherwise the point is a peak, a crown or the edge of
/// a small pad, and the vent must start below it to meet the cavity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vent {
    pub at: V,
    pub on_face: bool,
}

/// The points the vents rise from, and the high points that have part above them, so that no
/// vent can rise straight up from them.
#[derive(Debug, Clone, Default)]
pub struct HighPoints {
    pub vents: Vec<Vent>,
    pub covered: Vec<V>,
}

/// The vents of a part above the parting plane `parting`. Each flat face that faces up with
/// nothing of the part above it keeps its vent at the middle of the face (the faces the
/// injection mold puts its ejectors on, CamCraftLabs#234). Every other high point above the
/// plane (a dome, a peak, a pad too small for a pin) gets a vent at its own top.
pub fn high_points(rules: &Rules, brep: &Brep, parting: f64) -> Result<HighPoints, String> {
    let mut out = HighPoints {
        vents: ejectors(rules, brep, parting)?
            .iter()
            .map(|pin| Vent {
                at: pin.at,
                on_face: true,
            })
            .collect(),
        covered: Vec::new(),
    };
    let mesh = Mesh::from_brep(brep);
    for plateau in plateaus(brep) {
        let z = plateau.iter().map(|v| v[2]).fold(f64::MIN, f64::max);
        if z <= parting + ABOVE_MM {
            continue;
        }
        let (lo, hi) = xy_box(&plateau);
        let vented = out.vents.iter().any(|v| {
            let a = v.at;
            (a[2] - z).abs() < SAME_Z_MM
                && (0..2).all(|k| a[k] >= lo[k] - IN_BOX_MM && a[k] <= hi[k] + IN_BOX_MM)
        });
        if vented {
            continue;
        }
        let mid = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0];
        let off = |v: &V| (v[0] - mid[0]).hypot(v[1] - mid[1]);
        let Some(at) = plateau
            .iter()
            .copied()
            .min_by(|a, b| off(a).total_cmp(&off(b)))
        else {
            continue;
        };
        if mesh.blocked([at[0], at[1], at[2] + RAY_START_MM], [0.0, 0.0, 1.0]) {
            out.covered.push(at);
        } else {
            out.vents.push(Vent { at, on_face: false });
        }
    }
    // A part that lies wholly at or below the plane: one vent from its highest point.
    if out.vents.is_empty() && out.covered.is_empty() {
        let top = brep
            .faces
            .iter()
            .flat_map(|f| f.vertices.iter().copied())
            .max_by(|a, b| a[2].total_cmp(&b[2]))
            .ok_or_else(|| t("silicone.no_vertices"))?;
        // The highest vertex may be a corner or a tip, so this vent starts below it too.
        out.vents.push(Vent {
            at: top,
            on_face: false,
        });
    }
    Ok(out)
}

fn xy_box(pts: &[V]) -> ([f64; 2], [f64; 2]) {
    pts.iter()
        .fold(([f64::MAX; 2], [f64::MIN; 2]), |(lo, hi), v| {
            (
                [lo[0].min(v[0]), lo[1].min(v[1])],
                [hi[0].max(v[0]), hi[1].max(v[1])],
            )
        })
}

/// The high plateaus of the part's surface mesh: sets of vertices joined by level edges, with
/// no neighbour higher than them. The mesh's vertices are welded across faces first, so that a
/// face's edge sees the face next to it. In the order of their first vertex.
pub fn plateaus(brep: &Brep) -> Vec<Vec<V>> {
    facing_plateaus(brep, true)
}

/// The high plateaus that touch a triangle facing up (`up`: the tops of the part itself), or down
/// (the roofs of the space round the part, as the end of a pocket open downward).
pub(crate) fn facing_plateaus(brep: &Brep, up_side: bool) -> Vec<Vec<V>> {
    let side = if up_side { 1.0 } else { -1.0 };
    let mut ids: HashMap<[i64; 3], usize> = HashMap::new();
    let mut pos: Vec<V> = Vec::new();
    let mut edges: Vec<(usize, usize)> = Vec::new();
    // The welded vertices that touch a triangle facing to the wanted side.
    // A plateau none of whose vertices faces up (the roof of a pocket or bore open downward) has
    // the part above it, not cavity air.
    let mut up: Vec<bool> = Vec::new();
    for f in &brep.faces {
        let local: Vec<usize> = f
            .vertices
            .iter()
            .map(|v| {
                let key = v.map(|c| (c / WELD_MM).round() as i64);
                *ids.entry(key).or_insert_with(|| {
                    pos.push(*v);
                    pos.len() - 1
                })
            })
            .collect();
        up.resize(pos.len(), false);
        for t in &f.triangles {
            let w = |i: usize| local.get(t[i]).copied();
            if let (Some(a), Some(b), Some(c)) = (w(0), w(1), w(2)) {
                edges.extend([(a, b), (b, c), (c, a)]);
                // The triangles are wound with the outward normal (machinability::geom::Mesh).
                let n = unit(cross(sub(pos[b], pos[a]), sub(pos[c], pos[a])));
                if n[2] * side > UP_NZ {
                    for i in [a, b, c] {
                        up[i] = true;
                    }
                }
            }
        }
    }
    // Union-find over the level edges.
    let mut root: Vec<usize> = (0..pos.len()).collect();
    fn find(root: &mut [usize], mut i: usize) -> usize {
        while root[i] != i {
            root[i] = root[root[i]];
            i = root[i];
        }
        i
    }
    for &(a, b) in &edges {
        if (pos[a][2] - pos[b][2]).abs() <= FLAT_MM {
            let (ra, rb) = (find(&mut root, a), find(&mut root, b));
            root[ra.max(rb)] = ra.min(rb);
        }
    }
    let group: Vec<usize> = (0..pos.len()).map(|i| find(&mut root, i)).collect();
    // A plateau is low when an edge leaves it upwards.
    let mut low = vec![false; pos.len()];
    for &(a, b) in &edges {
        if group[a] != group[b] {
            let (up, down) = if pos[a][2] > pos[b][2] {
                (a, b)
            } else {
                (b, a)
            };
            if pos[up][2] - pos[down][2] > FLAT_MM {
                low[group[down]] = true;
            }
        }
    }
    // A plateau that faces the wanted way nowhere is not a high point of that side.
    let mut faces_up = vec![false; pos.len()];
    for (i, &g) in group.iter().enumerate() {
        faces_up[g] |= up[i];
    }
    for (g, f) in faces_up.iter().enumerate() {
        if !f {
            low[g] = true;
        }
    }
    let mut order: Vec<usize> = Vec::new();
    let mut members: HashMap<usize, Vec<V>> = HashMap::new();
    for (i, &g) in group.iter().enumerate() {
        if low[g] {
            continue;
        }
        members
            .entry(g)
            .or_insert_with(|| {
                order.push(g);
                Vec::new()
            })
            .push(pos[i]);
    }
    order.iter().filter_map(|g| members.remove(g)).collect()
}
