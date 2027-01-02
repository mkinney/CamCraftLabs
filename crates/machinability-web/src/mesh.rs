//! Our own face mesher: each face is triangulated in its own (u, v) plane with a constrained
//! Delaunay triangulation and mapped back to 3D; boundary points come from the shared edge
//! polylines, so the faces meet without gaps. Provenance: our own code on the textbook method
//! (parameter-space constrained Delaunay triangulation); the `spade` crate triangulates.

use crate::uvloop::{align, clearance, closed_loop, densify, grid, inside, open_poles};
use crate::whole::range_loop;
use machinability::geom::{V, add, cross, dot, len, scale, sub};
use spade::{ConstrainedDelaunayTriangulation, Point2, Triangulation};

/// Largest angle between neighbour points of an edge or a curved face, in radians (the same
/// angular deflection as the OpenCascade reader, tools/step-reader/step_to_json.py).
pub const ANGLE: f64 = 0.3;

/// The (u, v) map of one face's surface.
pub trait Chart {
    /// (u, v) of a point on the surface; `hint` is the (u, v) of the boundary point before.
    fn uv(&self, p: V, hint: Option<(f64, f64)>) -> Option<(f64, f64)>;
    /// The surface point at (u, v).
    fn point(&self, u: f64, v: f64) -> V;
    /// The normal of the surface at (u, v), in the sense of the face's surface.
    fn normal(&self, u: f64, v: f64) -> V;
    /// The period of u and of v, when the surface closes on itself.
    fn periods(&self) -> (Option<f64>, Option<f64>);
    /// The whole range of (u, v), when it has an end on every side.
    fn range(&self) -> Option<((f64, f64), (f64, f64))> {
        None
    }
    /// Factors for u and v before the triangulation (a ruled direction is pressed flat so
    /// that the triangles run along it), and the steps of the interior grid (None: no grid
    /// lines in that direction).
    fn layout(&self, lo: (f64, f64), hi: (f64, f64), tol: f64) -> Layout;
    /// True when (u, v) lengths are surface lengths (plane, cylinder): then the area inside the
    /// boundary in (u, v) is the face area.
    fn isometric(&self) -> bool {
        false
    }
    /// True for a surface that is none of the elementary ones: a B-spline or a swept one.
    fn freeform(&self) -> bool {
        false
    }
    /// |dS/du x dS/dv| at (u, v): the surface area per unit of (u, v) area, when known.
    fn area_element(&self, _u: f64, _v: f64) -> Option<f64> {
        None
    }
}

/// The face area from its boundary in (u, v) (shoelace formula), for an isometric chart.
pub fn boundary_area(chart: &dyn Chart, loops: &[Vec<V>]) -> Option<f64> {
    if !chart.isometric() {
        return None;
    }
    let (pu, pv) = chart.periods();
    let mut total = 0.0;
    for lp in loops {
        let mut hint = None;
        let mut uv = Vec::with_capacity(lp.len());
        for p in lp {
            let mut q = chart.uv(*p, hint)?;
            if let Some(h) = hint {
                q = (unwrap(q.0, h.0, pu), unwrap(q.1, h.1, pv));
            }
            uv.push(q);
            hint = Some(q);
        }
        for i in 0..uv.len() {
            let (a, b) = (uv[i], uv[(i + 1) % uv.len()]);
            total += a.0 * b.1 - b.0 * a.1;
        }
    }
    Some(total.abs() / 2.0)
}

#[derive(Debug, Clone, Copy)]
pub struct Layout {
    pub su: f64,
    pub sv: f64,
    pub ustep: Option<f64>,
    pub vstep: Option<f64>,
}

/// A plane: u and v in mm along two unit axes.
pub struct PlaneChart {
    pub o: V,
    pub x: V,
    pub y: V,
}

impl Chart for PlaneChart {
    fn uv(&self, p: V, _: Option<(f64, f64)>) -> Option<(f64, f64)> {
        let d = sub(p, self.o);
        Some((dot(d, self.x), dot(d, self.y)))
    }
    fn point(&self, u: f64, v: f64) -> V {
        add(self.o, add(scale(self.x, u), scale(self.y, v)))
    }
    fn normal(&self, _: f64, _: f64) -> V {
        cross(self.x, self.y)
    }
    fn periods(&self) -> (Option<f64>, Option<f64>) {
        (None, None)
    }
    fn layout(&self, _: (f64, f64), _: (f64, f64), _: f64) -> Layout {
        Layout {
            su: 1.0,
            sv: 1.0,
            ustep: None,
            vstep: None,
        }
    }
    fn isometric(&self) -> bool {
        true
    }
}

