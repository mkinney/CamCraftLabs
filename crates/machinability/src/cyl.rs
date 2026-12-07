//! Concave cylinder faces joined into one group for each axis line and radius.
//! A group that goes round (about 300 degrees or more) is a hole; a short arc is an inside corner radius.
//! Provenance: our own geometry.

use crate::brep::Brep;
use crate::geom::{V, add, dot, scale, sub, unit};

#[derive(Debug, Clone)]
pub struct CylGroup {
    pub faces: Vec<usize>,
    pub axis: V,
    pub radius: f64,
    /// Length along the axis.
    pub depth: f64,
    /// A point on the axis, at the middle of the group.
    pub centre: V,
    /// Angle covered, in radians.
    pub angle: f64,
}

impl CylGroup {
    pub fn is_hole(&self) -> bool {
        self.angle >= 5.2
    }
}

pub fn groups(brep: &Brep) -> Vec<CylGroup> {
    struct Raw {
        key: (V, f64, V),
        faces: Vec<usize>,
        angle: f64,
        t: (f64, f64),
        origin: V,
    }
    let mut raw: Vec<Raw> = Vec::new();
    for f in &brep.faces {
        let (Some(a), Some(o), Some(r), Some(true)) = (f.axis, f.origin, f.radius, f.concave)
        else {
            continue;
        };
        let mut a = unit(a);
        if let Some(k) = (0..3).find(|&k| a[k].abs() > 1e-9)
            && a[k] < 0.0
        {
            a = scale(a, -1.0);
        }
        let perp = sub(o, scale(a, dot(o, a)));
        let (mut t0, mut t1) = (f64::MAX, f64::MIN);
        for v in &f.vertices {
            let t = dot(*v, a);
            t0 = t0.min(t);
            t1 = t1.max(t);
        }
        if t1 - t0 < 1e-6 || r <= 0.0 {
            continue;
        }
        let angle = f.area / (r * (t1 - t0));
        let same = |k: &(V, f64, V)| {
            (0..3).all(|i| (k.0[i] - a[i]).abs() < 1e-4 && (k.2[i] - perp[i]).abs() < 1e-3)
                && (k.1 - r).abs() < 1e-4
        };
        match raw.iter_mut().find(|g| same(&g.key)) {
            Some(g) => {
                g.faces.push(f.id);
                g.angle += angle;
                g.t = (g.t.0.min(t0), g.t.1.max(t1));
            }
            None => raw.push(Raw {
                key: (a, r, perp),
                faces: vec![f.id],
                angle,
                t: (t0, t1),
                origin: o,
            }),
        }
    }
    raw.into_iter()
        .map(|g| {
            let mid = (g.t.0 + g.t.1) / 2.0;
            let on_axis = add(
                sub(g.origin, scale(g.key.0, dot(g.origin, g.key.0))),
                scale(g.key.0, mid),
            );
            CylGroup {
                faces: g.faces,
                axis: g.key.0,
                radius: g.key.1,
                depth: g.t.1 - g.t.0,
                centre: on_axis,
                angle: g.angle,
            }
        })
        .collect()
}
