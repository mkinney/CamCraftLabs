//! graphify import (CamCraftLabs#58): reads a local `graphify-out/` graph and links ncfacts to code.
//! Our own code; reads the public node-link JSON form of graphify's graph (see docs/graphify-import.md).

mod graph;
mod kb;
mod link;
mod query;

use std::fmt;

pub use graph::{Edge, Graph, Node, SUPPORTED_FORMAT, load_dir, parse};
pub use kb::{KbLink, kb_table, link_kb_docs};
pub use link::{Link, Method, Role, code_tokens, fact_codes, fact_id, link_facts, table};
pub use query::{emitters, touches};

/// A read or format error with a clear message. Never a panic.
#[derive(Debug)]
pub struct Error(pub String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}
