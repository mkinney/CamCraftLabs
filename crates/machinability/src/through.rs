//! Could a flat-bottomed blind hole go through? The floor under the hole, measured along its
//! axis, and the face where a drill would come out (CamCraftLabs#274).
//! Provenance: our own geometry; the guideline (a through hole is preferred to a blind one, and
//! the drill's exit surface square to it) is Bralla, Design for Manufacturability Handbook,
//! 2nd ed., p. 4.49, named in data/machinability/rules.json.

use crate::brep::Brep;
use crate::cyl::CylGroup;
use crate::geom::{Mesh, V, add, cross, dot, scale, sub, unit};

/// Rays around the rim of the floor, besides the one on the axis.
const RIM_RAYS: usize = 12;
/// The rim rays run this fraction of the radius off the axis.
const RIM: f64 = 0.95;
/// Each ray starts this far inside the material, so the floor itself does not answer it.
const START: f64 = 1e-4;

/// Where a drill through the floor of hole `g` would come out.
#[derive(Debug, Clone, PartialEq)]
pub struct Exit {
    /// Material under the floor, along the axis, in mm.
    pub floor: f64,
    /// The face the drill comes out of.
    pub face: usize,
}

/// The exit of hole `g` through its flat floor `bottom`, when a drill would come out cleanly:
/// every ray from the floor (on the axis and round the rim) leaves the material through one
/// plane face, square to the axis, that is an outside face of the part (on its bounding box).
/// None when a ray finds no face, the rays leave through different faces (the exit is on
/// another feature), or the exit face is slanted, curved or inside the part.
pub fn exit(brep: &Brep, mesh: &Mesh, g: &CylGroup, bottom: usize) -> Option<Exit> {
    let floor_face = brep.faces.get(bottom)?;
    let axis = unit(g.axis);
    // Away from the opening: from the middle of the hole towards its floor.
    let towards = dot(sub(brep.centre(floor_face), g.centre), axis);
    if towards.abs() < 1e-9 {
        return None;
    }
    let d = scale(axis, towards.signum());
    let base = add(g.centre, scale(d, towards.abs()));
    let reference = if axis[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let u = unit(cross(axis, reference));
    let v = cross(axis, u);
    let r = RIM * g.radius;
    let mut starts: Vec<V> = vec![base];
    for k in 0..RIM_RAYS {
        let a = std::f64::consts::TAU * k as f64 / RIM_RAYS as f64;
        starts.push(add(base, add(scale(u, r * a.cos()), scale(v, r * a.sin()))));
    }
    let mut out: Option<Exit> = None;
    for p in starts {
        let (dist, tri) = mesh.hit(add(p, scale(d, START)), d)?;
        let face = mesh.tris.get(tri)?.face;
        match &out {
            None => {
                out = Some(Exit {
                    floor: dist + START,
                    face,
                })
            }
            Some(e) if e.face != face => return None,
            Some(_) => {}
        }
    }
    let e = out?;
    let f = brep.faces.get(e.face)?;
    let square = f.kind == "plane" && dot(f.normal, axis).abs() > 0.9999;
    (square && brep.is_stock_face(f)).then_some(e)
}
