//! Targets: the STL, OBJ and STEP readers of `camcraft-geometry`.
//! Provenance: our own harness. Properties follow CamCraft's "Never Crash"
//! rule: a corrupt file gives an error that names the cause, and a mesh that
//! is returned has finite coordinates.

use camcraft_geometry::geometry::Mesh;
use camcraft_geometry::mesh_read::{obj, stl};
use camcraft_geometry::step;

fn named(what: &str, text: String) -> Result<(), String> {
    if text.trim().is_empty() {
        Err(format!("{what}: the error text is empty"))
    } else {
        Ok(())
    }
}

fn finite_mesh(what: &str, m: &Mesh) -> Result<(), String> {
    for (i, t) in m.facets.iter().enumerate() {
        for p in [t.a, t.b, t.c] {
            if !(p.x.is_finite() && p.y.is_finite() && p.z.is_finite()) {
                return Err(format!(
                    "{what}: facet {i} has a non-finite vertex ({}, {}, {})",
                    p.x, p.y, p.z
                ));
            }
        }
    }
    Ok(())
}

/// STL, binary or ASCII (the reader decides).
pub fn stl_read(data: &[u8]) -> Result<(), String> {
    match stl::parse(data) {
        Ok(m) => finite_mesh("stl", &m),
        Err(e) => named("stl", e.to_string()),
    }
}

/// Wavefront OBJ.
pub fn obj_read(data: &[u8]) -> Result<(), String> {
    match obj::parse(data) {
        Ok(m) => finite_mesh("obj", &m),
        Err(e) => named("obj", e.to_string()),
    }
}

/// STEP (ISO 10303-21) through the kernel: at most 200 000 facets, chord cap 0.1 mm.
pub fn step_read(data: &[u8]) -> Result<(), String> {
    match step::parse_open(data, 200_000, 0.1) {
        Ok(s) => finite_mesh("step", &s.mesh),
        Err(e) => named("step", e.to_string()),
    }
}
