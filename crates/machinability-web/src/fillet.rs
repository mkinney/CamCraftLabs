//! "Apply fix" for MACH-SHARP-CORNER on a STEP file (CamCraftLabs#264): rounds a sharp inside
//! corner with an exact circular fillet (a cylinder face and two circle arcs) and writes the
//! changed part as STEP. Only the simple case is done, and anything else is refused, never
//! approximated: a straight edge between two planes, each end on a third plane at right angles
//! to the edge, three edges at each end vertex, and room for the fillet on each wall.
//! Provenance: our own B-rep code on the shell types of monstertruck-io (Apache-2.0); a circle
//! tangent to two lines is plane geometry.

use crate::step::{self, p};
use machinability::geom::{V, add, dot, len, scale, sub, unit};
use monstertruck_io::step::load::Table;
use monstertruck_io::step::load::step_geometry::{
    BoundedCurve, Curve3D, ElementarySurface, Line, ParametricCurve, Point3, Surface,
};
use monstertruck_io::step::save::{
    CompleteStepDisplay, SiPrefix, StepHeaderDescriptor, StepMeasurementContext, StepModel,
};
use monstertruck_topology::compress::{CompressedEdge, CompressedShell, CompressedSolid};

type Shell = CompressedShell<Point3, Curve3D, Surface>;

#[path = "fillet_shell.rs"]
mod shell;
use shell::{apply, check_uses};

/// The changed part.
#[derive(Debug)]
pub struct Filleted {
    /// The STEP text of the changed part.
    pub step: String,
    /// The part as read back from `step` by the page's own reader.
    pub brep: machinability::brep::Brep,
    /// Corners rounded.
    pub corners: usize,
    /// Material the fillets add in exact geometry, mm^3 (`machinability::fix::fillet_area`
    /// times the edge length for each corner).
    pub added_volume: f64,
    /// How far the read-back volume may differ from `added_volume`: the mesh of the new round
    /// faces lies within the reader's deflection of the true surface.
    pub slack: f64,
}

/// One end of a corner edge: its vertex, the wall edges that meet there and the new points.
struct End {
    v: usize,
    ea: usize,
    eb: usize,
    ta: V,
    tb: V,
    centre: V,
}

struct Plan {
    e: usize,
    fb: usize,
    oa: bool,
    ends: [End; 2],
    r: f64,
    area: f64,
}

/// Rounds each corner edge whose midpoint (in mm) is in `corners` with radius `radius_mm`.
/// `before` is the part as `step::read` gave it from `text`; `stamp` is the time stamp written
/// into the STEP header.
pub fn fillet(
    text: &str,
    before: &machinability::brep::Brep,
    corners: &[V],
    radius_mm: f64,
    stamp: &str,
) -> Result<Filleted, String> {
    if !(radius_mm.is_finite() && radius_mm > 0.0) {
        return Err("the fillet radius must be a number above 0".into());
    }
    if corners.is_empty() {
        return Err("no corner to round".into());
    }
    let k = step::unit_scale(text)?;
    let prefix = if k == 1.0 {
        SiPrefix::Milli
    } else if k == 1000.0 {
        SiPrefix::None
    } else {
        return Err(
            "the fix writes millimetre and metre STEP files; this file is in inches".into(),
        );
    };
    let table = Table::from_step(text).map_err(|e| format!("the STEP file cannot be read: {e}"))?;
    let shells: Vec<_> = table.shell.values().collect();
    let [shell] = shells.as_slice() else {
        return Err("the fix takes a part with one solid; this file holds several".into());
    };
    let mut cs: Shell = table
        .to_compressed_shell(*shell)
        .map_err(|e| format!("the shell cannot be converted: {e}"))?;
    let r = radius_mm / k;
    let mut plans = Vec::new();
    for at in corners {
        let e = find_edge(&cs, scale(*at, 1.0 / k), 1e-3 / k)
            .ok_or_else(|| format!("no edge of the part at {}", show(*at)))?;
        let plan =
            plan(&cs, before, e, r).map_err(|why| format!("corner at {}: {why}", show(*at)))?;
        plans.push(plan);
    }
    let mut used: Vec<usize> = plans
        .iter()
        .flat_map(|p| p.ends.iter().map(|x| x.v))
        .collect();
    used.sort_unstable();
    if used.windows(2).any(|w| w[0] == w[1]) {
        return Err("two corners to round meet at one point; the fix does not do that case".into());
    }
    let old: Vec<(V, V)> = cs.edges.iter().map(|e| ends_of(&cs, e)).collect();
    let mut lines = Vec::new();
    for pl in &plans {
        lines.extend(apply(&mut cs, pl)?);
    }
    for &i in &lines {
        let (a, b) = (
            point(&cs, cs.edges[i].vertices.0)?,
            point(&cs, cs.edges[i].vertices.1)?,
        );
        if let Some(&(oa, ob)) = old.get(i)
            && (dot(sub(b, a), sub(ob, oa)) <= 0.0 || len(sub(b, a)) < 1e-3 / k)
        {
            return Err(
                "the fillets do not fit on the walls (a wall is too short for this radius)".into(),
            );
        }
        cs.edges[i].curve = Curve3D::Line(Line(pt(a), pt(b)));
    }
    check_uses(&cs)?;
    cs.vertex_stable_ids = None;
    cs.edge_stable_ids = None;
    cs.face_stable_ids = None;
    let added: f64 = plans.iter().map(|p| p.area * k * k * p.len_mm(k)).sum();
    let solid = CompressedSolid {
        boundaries: vec![cs],
        id_allocator: None,
        attributes: Default::default(),
    };
    let header = StepHeaderDescriptor {
        file_name: String::new(),
        time_stamp: stamp.to_string(),
        authors: Vec::new(),
        organization: Vec::new(),
        organization_system: "CamCraftLabs machinability".into(),
        authorization: String::new(),
    };
    let ctx = StepMeasurementContext {
        length_prefix: prefix,
        ..StepMeasurementContext::default()
    };
    let out = CompleteStepDisplay::new(
        StepModel::from(&solid).with_measurement_context(ctx),
        header,
    )
    .to_string();
    let after =
        step::read(&out).map_err(|e| format!("the changed part does not read back: {e}"))?;
    let slack = verify(before, &after, plans.len(), radius_mm, added)?;
    Ok(Filleted {
        step: out,
        brep: after,
        corners: plans.len(),
        added_volume: added,
        slack,
    })
}