/// A cylinder: u is the arc length round the axis (mm), v the height along it (mm).
pub struct CylinderChart {
    pub o: V,
    pub axis: V,
    pub x: V,
    pub y: V,
    pub r: f64,
    /// +1 when the surface normal points away from the axis, -1 when it points to it.
    pub sense: f64,
}

impl Chart for CylinderChart {
    fn uv(&self, p: V, hint: Option<(f64, f64)>) -> Option<(f64, f64)> {
        let d = sub(p, self.o);
        let mut a = dot(d, self.y).atan2(dot(d, self.x)) * self.r;
        if let Some((h, _)) = hint {
            let period = std::f64::consts::TAU * self.r;
            a += ((h - a) / period).round() * period;
        }
        Some((a, dot(d, self.axis)))
    }
    fn point(&self, u: f64, v: f64) -> V {
        let t = u / self.r;
        let radial = add(scale(self.x, t.cos()), scale(self.y, t.sin()));
        add(self.o, add(scale(self.axis, v), scale(radial, self.r)))
    }
    fn normal(&self, u: f64, _: f64) -> V {
        let t = u / self.r;
        scale(
            add(scale(self.x, t.cos()), scale(self.y, t.sin())),
            self.sense,
        )
    }
    fn periods(&self) -> (Option<f64>, Option<f64>) {
        (Some(std::f64::consts::TAU * self.r), None)
    }
    fn layout(&self, _: (f64, f64), _: (f64, f64), _: f64) -> Layout {
        // The cylinder is straight along v: pressing v flat makes each triangle span one step
        // of the boundary round the axis, so no interior point is needed.
        Layout {
            su: 1.0,
            sv: 1e-3,
            ustep: None,
            vstep: None,
        }
    }
    fn isometric(&self) -> bool {
        true
    }
}

/// Number of equal parameter steps for a curve: at most `ANGLE` of turn per step and at most
/// `tol` between the chord and the curve. `pts` are points at equal parameter steps.
pub fn steps_for(pts: &[V], tol: f64) -> usize {
    let (mut turn, mut length) = (0.0, 0.0);
    for w in pts.windows(3) {
        let (a, b) = (sub(w[1], w[0]), sub(w[2], w[1]));
        let (la, lb) = (len(a), len(b));
        if la > 1e-12 && lb > 1e-12 {
            turn += (dot(a, b) / (la * lb)).clamp(-1.0, 1.0).acos();
        }
        length += la;
    }
    if let Some(w) = pts.windows(2).last() {
        length += len(sub(w[1], w[0]));
    }
    if turn < 1e-6 {
        return 1;
    }
    let mut n = (turn / ANGLE).ceil();
    let radius = length / turn;
    if tol < radius {
        n = n.max((turn / (2.0 * (1.0 - tol / radius).acos())).ceil());
    }
    (n as usize).clamp(1, 4096)
}

/// One triangulated face: 3D points and triangles, with the outward sense of `sign`
/// (+1: the face normal is the surface normal; -1: it is the reverse).
pub struct FaceMesh {
    pub vertices: Vec<V>,
    pub triangles: Vec<[usize; 3]>,
    /// The surface area inside the boundary, integrated in (u, v), when the chart gives its
    /// area element (a freeform face: the mesh area would count the chords' small folds).
    pub area: Option<f64>,
    /// The outward surface normal at the middle of the face's (u, v) box: the normal the
    /// OpenCascade reader gives a face (tools/step-reader/step_to_json.py, at the middle of
    /// the UV bounds).
    pub mid_normal: V,
}

/// The (u, v) of one boundary loop's points.
type UvLoop = Vec<(f64, f64)>;

