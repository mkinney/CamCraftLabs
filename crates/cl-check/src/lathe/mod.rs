//! Independent 2D check of turning programs (CamCraftLabs#22): the insert
//! shape is moved along the posted G00 and G01 moves and compared with the
//! turned profile of the part (gouge and leftover). Pure Rust, no external
//! oracle, so it can fold into CamCraft.

pub mod case;
pub mod check;
pub mod nc;
pub mod profile;
pub mod report;
pub mod tool;
