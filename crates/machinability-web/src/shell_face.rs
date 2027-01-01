//! One face of a STEP shell as a face of the B-rep facts: its mesh, its exact area, its normal and
//! what a plane, a cylinder and a torus give (split from step.rs, CamCraftLabs#1630).
//! Provenance: our own code on the monstertruck-io geometry types (Apache-2.0).

use crate::chart::{GenericChart, cylinder_chart, plane_chart, torus_tube};
use crate::mesh::{self, Chart};
use crate::step::{DEFLECTION, p};
use crate::surfaces::surface_kind;
use machinability::brep::Face;
use machinability::geom::{V, add, cross, dot, len, scale, sub, unit};
use monstertruck_io::step::load::step_geometry::{ElementarySurface, Surface};
use monstertruck_topology::compress::{CompressedEdgeIndex, CompressedFace};

/// Whether the boundary is nothing but seams, each gone along there and back: the surface is cut
/// open along them and ends nowhere (a full sphere or a full ring).
fn is_seams(boundaries: &[Vec<CompressedEdgeIndex>]) -> bool {
    let all = || boundaries.iter().flatten();
    // A loop without an edge is a damaged one.
    boundaries.iter().all(|b| !b.is_empty())
        && all().all(|e| {
            let again = |o: &&CompressedEdgeIndex| o.index == e.index;
            all().filter(again).count() == 2
                && all().any(|o| o.index == e.index && o.orientation != e.orientation)
        })
}

/// The face `f`, number `id` of the part, from the points of the edges for the mesh and the finer
/// ones for the area; `k` is the millimetres of a model unit and `tol` the deflection in model units.
/// Only a face that is `alone` in its shell can be a whole closed surface: next to another face it
/// ends somewhere, and has a boundary there.
pub fn read(
    id: usize,
    (f, alone): (&CompressedFace<Surface>, bool),
    (polylines, fine): (&[Vec<V>], &[Vec<V>]),
    k: f64,
    tol: f64,
) -> Result<Face, String> {
    let closed = is_seams(&f.boundaries);
    if closed && !alone {
        return Err("the face has no boundary".into());
    }
    let bounds = |lines: &[Vec<V>]| {
        if closed {
            Vec::new()
        } else {
            loops(&f.boundaries, lines)
        }
    };
    let sign = if f.orientation { 1.0 } else { -1.0 };
    let kind = surface_kind(&f.surface);
    let chart: Box<dyn Chart + '_> = match &f.surface {
        Surface::ElementarySurface(ElementarySurface::Plane(pl)) => Box::new(plane_chart(pl)),
        Surface::ElementarySurface(ElementarySurface::CylindricalSurface(c)) => {
            Box::new(cylinder_chart(c, &f.surface)?)
        }
        // How far an edge of the file may lie off its face does not follow the mesh asked for.
        _ => Box::new(GenericChart::new(&f.surface, DEFLECTION / k)),
    };
    let m = mesh::mesh_face(chart.as_ref(), &bounds(polylines), sign, tol)?;
    let vertices: Vec<V> = m.vertices.iter().map(|v| scale(*v, k)).collect();
    let mut face = Face {
        tolerance: 0.0,
        id,
        kind: kind.into(),
        area: 0.0,
        normal: [0.0; 3],
        origin: None,
        axis: None,
        radius: None,
        concave: None,
        vertices,
        triangles: m.triangles,
    };
    let (area, nsum, big) = face_sums(&face);
    // Planes and cylinders: exact from the fine boundary; freeform faces: integrated over
    // the surface in (u, v) (CamCraftLabs#258); else the mesh area.
    face.area = mesh::boundary_area(chart.as_ref(), &bounds(fine))
        .or(m.area)
        .map(|a| a * k * k)
        .unwrap_or(area);
    // A freeform face takes the surface normal at the middle of its (u, v) box, as the
    // OpenCascade reader does: the largest triangle of a curved wall leans by its chord
    // error, and a wall that leans down reads as an overhang (CamCraftLabs#258).
    let mid = m.mid_normal;
    face.normal = match kind {
        "plane" => unit(nsum),
        "cylinder" => big.1,
        _ if len(mid) > 1e-12 && mid.iter().all(|x| x.is_finite()) => unit(mid),
        _ => big.1,
    };
    if let Surface::ElementarySurface(ElementarySurface::Plane(pl)) = &f.surface {
        face.origin = Some(scale(p(pl.origin()), k));
    }
    if let Surface::ElementarySurface(ElementarySurface::CylindricalSurface(c)) = &f.surface {
        let ch = cylinder_chart(c, &f.surface)?;
        let (o, a) = (scale(ch.o, k), ch.axis);
        face.origin = Some(o);
        face.axis = Some(a);
        face.radius = Some(ch.r * k);
        // a hole or pocket wall when the outward normal points to the axis
        let d = sub(big.2, o);
        let radial = sub(d, scale(a, dot(d, a)));
        face.concave = Some(dot(radial, big.1) < 0.0);
    }
    // The round that a torus is (CamCraftLabs#1081).
    if let Some((r, away)) = torus_tube(&f.surface) {
        face.radius = Some(r * k);
        face.concave = Some(away != f.orientation);
    }
    Ok(face)
}

