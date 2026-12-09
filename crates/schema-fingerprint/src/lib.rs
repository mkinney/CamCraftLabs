//! schema-fingerprint (CamCraftLabs#116): hashes the shape of saved Rust data
//! types. Source: our own design; no outside source.

pub mod compare;
pub mod extract;
pub mod findings;
pub mod manifest;
pub mod replay;
pub mod report;

#[cfg(test)]
mod tests;
