//! machinability web (CamCraftLabs#97): the machinability analysis in the browser. A STEP file
//! is read and meshed in WebAssembly, analyzed by the machinability crate, and the answer goes
//! to the page as JSON. The file never leaves the computer.
//! Provenance: our own code; the STEP reader is monstertruck-io (Apache-2.0) and the
//! triangulation is spade (MIT OR Apache-2.0), see docs/decisions/97-step-reader.md.

pub mod abi;
pub mod chart;
mod clock;
pub mod fillet;
pub mod fixweb;
pub mod mesh;
pub mod read_error;
pub mod report;
mod shell_audit;
mod shell_face;
mod stand_in;
pub mod step;
pub mod surfaces;
mod units;
pub mod uvloop;
mod voids;
mod whole;

pub use fixweb::fix_json;
pub use report::{analyze_json, machines_json};
