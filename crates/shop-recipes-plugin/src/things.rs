//! The recipes, one folder each, collected by build.rs. Provenance: our own code.

use crate::thing::Thing;

include!(concat!(env!("OUT_DIR"), "/things.rs"));

/// The recipe whose entry is `id`.
pub fn find(id: &str) -> Option<&'static Thing> {
    ALL.iter().find(|t| t.id == id)
}