/// Triangulates a face from its boundary loops (3D points, in loop order, not closed). A face with
/// no loop is the whole of a closed surface (whole.rs).
pub fn mesh_face(
    chart: &dyn Chart,
    loops: &[Vec<V>],
    sign: f64,
    tol: f64,
) -> Result<FaceMesh, String> {
    let (pu, pv) = chart.periods();
    // The 3D loops kept, in step with `uv_loops` (a loop under 3 points is dropped from both).
    let mut kept: Vec<Vec<V>> = Vec::new();
    let mut uv_loops: Vec<Vec<(f64, f64)>> = Vec::new();
    for lp in loops {
        let mut out: Vec<(f64, f64)> = Vec::with_capacity(lp.len());
        let mut hint = uv_loops.first().and_then(|l| l.first().copied());
        for p in lp {
            let mut q = chart
                .uv(*p, hint)
                .ok_or("a boundary point is not on its surface")?;
            if let Some(h) = hint {
                q = (unwrap(q.0, h.0, pu), unwrap(q.1, h.1, pv));
            }
            out.push(q);
            hint = Some(q);
        }
        let (lp, out) = closed_loop(chart, lp.clone(), out)
            .ok_or("a closed band without a seam edge (not read in the browser yet)")?;
        if out.len() >= 3 {
            kept.push(lp);
            uv_loops.push(out);
        }
    }
    // Each loop after the first is put into the first loop's range along a coordinate the surface
    // repeats on: an opening further than half a period from the first loop's start would
    // otherwise be unrolled outside the band of the face, and its triangles dropped (CamCraftLabs#1650).
    align(&mut uv_loops, (pu, pv));
    // A boundary whose loops came to nothing is no boundary, and not that of the whole surface.
    let whole = loops.is_empty();
    if uv_loops.is_empty() && !whole {
        return Err("the face has no boundary".into());
    }
    if whole {
        let (lp, uvs) = range_loop(chart, tol).ok_or("the face has no boundary")?;
        kept.push(lp);
        uv_loops.push(uvs);
    }
    let (mut lo, mut hi) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
    for q in uv_loops.iter().flatten() {
        lo = (lo.0.min(q.0), lo.1.min(q.1));
        hi = (hi.0.max(q.0), hi.1.max(q.1));
    }
    let (kept, uv_loops): (Vec<Vec<V>>, Vec<UvLoop>) = kept
        .iter()
        .zip(&uv_loops)
        .map(|(lp, uvs)| open_poles(chart, lp, uvs, lo, hi, 1e-6))
        .unzip();
    let lay = chart.layout(lo, hi, tol);
    // With an interior grid, a long boundary segment (a straight edge has only its two ends)
    // would leave long triangles between it and the grid that cut through a curved face: the
    // segment gets points at the grid step, on its straight chord (so the neighbour face, which
    // has the same chord, meets it without a gap).
    let (kept, uv_loops): (Vec<Vec<V>>, Vec<UvLoop>) =
        if !whole && (lay.ustep.is_some() || lay.vstep.is_some()) {
            kept.iter()
                .zip(&uv_loops)
                .map(|(lp, uvs)| densify(lp, uvs, (lay.ustep, lay.vstep), chart.freeform()))
                .unzip()
        } else {
            (kept, uv_loops)
        };
    let at = |q: (f64, f64)| (q.0 * lay.su, q.1 * lay.sv);
    let scaled: Vec<Vec<(f64, f64)>> = uv_loops
        .iter()
        .map(|l| l.iter().map(|q| at(*q)).collect())
        .collect();

    let mut cdt: ConstrainedDelaunayTriangulation<Point2<f64>> =
        ConstrainedDelaunayTriangulation::new();
    let mut points: Vec<(V, (f64, f64))> = Vec::new();
    let mut insert = |cdt: &mut ConstrainedDelaunayTriangulation<Point2<f64>>,
                      s: (f64, f64),
                      p: V,
                      q: (f64, f64)| {
        let h = cdt
            .insert(Point2::new(snap(s.0), snap(s.1)))
            .map_err(|e| format!("triangulation: {e:?}"))?;
        if h.index() == points.len() {
            points.push((p, q));
        }
        Ok::<_, String>(h)
    };
    for ((lp, uvs), sc) in kept.iter().zip(&uv_loops).zip(&scaled) {
        let mut handles = Vec::with_capacity(lp.len());
        for ((p, q), s) in lp.iter().zip(uvs).zip(sc) {
            handles.push(insert(&mut cdt, *s, *p, *q)?);
        }
        for i in 0..handles.len() {
            let (a, b) = (handles[i], handles[(i + 1) % handles.len()]);
            if a != b && !cdt.exists_constraint(a, b) {
                if !cdt.can_add_constraint(a, b) {
                    return Err("the boundary crosses itself in the surface parameters".into());
                }
                cdt.add_constraint(a, b);
            }
        }
    }
    // Interior grid points of a curved face, away from the boundary.
    for u in grid(lo.0, hi.0, lay.ustep, lay.vstep.is_some()) {
        for v in grid(lo.1, hi.1, lay.vstep, lay.ustep.is_some()) {
            let s = at((u, v));
            let keep = lay
                .ustep
                .unwrap_or(f64::MAX)
                .min(lay.vstep.unwrap_or(f64::MAX))
                * 0.3;
            if inside(&scaled, s) && clearance(&scaled, s) > keep * lay.su.min(lay.sv) {
                insert(&mut cdt, s, chart.point(u, v), (u, v))?;
            }
        }
    }
    let mut triangles = Vec::new();
    let mut area = Some(0.0);
    for f in cdt.inner_faces() {
        let [a, b, c] = f.vertices().map(|h| h.fix().index());
        let (Some(pa), Some(pb), Some(pc)) = (points.get(a), points.get(b), points.get(c)) else {
            continue;
        };
        let centre = (
            (pa.1.0 + pb.1.0 + pc.1.0) / 3.0,
            (pa.1.1 + pb.1.1 + pc.1.1) / 3.0,
        );
        if !inside(&scaled, at(centre)) {
            continue;
        }
        let covers = surface_area(chart, pa.1, pb.1, pc.1);
        area = area.and_then(|sum| Some(sum + covers?));
        let n = cross(sub(pb.0, pa.0), sub(pc.0, pa.0));
        // A triangle flat in (u, v) but not in space joins points of one edge that rounding noise
        // (v of 3e-15 mm along a SolidCraft cylinder's end) keeps off a line, and lies across the
        // face (CamCraftLabs#314; a cone's end arc, #619): it covers none of the surface.
        let flat_uv = || chart.isometric().then(|| uv_area(pa.1, pb.1, pc.1));
        let flat = (covers.or_else(flat_uv)).is_some_and(|a| a < 1e-3 * len(n) / 2.0);
        if len(n) < 1e-12 || flat {
            continue;
        }
        let want = scale(chart.normal(centre.0, centre.1), sign);
        triangles.push(if dot(n, want) >= 0.0 {
            [a, b, c]
        } else {
            [a, c, b]
        });
    }
    Ok(FaceMesh {
        vertices: points.into_iter().map(|(p, _)| p).collect(),
        triangles,
        area,
        mid_normal: scale(chart.normal((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0), sign),
    })
}

/// The surface area over one (u, v) triangle: its (u, v) area times the area element, by the
/// three-point rule at the edge midpoints (exact for an element quadratic in u and v).
fn surface_area(chart: &dyn Chart, a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> Option<f64> {
    let uv_area = uv_area(a, b, c);
    let mid = |p: (f64, f64), q: (f64, f64)| ((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0);
    let mut sum = 0.0;
    for m in [mid(a, b), mid(b, c), mid(c, a)] {
        sum += chart.area_element(m.0, m.1)?;
    }
    Some(uv_area * sum / 3.0)
}

fn uv_area(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> f64 {
    ((b.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (b.1 - a.1)).abs() / 2.0
}

/// A (u, v) value for the triangulation: rounding noise near 0 (a SolidCraft STEP file can put a
/// cylinder's edge at v = 1e-41 mm, pressed to 1e-44 by the layout) is 0, because spade refuses a
/// coordinate that is not 0 but smaller than its `MIN_ALLOWED_VALUE` (about 1.8e-43) with
/// `TooSmall`. 1e-20 mm is far below any length that matters.
pub fn snap(x: f64) -> f64 {
    if x.abs() < 1e-20 { 0.0 } else { x }
}

fn unwrap(x: f64, near: f64, period: Option<f64>) -> f64 {
    match period {
        Some(p) if p > 0.0 => x + ((near - x) / p).round() * p,
        _ => x,
    }
}
