//! Reads a STEP file (ISO 10303-21, AP203/AP214/AP242 B-rep) into the B-rep facts of the
//! analysis (`machinability::brep::Brep`, the same form as the OpenCascade reader writes).
//! Provenance: our own code; the STEP parser and the B-rep conversion are the monstertruck-io
//! crate (Apache-2.0); the faces are meshed by our own mesher (mesh.rs).

use crate::chart::normal_at;
// B-spline, rational B-spline and swept faces go through the generic chart (CamCraftLabs#258).
use crate::mesh;
pub use crate::read_error::ReadError;
use crate::shell_audit::{self, Kept, Outcome};
use crate::surfaces::{self, Entities, bare, shell_faces, surface_name, unread_surfaces};
pub use crate::units::unit_scale;
use crate::{shell_face, stand_in, voids};
use machinability::brep::{Brep, Edge, UNREAD};
use machinability::geom::{V, cross, dot, scale};
use monstertruck_io::step::load::Table;
use monstertruck_io::step::load::step_geometry::{
    BoundedCurve, Curve3D, ParametricCurve, Point3, Surface,
};
use monstertruck_topology::compress::CompressedShell;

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
    let limits = Limits {
        most,
        stand_ins: false,
    };
    read_with(text, deflection, limits)
}

/// The part for a rating (CamCraftLabs#1630): as [`read`], but a face that cannot be read does not
/// refuse the part. Its place is closed by a stand-in of the kind [`UNREAD`], about which the
/// analysis says only that it is not checked. For nothing that measures or changes the part. When the
/// edges round such a face are in doubt too, or a face is missing beside it, the part is refused.
pub fn read_to_rate(text: &str) -> Result<Brep, ReadError> {
    let limits = Limits {
        most: MAX_TRIANGLES,
        stand_ins: true,
    };
    read_with(text, DEFLECTION, limits)
}

/// Why a file with a face that is not read is refused, and not rated without this face.
const DOUBT: &str = "The part cannot be rated without this face, because another face is missing too, \
                     or an edge does not lie on the faces that it joins";

/// What a reading takes.
#[derive(Clone, Copy)]
struct Limits {
    /// The most triangles.
    most: usize,
    /// A face that cannot be read gets a stand-in.
    stand_ins: bool,
}

fn read_with(text: &str, deflection: f64, limits: Limits) -> Result<Brep, ReadError> {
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
    // the conversion fails on it with a bare lookup error; a torus that the STEP library refuses
    // (CamCraftLabs#1656) is named the same way, before the library leaves it out in silence.
    let plain = bare(text);
    let entities = Entities::new(&plain);
    let refused = unread_surfaces(&entities);
    if !limits.stand_ins && !refused.is_empty() {
        return Err(surfaces::error(&refused).into());
    }
    let to_plane: Vec<u64> = refused.iter().map(|r| r.entity).collect();
    let planes =
        (!refused.is_empty()).then(|| stand_in::planes(text, &plain, &entities, &to_plane));
    let table = Table::from_step(planes.as_deref().unwrap_or(text))
        .map_err(|e| format!("the STEP file cannot be read: {e}"))?;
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
    let mut shells = Vec::new();
    // The faces that the file lists, and those of them that were not read.
    let named: Vec<(usize, String)> = refused
        .iter()
        .map(|r| (r.number, r.message.clone()))
        .collect();
    let (mut listed, mut unread) = (0, named);
    let mut lost: Vec<(usize, String)> = Vec::new();
    for id in ids {
        let Some(shell) = table.shell.get(&id) else {
            continue;
        };
        let kept = shell_audit::convert(&table, id, shell, listed)?;
        listed += kept.listed;
        if !kept.lost.is_empty() {
            // The faces the library leaves out are named below, after every shell has been told.
            lost.extend(kept.lost);
            continue;
        }
        let base = b.faces.len();
        unread.extend(add_shell(&mut b, &kept, k, deflection, limits, &refused)?);
        shells.push((id, base..b.faces.len()));
    }
    // With a face missing (CamCraftLabs#1656) the numbers of the page are not those of the file, and
    // a face that was not read would be marked as another one. The count is the backstop for a face
    // the reader leaves out without naming it.
    let all_there = listed == b.faces.len() && listed == shell_faces(&entities).len();
    if !all_there {
        let e = match unread.first() {
            Some((_, e)) => {
                let mut e = format!("{e}. {DOUBT}");
                if !lost.is_empty() {
                    e.push_str(". ");
                    e.push_str(&shell_audit::missing_faces(&lost, listed));
                }
                e
            }
            None if !lost.is_empty() => shell_audit::missing_faces(&lost, listed),
            None => format!(
                "the part holds {} faces but the file lists {}: the reader leaves a face out \
                 without naming it",
                b.faces.len(),
                listed
            ),
        };
        return Err(e.into());
    }
    if b.faces.iter().all(|f| f.kind == UNREAD) {
        return Err("no face of the part can be read".into());
    }
    voids::turn(&mut b, &shells, &entities);
    finish(&mut b);
    Ok(b)
}

pub(crate) type Shell = CompressedShell<Point3, Curve3D, Surface>;

/// Adds the faces and edges of a shell. Gives the faces whose surface does not fit their boundary, each
/// with its number and the error; `refused` are those whose surface is not read.
fn add_shell(
    b: &mut Brep,
    kept: &Kept,
    k: f64,
    deflection: f64,
    limits: Limits,
    refused: &[surfaces::Refused],
) -> Result<Vec<(usize, String)>, ReadError> {
    let cs = &kept.shell;
    let most = limits.most;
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
    let mut outcomes = Vec::with_capacity(cs.faces.len());
    let (mut unfit, mut first) = (Vec::new(), None);
    for (i, (f, number)) in cs.faces.iter().zip(&kept.numbers).enumerate() {
        let id = base + i;
        let kind = refused.iter().find(|r| r.number == *number);
        let read = match kind {
            Some(r) => Err((Outcome::Kind, r.message.clone())),
            None => {
                let alone = kept.listed == 1;
                shell_face::read(id, (f, alone), (&polylines, &fine), k, tol).map_err(|e| {
                    let name = surface_name(&f.surface);
                    (Outcome::Unfit, format!("face {number} ({name}): {e}"))
                })
            }
        };
        let (face, outcome) = match read {
            Ok(face) => (face, Outcome::Read),
            Err((_, e)) if !limits.stand_ins => return Err(e.into()),
            Err((outcome, e)) => {
                first.get_or_insert_with(|| e.clone());
                if outcome == Outcome::Unfit {
                    unfit.push((*number, e));
                }
                let loops = shell_face::loops(&f.boundaries, &polylines);
                (stand_in::face(id, &loops, k), outcome)
            }
        };
        outcomes.push(outcome);
        triangles += face.triangles.len();
        if triangles > most {
            return Err(ReadError::TooLarge { most });
        }
        b.faces.push(face);
    }
    if let Some(e) = first
        && !shell_audit::is_sound(cs, &outcomes, &polylines, DEFLECTION / k)
    {
        return Err(format!("{e}. {DOUBT}").into());
    }
    stand_in::turn(&mut b.faces[base..]);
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
    Ok(unfit)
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
