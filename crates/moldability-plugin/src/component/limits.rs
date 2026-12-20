//! The memory a run of the plugin may still take, for the check before the analysis (memory.rs).
//! Provenance: our own code; the limit is the manifest's (manifest.rs `MEMORY_MIB`).

use machinability_plugin::Memory;

/// The manifest's limit less what the run has grown to.
pub(super) fn memory() -> Memory {
    let used = core::arch::wasm32::memory_size(0) * 65536;
    let limit = (crate::manifest::MEMORY_MIB as usize) << 20;
    Memory {
        free: limit.saturating_sub(used),
        limit,
    }
}
