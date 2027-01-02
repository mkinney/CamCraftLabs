//! The (u, v) maps of the STEP surfaces for the mesher: exact maps for planes and cylinders,
//! and a numeric map (the surface's own evaluation and point search) for the other kinds.
//! Provenance: our own code on the monstertruck-io geometry types (Apache-2.0).

use crate::mesh::{Chart, CylinderChart, Layout, PlaneChart, steps_for};
use crate::step::p;
use machinability::geom::{V, add, cross, dot, len, scale, sub, unit};
use monstertruck_io::step::load::step_geometry::{
    CylindricalSurface, ElementarySurface, InnerSpace, ParametricSurface, ParametricSurface3D,
    Plane, Point3, SearchNearestParameter, Surface, SurfaceParameter, Transform,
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

/// The radius of the tube of a STEP `toroidal_surface` (model units), and whether the surface's
/// normal points away from the middle of the tube. None for any other surface.
pub fn torus_tube(surface: &Surface) -> Option<(f64, bool)> {
    let Surface::ElementarySurface(ElementarySurface::ToroidalSurface(_)) = surface else {
        return None;
    };
    // v goes round the tube (ISO 10303-42): two points half a turn apart are a diameter.
    let (a, b) = (
        p(surface.subs(0.0, 0.0)),
        p(surface.subs(0.0, std::f64::consts::PI)),
    );
    let r = len(sub(a, b)) / 2.0;
    let away = dot(w(surface.normal(0.0, 0.0)), sub(a, b)) > 0.0;
    (r > 1e-9 && r.is_finite()).then_some((r, away))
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

/// Any other surface (cone, sphere, torus, B-spline, rational B-spline, swept): (u, v) by the
/// surface's own nearest-point search, started from a coarse search of our own when the
/// surface's search finds nothing (a B-spline face's first boundary point has no hint).
pub struct GenericChart<'a> {
    s: &'a Surface,
    /// Largest distance from a boundary point to its surface (model units): the default
    /// mesh tolerance, so a boundary that the default mesh would not tell from the surface is on
    /// it.
    on: f64,
}

/// Samples each way of the coarse nearest-point search.
const PRESEARCH: usize = 16;
/// Most grid steps each way that the layout refines to (the grid itself is capped in mesh.rs).
const MAX_STEPS: usize = 256;

impl<'a> GenericChart<'a> {
    pub fn new(s: &'a Surface, on: f64) -> Self {
        GenericChart { s, on }
    }

    fn dist(&self, q: V, uv: (f64, f64)) -> f64 {
        len(sub(self.point(uv.0, uv.1), q))
    }

    /// The sample of a coarse grid over the surface's parameter range nearest to `q`.
    fn presearch(&self, q: V) -> Option<(f64, f64)> {
        let (ur, vr) = self.s.try_range_tuple();
        let ((u0, u1), (v0, v1)) = (ur?, vr?);
        if ![u0, u1, v0, v1].iter().all(|x| x.is_finite()) {
            return None;
        }
        let mut best: Option<((f64, f64), f64)> = None;
        for i in 0..=PRESEARCH {
            for j in 0..=PRESEARCH {
                let t = |a: f64, b: f64, k: usize| a + (b - a) * k as f64 / PRESEARCH as f64;
                let uv = (t(u0, u1, i), t(v0, v1, j));
                let d = self.dist(q, uv);
                if best.is_none_or(|(_, bd)| d < bd) {
                    best = Some((uv, d));
                }
            }
        }
        best.map(|(uv, _)| uv)
    }

    /// The (u, v) of a cone's tip: every u is right there, so it takes the hint's. The point search
    /// finds nothing at the tip, where the surface has no derivative along u, and the tip can be
    /// far outside the range of v that the coarse search covers (mkinney/nc2sc#47). The lines of
    /// the cone at u and half a turn on are straight in v and meet at the tip.
    fn apex(&self, hint: Option<(f64, f64)>) -> Option<(f64, f64)> {
        let Surface::ElementarySurface(ElementarySurface::ConicalSurface(_)) = self.s else {
            return None;
        };
        let u = hint.map_or(0.0, |h| h.0);
        let across = |v: f64| sub(self.point(u, v), self.point(u + std::f64::consts::PI, v));
        let (d0, d1) = (across(0.0), across(1.0));
        let slope = sub(d1, d0);
        let v = -dot(d0, slope) / dot(slope, slope);
        v.is_finite().then_some((u, v))
    }

    /// The exact (u, v) of a point of a cone away from its tip: the point after the tip is searched
    /// from the tip, where the search finds nothing (mkinney/nc2sc#140). u is the angle round the
    /// axis and v comes from the height over the tip. Try it after [`Self::apex`]: a tip that is
    /// rounded in the file gets a (u, v) beside the tip here, and the loop then has no pole.
    fn on_cone(&self, q: V) -> Option<(f64, f64)> {
        let (_, tip_v) = self.apex(None)?;
        // The way along the line at u for one unit of v.
        let line = |u: f64| sub(self.point(u, 1.0), self.point(u, 0.0));
        let (l0, l2) = (line(0.0), line(std::f64::consts::PI));
        let (axis, x) = (scale(add(l0, l2), 0.5), scale(sub(l0, l2), 0.5));
        let y = sub(line(std::f64::consts::FRAC_PI_2), axis);
        let d = sub(q, self.point(0.0, tip_v));
        let dv = dot(d, axis) / dot(axis, axis);
        // Past the tip the lines are on the other side of the axis.
        let (dx, dy) = (dot(d, x) * dv.signum(), dot(d, y) * dv.signum());
        let (u, v) = (dy.atan2(dx), tip_v + dv);
        (u.is_finite() && v.is_finite()).then_some((u, v))
    }

    /// The largest distance between the surface and the two triangles of each cell of an
    /// `nu` x `nv` grid over the box, at the centroids of the triangles of either diagonal, and
    /// at the middle of the cell edges along u and along v: (along u, along v, across).
    fn cell_errors(&self, lo: (f64, f64), hi: (f64, f64), nu: usize, nv: usize) -> (f64, f64, f64) {
        // At most 24 x 24 cells are checked, spread over the grid.
        let pick = |n: usize| -> Vec<usize> {
            let m = n.min(24);
            (0..m).map(|k| k * n / m).collect()
        };
        let at = |i: f64, j: f64| {
            self.point(
                lo.0 + (hi.0 - lo.0) * i / nu as f64,
                lo.1 + (hi.1 - lo.1) * j / nv as f64,
            )
        };
        let mean = |ps: &[V]| {
            let k = 1.0 / ps.len() as f64;
            ps.iter().fold([0.0; 3], |a, p| {
                [a[0] + p[0] * k, a[1] + p[1] * k, a[2] + p[2] * k]
            })
        };
        let (mut eu, mut ev, mut et) = (0.0f64, 0.0f64, 0.0f64);
        for i in pick(nu) {
            for j in pick(nv) {
                let (x, y) = (i as f64, j as f64);
                let (p00, p10, p01, p11) = (
                    at(x, y),
                    at(x + 1.0, y),
                    at(x, y + 1.0),
                    at(x + 1.0, y + 1.0),
                );
                eu = eu.max(len(sub(at(x + 0.5, y), mean(&[p00, p10]))));
                ev = ev.max(len(sub(at(x, y + 0.5), mean(&[p00, p01]))));
                let third = 1.0 / 3.0;
                for (c, tri) in [
                    ((third, third), [p00, p10, p01]),
                    ((2.0 * third, 2.0 * third), [p11, p01, p10]),
                    ((2.0 * third, third), [p00, p10, p11]),
                    ((third, 2.0 * third), [p00, p11, p01]),
                ] {
                    et = et.max(len(sub(at(x + c.0, y + c.1), mean(&tri))));
                }
            }
        }
        (eu, ev, et)
    }
}

impl Chart for GenericChart<'_> {
    fn uv(&self, q: V, hint: Option<(f64, f64)>) -> Option<(f64, f64)> {
        let pt = Point3::from(q);
        let search = |h: Option<(f64, f64)>| {
            SearchNearestParameter::<SurfaceParameter>::search_nearest_parameter(self.s, pt, h, 100)
        };
        let near = |uv: Option<(f64, f64)>| uv.filter(|uv| self.dist(q, *uv) <= self.on);
        if let Some(uv) = near(search(hint)) {
            return Some(uv);
        }
        let start = self.presearch(q);
        near(start.and_then(|s| search(Some(s))))
            .or_else(|| near(start))
            .or_else(|| near(self.apex(hint)))
            .or_else(|| near(self.on_cone(q)))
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
    fn range(&self) -> Option<((f64, f64), (f64, f64))> {
        let ((u0, u1), (v0, v1)) = {
            let (u, v) = self.s.try_range_tuple();
            (u?, v?)
        };
        let ends = [u0, u1, v0, v1].iter().all(|x| x.is_finite());
        ends.then_some(((u0, v0), (u1, v1)))
    }
    fn freeform(&self) -> bool {
        !matches!(self.s, Surface::ElementarySurface(_))
    }
    fn area_element(&self, u: f64, v: f64) -> Option<f64> {
        let a = len(cross(w(self.s.uder(u, v)), w(self.s.vder(u, v))));
        a.is_finite().then_some(a)
    }
    fn layout(&self, lo: (f64, f64), hi: (f64, f64), tol: f64) -> Layout {
        let (uc, vc) = ((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0);
        let su = len(w(self.s.uder(uc, vc))).max(1e-9);
        let sv = len(w(self.s.vder(uc, vc))).max(1e-9);
        let along =
            |f: &dyn Fn(f64) -> V| -> Vec<V> { (0..=64).map(|i| f(i as f64 / 64.0)).collect() };
        // The turn and chord of five lines each way (a B-spline bends differently across it).
        let (mut nu, mut nv) = (1, 1);
        for k in 0..=4 {
            let f = k as f64 / 4.0;
            let (u, v) = (lo.0 + (hi.0 - lo.0) * f, lo.1 + (hi.1 - lo.1) * f);
            nu = nu.max(steps_for(
                &along(&|t| self.point(lo.0 + (hi.0 - lo.0) * t, v)),
                tol,
            ));
            nv = nv.max(steps_for(
                &along(&|t| self.point(u, lo.1 + (hi.1 - lo.1) * t)),
                tol,
            ));
        }
        // Then finer until the triangles of every cell are within `tol` of the surface: a
        // twisted face (a saddle, a loft between turned sections) has straight lines both
        // ways and still bends between them.
        // One way at a time: the bend along u (or v) also shows across the cell, and points
        // added the straight way of a ruled face (an extruded logo wall) would lean its
        // triangles off the rulings; both ways only for a bend left across the cell (a twist).
        for _ in 0..16 {
            let (eu, ev, et) = self.cell_errors(lo, hi, nu, nv);
            let (u_max, v_max) = (nu >= MAX_STEPS, nv >= MAX_STEPS);
            if eu > tol && !u_max {
                nu = (nu * 2).min(MAX_STEPS);
            } else if ev > tol && !v_max {
                nv = (nv * 2).min(MAX_STEPS);
            } else if et > tol && !(u_max && v_max) {
                nu = (nu * 2).min(MAX_STEPS);
                nv = (nv * 2).min(MAX_STEPS);
            } else {
                break;
            }
        }
        // The Delaunay triangles join near points, not the corners of a cell: on a narrow cone (many
        // steps round it, few along it) they run across the cone and off its surface. With square
        // cells they stay close to the cells that were checked above. Only for a mesh finer than
        // the default one: the pages and plugins have pinned results on that (CamCraftLabs#668).
        let cell = |n: usize, span: f64| if n > 1 { n as f64 / span } else { 1e-3 / span };
        let (su, sv) = if tol < self.on && (nu > 1 || nv > 1) {
            (cell(nu, hi.0 - lo.0), cell(nv, hi.1 - lo.1))
        } else {
            (su, sv)
        };
        let step = |n: usize, span: f64| (n > 1).then_some(span / n as f64);
        Layout {
            su,
            sv,
            ustep: step(nu, hi.0 - lo.0),
            vstep: step(nv, hi.1 - lo.1),
        }
    }
}

/// The normal of a face's surface at a 3D point of the face, turned to the face's own outward
/// sense by `orientation`, as the mesher does: the chart of the surface finds (u, v) of the point
/// and its normal there. None when the point lies further than `on` from the surface or the
/// normal is not a unit vector (CamCraftLabs#1081, the edge normals of the B-rep).
pub fn normal_at(surface: &Surface, orientation: bool, point: V, on: f64) -> Option<V> {
    let chart: Box<dyn Chart + '_> = match surface {
        Surface::ElementarySurface(ElementarySurface::Plane(pl)) => Box::new(plane_chart(pl)),
        Surface::ElementarySurface(ElementarySurface::CylindricalSurface(c)) => {
            Box::new(cylinder_chart(c, surface).ok()?)
        }
        _ => Box::new(GenericChart::new(surface, on)),
    };
    let (u, v) = chart.uv(point, None)?;
    let n = chart.normal(u, v);
    (len(n) > 0.5 && n.iter().all(|x| x.is_finite()))
        .then(|| unit(n))
        .map(|n| if orientation { n } else { scale(n, -1.0) })
}

#[cfg(test)]
#[path = "chart_tests.rs"]
mod tests;
