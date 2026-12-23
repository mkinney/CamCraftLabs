//! Reads a STEP file (ISO 10303-21, AP203/AP214/AP242 B-rep) into the B-rep facts of the
//! analysis (`machinability::brep::Brep`, the same form as the OpenCascade reader writes).
//! Provenance: our own code; the STEP parser and the B-rep conversion are the monstertruck-io
//! crate (Apache-2.0); the faces are meshed by our own mesher (mesh.rs).

use crate::chart::{GenericChart, cylinder_chart, normal_at, plane_chart, torus_tube};
// B-spline, rational B-spline and swept faces go through the generic chart (CamCraftLabs#258).
use crate::mesh::{self, Chart};
pub use crate::read_error::ReadError;
use crate::surfaces::{surface_kind, surface_name, unread_surface};
use machinability::brep::{Brep, Edge, Face};
use machinability::geom::{V, add, cross, dot, len, scale, sub, unit};
use monstertruck_io::step::load::Table;
use monstertruck_io::step::load::step_geometry::{
    BoundedCurve, Curve3D, ElementarySurface, ParametricCurve, Point3, Surface,
};
use monstertruck_topology::compress::{CompressedEdgeIndex, CompressedShell};

/// Largest STEP text that the page reads (bytes); larger files get a clean error.
pub const MAX_STEP_BYTES: usize = 64 * 1024 * 1024;
/// Mesh deflection in mm (the same as the OpenCascade reader, crates/machinability/src/reader.rs).
pub const DEFLECTION: f64 = 0.1;
/// The part of the deflection of [`read_within`] that one mesh step may use. Without it the worst
/// triangle of the test parts is 1.5 times the limit off a torus (tests/fine_round.rs).
const FINE_MARGIN: f64 = 0.6;
/// Largest number of mesh triangles that [`read`] takes (the web pages and the plugins).
pub const MAX_TRIANGLES: usize = 200_000;

pub fn p(x: Point3) -> V {
    [x.x, x.y, x.z]
}

/// Millimetres per model unit: millimetre files are 1, inch files 25.4, metre files 1000.
/// Any other length unit (centimetre, foot, ...) is refused: reading it as mm would make every
/// size, and every finding that depends on size, wrong by that factor.
pub fn unit_scale(text: &str) -> Result<f64, String> {
    let up = text.to_ascii_uppercase();
    let compact: String = up.chars().filter(|c| !c.is_whitespace()).collect();
    // A conversion-based unit (inch) names the unit; its factor is itself given in mm, so the
    // SI unit inside it must not be read as the file's unit. Only a conversion-based unit in a
    // LENGTH_UNIT entity counts: a degree angle unit (PLANE_ANGLE_UNIT) is not a length unit.
    for (at, _) in compact.match_indices("CONVERSION_BASED_UNIT(") {
        let start = compact[..at].rfind(';').map_or(0, |i| i + 1);
        let end = compact[at..].find(';').map_or(compact.len(), |i| at + i);
        if !compact[start..end].contains("LENGTH_UNIT(") {
            continue;
        }
        let rest = &compact[at + "CONVERSION_BASED_UNIT(".len()..];
        return if rest.starts_with("'INCH'") {
            Ok(25.4)
        } else {
            let name: String = rest.chars().skip(1).take_while(|c| *c != '\'').collect();
            Err(format!(
                "the length unit '{}' is not supported; the page reads millimetre, inch and metre files",
                name.to_lowercase()
            ))
        };
    }
    let mut found: Vec<f64> = Vec::new();
    for part in compact.split("SI_UNIT(").skip(1) {
        let args = part.split(')').next().unwrap_or("");
        let Some((prefix, unit)) = args.split_once(',') else {
            continue;
        };
        if unit != ".METRE." {
            continue; // an angle, area or volume unit
        }
        let k = match prefix {
            ".MILLI." => 1.0,
            "$" => 1000.0,
            other => {
                return Err(format!(
                    "the length unit SI_UNIT({other},.METRE.) is not supported; the page reads millimetre, inch and metre files"
                ));
            }
        };
        if !found.contains(&k) {
            found.push(k);
        }
    }
    match found.as_slice() {
        [k] => Ok(*k),
        [] => Err("the STEP file names no length unit".into()),
        _ => Err("the STEP file names more than one length unit".into()),
    }
}

