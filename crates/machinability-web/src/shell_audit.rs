//! What the STEP library kept of a shell (CamCraftLabs#1630). It leaves out a face, a loop or an edge that
//! it cannot convert, and says so only in its report: a face with a lost edge would be read as
//! another shape, and a lost face shifts the number of each face behind it. So a face has the number
//! that it has in the file, and a damaged boundary is an error.
//! Provenance: our own code on the report of the monstertruck-io crate (Apache-2.0).

use crate::shell_face::lies_on;
use crate::step::Shell;
use machinability::geom::V;
use monstertruck_io::step::load::ShellHolder;
use monstertruck_io::step::load::Table;
use monstertruck_io::step::load::report::{LossCategory, LossReason, ShellLoadReport};

/// A shell and the faces that the library kept.
pub struct Kept {
    pub shell: Shell,
    /// The place of each face of `shell` in the file.
    pub numbers: Vec<usize>,
    /// How many faces the file lists for the shell.
    pub listed: usize,
}

/// Whether the library lost a part of a boundary. A `VERTEX_LOOP`, the point at the end of a cone or
/// at the pole of a sphere, bounds nothing: it is no loss.
fn is_torn(report: &ShellLoadReport) -> bool {
    let mut losses = report.losses();
    losses
        .any(|(what, why, _)| what != LossCategory::Face && why != LossReason::DegenerateVertexLoop)
}

/// Converts the shell `id`, whose first face has the number `first` in the file. A face with a
/// damaged boundary is an error that names it. Faces that the library drops are only counted
/// (CamCraftLabs#1656).
pub fn convert(table: &Table, id: u64, shell: &ShellHolder, first: usize) -> Result<Kept, String> {
    let convert = |shell: &ShellHolder| {
        let done = table.to_compressed_shell_reported(shell);
        done.map_err(|e| format!("shell #{id} cannot be converted: {e}"))
    };
    let (all, report) = convert(shell)?;
    let listed = shell.cfs_faces.len();
    let mut numbers: Vec<usize> = (first..first + listed).collect();
    if report.lost(LossCategory::Face) > 0 || is_torn(&report) {
        // The report counts and names no face, so each one is converted alone.
        numbers.clear();
        for (i, face) in shell.cfs_faces.iter().enumerate() {
            let mut alone = shell.clone();
            alone.cfs_faces = vec![face.clone()];
            let (one, report) = convert(&alone)?;
            if one.faces.is_empty() {
                continue;
            }
            let number = first + i;
            if is_torn(&report) {
                return Err(format!(
                    "face {number}: a part of its boundary is missing in the file or cannot be read"
                ));
            }
            numbers.push(number);
        }
    }
    if numbers.len() != all.faces.len() {
        return Err(format!("the faces of shell #{id} cannot be told apart"));
    }
    Ok(Kept {
        shell: all,
        numbers,
        listed,
    })
}

/// How the faces of a shell were read.
#[derive(Clone, Copy, PartialEq)]
pub enum Outcome {
    Read,
    /// Its kind of surface is not read. That says nothing against its boundary.
    Kind,
    /// Its surface and its boundary do not fit: either of them can be the damaged one.
    Unfit,
}

/// Whether the edges are good enough to rate the part without the faces that were not read: each
/// edge has two sides, it lies on each face that was read, and the boundary of a face that does not fit
/// its surface is that of faces that were read. Then the surface is the damaged one, and not an edge
/// that the good faces have too. `tol` is how far an edge may lie off a face, in model units.
pub fn is_sound(shell: &Shell, outcomes: &[Outcome], lines: &[Vec<V>], tol: f64) -> bool {
    let mut sides: Vec<Vec<usize>> = vec![Vec::new(); shell.edges.len()];
    for (i, f) in shell.faces.iter().enumerate() {
        for e in f.boundaries.iter().flatten() {
            if let Some(s) = sides.get_mut(e.index) {
                s.push(i);
            }
        }
    }
    let outcome = |i: &usize| outcomes.get(*i).copied();
    let bounded = shell.faces.iter().zip(outcomes).all(|(f, o)| {
        let some = !f.boundaries.is_empty() && f.boundaries.iter().all(|b| !b.is_empty());
        *o == Outcome::Read || some
    });
    let edges = sides.iter().zip(lines).all(|(s, line)| {
        let read = s.iter().filter(|i| outcome(i) == Some(Outcome::Read));
        let fits = |i: &usize| shell.faces.get(*i).is_some_and(|f| lies_on(f, line, tol));
        let doubt = s.iter().any(|i| outcome(i) == Some(Outcome::Unfit));
        s.len() == 2 && read.clone().all(fits) && (!doubt || read.count() == 1)
    });
    bounded && edges
}
