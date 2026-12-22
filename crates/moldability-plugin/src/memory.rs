//! The memory a check needs, estimated before it runs, so that a design too large for the
//! plugin's memory is refused with a message instead of stopping the plugin (CamCraftLabs#760; the
//! machinability plugin does so since CamCraftLabs#315).
//! Provenance: our own code.

use crate::text::tf;
use machinability::brep::Brep;
use machinability::geom::{Mesh, sample_count};
use machinability_plugin::Memory;
use mold::sample::spacing_for;

/// Bytes a check holds for each surface point: the point (`Sample`, 64 bytes), its entry in the
/// set that thins the points out, and the allocator's slack.
pub const BYTES_PER_SAMPLE: usize = 128;
/// Bytes for each mesh triangle: the mesh, its ray index and the copies of both that the hints and
/// the mold's plan make.
pub const BYTES_PER_TRIANGLE: usize = 512;
/// Bytes of a check besides these: the code's own data, the STEP text (at most 1 MiB), the model
/// and the lists of the points that are kept.
pub const FIXED_BYTES: usize = 16 << 20;

/// The memory a check of `brep` with `s` needs, about, in bytes (tests/memory.rs compares it with
/// the measured peak).
pub fn need(brep: &Brep, s: &mold::Settings) -> usize {
    let mesh = Mesh::from_brep(brep);
    // The check makes its points half a spacing apart (`mold::sample::samples`).
    let points = sample_count(&mesh, spacing_for(&mesh, s.spacing) / 2.0);
    points
        .saturating_mul(BYTES_PER_SAMPLE)
        .saturating_add(mesh.tris.len().saturating_mul(BYTES_PER_TRIANGLE))
        .saturating_add(FIXED_BYTES)
}

/// Refuses a check that needs more than `memory` has left; without `memory` there is no limit.
pub fn check(brep: &Brep, s: &mold::Settings, memory: Option<Memory>) -> Result<(), String> {
    let Some(m) = memory else {
        return Ok(());
    };
    // The check itself refuses a spacing that is not above 0.
    if !(s.spacing.is_finite() && s.spacing > 0.0) {
        return Ok(());
    }
    let need = need(brep, s);
    if need <= m.free {
        return Ok(());
    }
    let mib = |b: usize| b.div_ceil(1 << 20);
    Err(tf(
        "error.memory",
        &[
            ("need", &mib(need)),
            ("free", &(m.free >> 20)),
            ("limit", &mib(m.limit)),
        ],
    ))
}
