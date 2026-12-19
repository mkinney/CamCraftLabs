//! postcheck-web: the browser form of camcraft-postcheck (CamCraftLabs#663). Runs the post checker
//! on a program in the page: no server, no upload. Original design; the rules and their citations
//! come from the checker's own bindings to ncfacts (control manuals, behaviour only).

pub mod abi;
pub mod report;
