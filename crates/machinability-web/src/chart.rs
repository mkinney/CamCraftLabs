//! The (u, v) maps of the STEP surfaces for the mesher: exact maps for planes and cylinders,
//! and a numeric map (the surface's own evaluation and point search) for the other kinds.
//! Provenance: our own code on the monstertruck-io geometry types (Apache-2.0).

use crate::mesh::{Chart, CylinderChart, Layout, PlaneChart, steps_for};
use crate::step::p;
use machinability::geom::{V, cross, dot, len, scale, sub, unit};
use monstertruck_io::step::load::step_geometry::{
    CylindricalSurface, InnerSpace, ParametricSurface, ParametricSurface3D, Plane, Point3,
    SearchNearestParameter, Surface, SurfaceParameter, Transform,
};

fn w(x: monstertruck_io::step::load::step_geometry::Vector3) -> V {
    [x.x, x.y, x.z]
}

pub fn plane_chart(pl: &Plane) -> PlaneChart {
    let n = w(pl.normal());
    let x = unit(w(pl.axis_u()));
    PlaneChart {
        o: p(pl.origin()),
        x,
        y: unit(cross(n, x)),
    }
}

/// The exact cylinder of a STEP `cylindrical_surface`, with the sense of the face's surface
/// normal (read from the surface itself, so a reversed surface is handled).
pub fn cylinder_chart(c: &CylindricalSurface, surface: &Surface) -> Result<CylinderChart, String> {
    let m = c.transform();
    let rc = c.entity();
    let o = m.transform_point(rc.origin());
    let a = m.transform_vector(rc.axis());
    if a.magnitude() < 1e-12 {
        return Err("a cylinder without an axis".into());
    }
    let a = a.normalize();
    let p0 = m.transform_point(rc.entity_curve().0);
    let d = p0 - o;
    let radial = d - a * d.dot(a);
    let r = radial.magnitude();
    if !(r > 1e-9 && r.is_finite()) {
        return Err("a cylinder of zero radius".into());
    }
    let (o, axis, x) = (p(o), w(a), w(radial / r));
    let (u, v) = mid_params(surface);
    let q = p(surface.subs(u, v));
    let dq = sub(q, o);
    let rq = sub(dq, scale(axis, dot(dq, axis)));
    let sense = if dot(w(surface.normal(u, v)), rq) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    Ok(CylinderChart {
        o,
        axis,
        x,
        y: cross(axis, x),
        r,
        sense,
    })
}

fn mid_params(s: &Surface) -> (f64, f64) {
    let (ur, vr) = s.try_range_tuple();
    let mid = |r: Option<(f64, f64)>| {
        r.map(|(a, b)| (a + b) / 2.0)
            .filter(|x| x.is_finite())
            .unwrap_or(0.0)
    };
    (mid(ur), mid(vr))
}

/// Any other surface: (u, v) by the surface's own nearest-point search.
pub struct GenericChart<'a> {
    s: &'a Surface,
}

impl<'a> GenericChart<'a> {
    pub fn new(s: &'a Surface) -> Self {
        GenericChart { s }
    }
}

impl Chart for GenericChart<'_> {
    fn uv(&self, q: V, hint: Option<(f64, f64)>) -> Option<(f64, f64)> {
        let pt = Point3::from(q);
        let found = SearchNearestParameter::<SurfaceParameter>::search_nearest_parameter(
            self.s, pt, hint, 100,
        );
        if found.is_some() {
            return found;
        }
        let (ur, vr) = self.s.try_range_tuple();
        let (ur, vr) = (ur?, vr?);
        SearchNearestParameter::<SurfaceParameter>::search_nearest_parameter(
            self.s,
            pt,
            (ur, vr),
            100,
        )
    }
    fn point(&self, u: f64, v: f64) -> V {
        p(self.s.subs(u, v))
    }
    fn normal(&self, u: f64, v: f64) -> V {
        w(self.s.normal(u, v))
    }
    fn periods(&self) -> (Option<f64>, Option<f64>) {
        (self.s.period_u(), self.s.period_v())
    }
    fn layout(&self, lo: (f64, f64), hi: (f64, f64), tol: f64) -> Layout {
        let (uc, vc) = ((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0);
        let su = len(w(self.s.uder(uc, vc))).max(1e-9);
        let sv = len(w(self.s.vder(uc, vc))).max(1e-9);
        let along =
            |f: &dyn Fn(f64) -> V| -> Vec<V> { (0..=64).map(|i| f(i as f64 / 64.0)).collect() };
        let nu = steps_for(&along(&|t| self.point(lo.0 + (hi.0 - lo.0) * t, vc)), tol);
        let nv = steps_for(&along(&|t| self.point(uc, lo.1 + (hi.1 - lo.1) * t)), tol);
        let step = |n: usize, span: f64| (n > 1).then(|| span / n as f64);
        Layout {
            su,
            sv,
            ustep: step(nu, hi.0 - lo.0),
            vstep: step(nv, hi.1 - lo.1),
        }
    }
}
