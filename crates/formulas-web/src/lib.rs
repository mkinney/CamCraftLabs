//! formulas-web: the browser form of the `formulas` crate (CamCraftLabs#88, #20). A calculator
//! for the published machining formulas in `data/formulas/formulas.jsonl`, each with its source
//! and page. Runs in the page: no server, no upload. Original design; the formulas and their
//! citations come from the `formulas` crate and its data file.

pub mod abi;
pub mod calc;
pub mod units;
