//! What a rating was made from, as a short text (CamCraftLabs#1644, review of PR #1688): the part, the settings
//! as they apply (with the design's intent, the stock, the machine, the directions and the threads that the
//! faces name) and the version of the plugin. The answer of the other sides is kept with it, and another rating
//! takes that answer only when it has the same text.
//! Provenance: our own code; the hash is the FNV-1a of list.rs.

use crate::list::{FNV, fnv_on};
use machinability::Settings;
use machinability::brep::Brep;
use std::io::{self, Write};

/// Takes the text of what it is given in a hash, so that a large part needs no memory for it.
struct Hash(u64);

impl Write for Hash {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0 = fnv_on(self.0, bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The text for the part `brep` rated with the settings `s`; none when it cannot be made, and then no kept
/// answer is used.
pub fn made_from(brep: &Brep, s: &Settings) -> Option<String> {
    let mut hash = Hash(FNV);
    serde_json::to_writer(&mut hash, &(env!("CARGO_PKG_VERSION"), s, brep)).ok()?;
    Some(format!("{:016x}", hash.0))
}
