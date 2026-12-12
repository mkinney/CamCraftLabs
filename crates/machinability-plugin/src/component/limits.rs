//! The memory a run of the plugin has grown to and may still take (CamCraftLabs#309, #315), for
//! the reply's `usage` and the check before an analysis. Split from component.rs to keep it short.
//! Provenance: our own code; the limit is the manifest's (manifest.rs `MEMORY_MIB`).

use serde_json::{Value, json};

/// Memory this run grew to, for the limits in the guide. (Fuel is SolidCraft's to report: its
/// `craft:host/limits` is not linked for a panel plugin in 0.60.2.)
pub(super) fn usage() -> Value {
    let pages = core::arch::wasm32::memory_size(0) as u64;
    json!({"memory_bytes": pages * 65536, "memory_limit_bytes": crate::manifest::MEMORY_MIB << 20})
}

/// The memory this run may still take: the manifest's limit less what it has grown to.
pub(super) fn memory() -> crate::Memory {
    let used = core::arch::wasm32::memory_size(0) * 65536;
    let limit = (crate::manifest::MEMORY_MIB as usize) << 20;
    crate::Memory {
        free: limit.saturating_sub(used),
        limit,
    }
}
