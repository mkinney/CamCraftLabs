//! nclint-web: the browser form of nc-lint (CamCraftLabs#27). Runs the camcraft-nclint engine on
//! a program in the page: no server, no upload. Original design; the rules and their citations
//! come from the engine's own JSON rule files (control manuals, behaviour only).

pub mod abi;
pub mod report;
pub mod taper;
