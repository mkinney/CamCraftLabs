//! moldability web (CamCraftLabs#428): the mold checks (draft, undercuts, walls, corners, ribs,
//! bosses; gravity casting) in the browser. A STEP or STL file is read in WebAssembly, checked by
//! the mold crate, and the answer goes to the page as JSON. The file never leaves the computer.
//! Provenance: our own code; the STEP reader and the module's buffers are machinability-web's, the
//! checks and their sources are the mold crate's.

pub mod abi;
pub mod report;
pub mod round;
pub mod segment;
pub mod stl;

pub use report::{check_json, choices_json};