/// Whether the points of an edge lie on the plane or the cylinder of the face, within `tol`. The chart of
/// another surface refuses a point that does not lie on it when the face is read.
pub fn lies_on(f: &CompressedFace<Surface>, line: &[V], tol: f64) -> bool {
    match &f.surface {
        Surface::ElementarySurface(ElementarySurface::Plane(pl)) => {
            let chart = plane_chart(pl);
            let n = unit(cross(chart.x, chart.y));
            line.iter().all(|q| dot(sub(*q, chart.o), n).abs() <= tol)
        }
        Surface::ElementarySurface(ElementarySurface::CylindricalSurface(c)) => {
            let off = |ch: &mesh::CylinderChart, q: V| {
                let d = sub(q, ch.o);
                (len(sub(d, scale(ch.axis, dot(d, ch.axis)))) - ch.r).abs()
            };
            cylinder_chart(c, &f.surface).is_ok_and(|ch| line.iter().all(|q| off(&ch, *q) <= tol))
        }
        _ => true,
    }
}

/// The boundary loops of a face as 3D points (not closed), from the edge polylines.
pub fn loops(boundaries: &[Vec<CompressedEdgeIndex>], polylines: &[Vec<V>]) -> Vec<Vec<V>> {
    boundaries
        .iter()
        .map(|bd| {
            let mut pts = Vec::new();
            for ei in bd {
                let Some(line) = polylines.get(ei.index) else {
                    continue;
                };
                let mut seg = line.clone();
                if !ei.orientation {
                    seg.reverse();
                }
                seg.pop(); // the next edge starts here
                pts.extend(seg);
            }
            pts
        })
        .collect()
}

/// Area, area-weighted normal sum, and the largest triangle (area, unit normal, centre).
fn face_sums(f: &Face) -> (f64, V, (f64, V, V)) {
    let (mut area, mut nsum, mut big) = (0.0, [0.0; 3], (0.0, [0.0; 3], [0.0; 3]));
    for t in &f.triangles {
        let (Some(a), Some(b), Some(c)) = (
            f.vertices.get(t[0]),
            f.vertices.get(t[1]),
            f.vertices.get(t[2]),
        ) else {
            continue;
        };
        let x = cross(sub(*b, *a), sub(*c, *a));
        let l = len(x) / 2.0;
        area += l;
        nsum = add(nsum, scale(x, 0.5));
        if l > big.0 {
            big = (l, unit(x), scale(add(add(*a, *b), *c), 1.0 / 3.0));
        }
    }
    (area, nsum, big)
}