/// Reads the STEP text. Faces that cannot be meshed are an error that names the face, and a part
/// of more than [`MAX_TRIANGLES`] is refused.
pub fn read(text: &str) -> Result<Brep, String> {
    read_capped(text, DEFLECTION, MAX_TRIANGLES).map_err(|e| e.to_string())
}

/// [`read`] with the mesh at most `deflection` mm from the curves and curved faces, for a caller
/// that measures against the mesh (gcode-sim, CamCraftLabs#668). It is never coarser than
/// [`DEFLECTION`]. A freeform face has at most 256 steps each way, so a very large one can be
/// further off. It takes any number of triangles: a caller with little memory uses
/// [`read_capped`].
pub fn read_within(text: &str, deflection: f64) -> Result<Brep, String> {
    read_capped(text, deflection, usize::MAX).map_err(|e| e.to_string())
}

/// [`read_within`], stopped at the first face that takes the mesh over `most` triangles, so that
/// a small file of many large faces does not use up the memory first (CamCraftLabs#760).
pub fn read_capped(text: &str, deflection: f64, most: usize) -> Result<Brep, ReadError> {
    if !(deflection.is_finite() && deflection > 0.0) {
        return Err("the mesh deflection must be a length above 0".into());
    }
    // The steps of the edges and of the faces' grids are each sized to a chord error, but a
    // triangle can be longer than a step: a margin keeps the triangles within the limit too.
    let deflection = if deflection < DEFLECTION {
        deflection * FINE_MARGIN
    } else {
        DEFLECTION
    };
    if text.len() > MAX_STEP_BYTES {
        return Err(format!(
            "the file is larger than {} MB",
            MAX_STEP_BYTES / (1024 * 1024)
        )
        .into());
    }
    let head = text.trim_start_matches('\u{feff}').trim_start();
    if !head.starts_with("ISO-10303-21") || !text.contains("DATA;") {
        return Err("this is not a STEP file (ISO-10303-21 with a DATA section)".into());
    }
    // The sign of the volume and so the side of every face (`finish`) means nothing for a
    // surface that does not close: refuse it instead of guessing.
    if text.to_ascii_uppercase().contains("OPEN_SHELL") {
        return Err(
            "the STEP file holds an open shell (a surface, not a closed solid); the page reads solids only"
                .into(),
        );
    }
    // A face on a surface kind that the reader does not take is named with its kind, before
    // the conversion fails on it with a bare lookup error.
    if let Some(e) = unread_surface(text) {
        return Err(e.into());
    }
    let table = Table::from_step(text).map_err(|e| format!("the STEP file cannot be read: {e}"))?;
    let mut ids: Vec<u64> = table.shell.keys().copied().collect();
    ids.sort_unstable();
    if ids.is_empty() {
        return Err("the STEP file holds no solid or shell (no CLOSED_SHELL)".into());
    }
    let k = unit_scale(text)?;
    let mut b = Brep {
        volume: 0.0,
        faces: Vec::new(),
        edges: Vec::new(),
    };
    for id in ids {
        let Some(shell) = table.shell.get(&id) else {
            continue;
        };
        let cs = table
            .to_compressed_shell(shell)
            .map_err(|e| format!("shell #{id} cannot be converted: {e}"))?;
        add_shell(&mut b, &cs, k, deflection, most)?;
    }
    finish(&mut b);
    Ok(b)
}

type Shell = CompressedShell<Point3, Curve3D, Surface>;