impl Plan {
    fn len_mm(&self, k: f64) -> f64 {
        len(sub(self.ends[1].ta, self.ends[0].ta)) * k
    }
}

fn show(v: V) -> String {
    format!("({:.2}, {:.2}, {:.2}) mm", v[0], v[1], v[2])
}

fn pt(v: V) -> Point3 {
    Point3::new(v[0], v[1], v[2])
}

fn point(cs: &Shell, i: usize) -> Result<V, String> {
    cs.vertices
        .get(i)
        .map(|x| p(*x))
        .ok_or_else(|| "a broken vertex index".to_string())
}

fn ends_of(cs: &Shell, e: &CompressedEdge<Curve3D>) -> (V, V) {
    let get = |i: usize| cs.vertices.get(i).map(|x| p(*x)).unwrap_or([0.0; 3]);
    (get(e.vertices.0), get(e.vertices.1))
}

/// The edge whose end points have their midpoint within `tol` of `at` (file units). Only a
/// straight edge can be rounded, and its midpoint is that of its ends (`straight` checks it);
/// the ends are used because evaluating every curve of a large part is slow.
fn find_edge(cs: &Shell, at: V, tol: f64) -> Option<usize> {
    cs.edges.iter().position(|e| {
        let (a, b) = ends_of(cs, e);
        len(sub(scale(add(a, b), 0.5), at)) < tol
    })
}

/// True when the curve is a line (also as the 3D curve of a surface or intersection curve).
fn is_line(c: &Curve3D) -> bool {
    match c {
        Curve3D::Line(_) => true,
        Curve3D::SurfaceCurve(s) => is_line(s.leader()),
        Curve3D::IntersectionCurve(i) => is_line(i.leader()),
        _ => false,
    }
}

/// True when the edge is a line whose two ends are its curve's ends.
fn straight(cs: &Shell, e: usize) -> bool {
    let Some(edge) = cs.edges.get(e) else {
        return false;
    };
    let (a, b) = ends_of(cs, edge);
    let l = len(sub(b, a));
    let (t0, t1) = edge.curve.range_tuple();
    let (c0, c1) = (p(edge.curve.subs(t0)), p(edge.curve.subs(t1)));
    l > 0.0
        && is_line(&edge.curve)
        && len(sub(c0, a)) < 1e-9 * l.max(1.0)
        && len(sub(c1, b)) < 1e-9 * l.max(1.0)
}

fn is_plane(cs: &Shell, f: usize) -> bool {
    matches!(
        cs.faces.get(f).map(|x| &x.surface),
        Some(Surface::ElementarySurface(ElementarySurface::Plane(_)))
    )
}

/// The faces that use edge `e`, with the direction of each use. A boundary is stored for the
/// surface's own side, so a face turned against its surface (`orientation` false) runs its
/// edges the other way.
fn users(cs: &Shell, e: usize) -> Vec<(usize, bool)> {
    let mut out = Vec::new();
    for (i, f) in cs.faces.iter().enumerate() {
        for ei in f.boundaries.iter().flatten().filter(|x| x.index == e) {
            out.push((i, ei.orientation == f.orientation));
        }
    }
    out
}

fn plan(cs: &Shell, brep: &machinability::brep::Brep, e: usize, r: f64) -> Result<Plan, String> {
    if !straight(cs, e) {
        return Err("the corner edge is not straight".into());
    }
    let u = users(cs, e);
    let [(fa, oa), (fb, ob)] = u.as_slice() else {
        return Err("the corner edge does not join exactly two faces".into());
    };
    if oa == ob || !is_plane(cs, *fa) || !is_plane(cs, *fb) {
        return Err("the corner is not between two plane walls".into());
    }
    let edge = &cs.edges[e];
    let (a0, a1) = ends_of(cs, edge);
    let d = unit(sub(a1, a0));
    let mut ends = Vec::new();
    for v in [edge.vertices.0, edge.vertices.1] {
        let at = point(cs, v)?;
        let others: Vec<usize> = (0..cs.edges.len())
            .filter(|&i| i != e && (cs.edges[i].vertices.0 == v || cs.edges[i].vertices.1 == v))
            .collect();
        let [x, y] = others.as_slice() else {
            return Err("more than three edges meet at an end of the corner".into());
        };
        let on = |f: usize, i: usize| users(cs, i).iter().any(|(g, _)| *g == f);
        let (ea, eb) = if on(*fa, *x) && on(*fb, *y) {
            (*x, *y)
        } else if on(*fa, *y) && on(*fb, *x) {
            (*y, *x)
        } else {
            return Err("the walls do not end on the edges that meet the corner".into());
        };
        let end_faces: Vec<usize> = users(cs, ea)
            .iter()
            .map(|(f, _)| *f)
            .filter(|f| *f != *fa && users(cs, eb).iter().any(|(g, _)| g == f))
            .collect();
        let [fe] = end_faces.as_slice() else {
            return Err("the corner does not end on one face".into());
        };
        if !is_plane(cs, *fe) || !straight(cs, ea) || !straight(cs, eb) {
            return Err("the corner does not end on a plane face with straight edges".into());
        }
        let far = |i: usize| {
            let (p0, p1) = ends_of(cs, &cs.edges[i]);
            if cs.edges[i].vertices.0 == v { p1 } else { p0 }
        };
        let (ua, ub) = (unit(sub(far(ea), at)), unit(sub(far(eb), at)));
        if dot(ua, d).abs() > 1e-9 || dot(ub, d).abs() > 1e-9 {
            return Err("the corner's end face is not at right angles to the corner".into());
        }
        let cos = dot(ua, ub).clamp(-1.0, 1.0);
        let angle = cos.acos();
        if !(0.1..=3.0).contains(&angle) {
            return Err("the walls meet at an angle the fix does not round".into());
        }
        // The void must lie between the two walls: each wall's outward normal points to the other.
        let (na, nb) = (normal_of(brep, *fa)?, normal_of(brep, *fb)?);
        if dot(na, ub) <= 0.0 || dot(nb, ua) <= 0.0 {
            return Err("the corner is not an inside corner".into());
        }
        let t = r / (angle / 2.0).tan();
        if len(sub(far(ea), at)) <= t || len(sub(far(eb), at)) <= t {
            return Err("a wall is too short for this radius".into());
        }
        let bis = unit(add(ua, ub));
        ends.push(End {
            v,
            ea,
            eb,
            ta: add(at, scale(ua, t)),
            tb: add(at, scale(ub, t)),
            centre: add(at, scale(bis, r / (angle / 2.0).sin())),
        });
    }
    let [e0, e1]: [End; 2] = ends
        .try_into()
        .map_err(|_| "an edge without two ends".to_string())?;
    let angle = dot(unit(sub(e0.ta, e0.centre)), unit(sub(e0.tb, e0.centre)))
        .clamp(-1.0, 1.0)
        .acos();
    let area = machinability::fix::fillet_area(r, std::f64::consts::PI - angle);
    Ok(Plan {
        e,
        fb: *fb,
        oa: *oa,
        ends: [e0, e1],
        r,
        area,
    })
}

fn normal_of(brep: &machinability::brep::Brep, f: usize) -> Result<V, String> {
    brep.faces
        .get(f)
        .map(|x| x.normal)
        .ok_or_else(|| "a face is missing".to_string())
}

/// The reader's own checks on the changed part: one new cylinder face of the radius for each
/// corner, and the volume grown by the fillets within the mesh tolerance. Gives that tolerance.
fn verify(
    before: &machinability::brep::Brep,
    after: &machinability::brep::Brep,
    corners: usize,
    r: f64,
    added: f64,
) -> Result<f64, String> {
    let cyl = |b: &machinability::brep::Brep| {
        b.faces
            .iter()
            .filter(|f| {
                f.kind == "cylinder"
                    && f.radius.is_some_and(|x| (x - r).abs() < 1e-6)
                    && f.concave == Some(true)
            })
            .count()
    };
    if after.faces.len() != before.faces.len() + corners || cyl(after) != cyl(before) + corners {
        return Err("the changed part does not read back with one round face per corner; nothing was written".into());
    }
    // The mesh of a round face lies within the deflection of the true surface.
    let slack: f64 = after
        .faces
        .iter()
        .skip(before.faces.len())
        .map(|f| f.area * step::DEFLECTION)
        .sum::<f64>()
        + 1e-6 * before.volume;
    let grown = after.volume - before.volume;
    if (grown - added).abs() > slack {
        return Err(format!(
            "the changed part's volume grew by {grown:.3} mm^3, not the {added:.3} mm^3 of the fillets; nothing was written"
        ));
    }
    Ok(slack)
}