fn add_shell(
    b: &mut Brep,
    cs: &Shell,
    k: f64,
    deflection: f64,
    most: usize,
) -> Result<(), ReadError> {
    let tol = deflection / k;
    // In a closed shell each step of an edge is a side of two triangles, so more than 3/2 steps
    // for each triangle that is allowed is over the cap before a face is meshed.
    let mut polylines: Vec<Vec<V>> = Vec::with_capacity(cs.edges.len());
    let mut steps = 0;
    for e in &cs.edges {
        let line = edge_points(&e.curve, tol);
        steps += line.len().saturating_sub(1);
        if steps > most.saturating_mul(3) / 2 {
            return Err(ReadError::TooLarge { most });
        }
        polylines.push(line);
    }
    let mut triangles = triangle_count(b);
    // A fine boundary for the exact area of planes and cylinders (the B-rep area, as the
    // OpenCascade reader gives it, not the area of the mesh).
    let fine: Vec<Vec<V>> = cs
        .edges
        .iter()
        .map(|e| edge_points(&e.curve, tol * 0.01))
        .collect();
    let base = b.faces.len();
    for (i, f) in cs.faces.iter().enumerate() {
        let id = base + i;
        let loops = face_loops(&f.boundaries, &polylines);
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
        let m = mesh::mesh_face(chart.as_ref(), &loops, sign, tol)
            .map_err(|e| format!("face {id} ({}): {e}", surface_name(&f.surface)))?;
        triangles += m.triangles.len();
        if triangles > most {
            return Err(ReadError::TooLarge { most });
        }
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
        face.area = mesh::boundary_area(chart.as_ref(), &face_loops(&f.boundaries, &fine))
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
        b.faces.push(face);
    }
    // Edges with exactly two faces (a seam edge has one face twice and is left out).
    let mut owners: Vec<Vec<usize>> = vec![Vec::new(); cs.edges.len()];
    for (i, f) in cs.faces.iter().enumerate() {
        for ei in f.boundaries.iter().flatten() {
            if let Some(o) = owners.get_mut(ei.index)
                && !o.contains(&(base + i))
            {
                o.push(base + i);
            }
        }
    }
    for ((e, o), line) in cs.edges.iter().zip(owners).zip(&polylines) {
        if o.len() != 2 {
            continue;
        }
        let (Some(a), Some(bb)) = (cs.vertices.get(e.vertices.0), cs.vertices.get(e.vertices.1))
        else {
            continue;
        };
        let (t0, t1) = e.curve.range_tuple();
        let mid = p(e.curve.subs((t0 + t1) / 2.0));
        // The exact normals of its two faces there (CamCraftLabs#1081).
        let at = |i: &usize| {
            let f = cs.faces.get(i.checked_sub(base)?)?;
            normal_at(&f.surface, f.orientation, mid, DEFLECTION / k)
        };
        let normals = at(&o[0]).zip(at(&o[1])).map(|(x, y)| [x, y]);
        b.edges.push(Edge {
            faces: o,
            line: line.len() == 2,
            a: scale(p(*a), k),
            b: scale(p(*bb), k),
            mid: scale(mid, k),
            normals,
        });
    }
    Ok(())
}

/// The boundary loops of a face as 3D points (not closed), from the edge polylines.
fn face_loops(boundaries: &[Vec<CompressedEdgeIndex>], polylines: &[Vec<V>]) -> Vec<Vec<V>> {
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

/// Points of an edge curve from its start to its end, by the mesh tolerance and angle.
fn edge_points<C: BoundedCurve + ParametricCurve<Point = Point3>>(c: &C, tol: f64) -> Vec<V> {
    let (t0, t1) = c.range_tuple();
    let probe: Vec<V> = (0..=128)
        .map(|i| p(c.subs(t0 + (t1 - t0) * i as f64 / 128.0)))
        .collect();
    let n = mesh::steps_for(&probe, tol);
    (0..=n)
        .map(|i| p(c.subs(t0 + (t1 - t0) * i as f64 / n as f64)))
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

/// Volume from the closed mesh; when the mesh came out inside-out, every face is turned.
fn finish(b: &mut Brep) {
    let vol: f64 = b
        .faces
        .iter()
        .flat_map(|f| f.triangles.iter().map(move |t| (f, t)))
        .filter_map(|(f, t)| {
            Some(
                dot(
                    *f.vertices.get(t[0])?,
                    cross(*f.vertices.get(t[1])?, *f.vertices.get(t[2])?),
                ) / 6.0,
            )
        })
        .sum();
    if vol < 0.0 {
        for f in &mut b.faces {
            for t in &mut f.triangles {
                t.swap(1, 2);
            }
            f.normal = scale(f.normal, -1.0);
            if let Some(c) = f.concave {
                f.concave = Some(!c);
            }
        }
        for n in b.edges.iter_mut().filter_map(|e| e.normals.as_mut()) {
            *n = n.map(|x| scale(x, -1.0));
        }
    }
    b.volume = vol.abs();
}

/// Total mesh triangles of a part.
pub fn triangle_count(b: &Brep) -> usize {
    b.faces.iter().map(|f| f.triangles.len()).sum()
}
