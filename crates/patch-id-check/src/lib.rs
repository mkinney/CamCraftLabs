//! patch-id-check: does a review still apply after the head moved?
//! (CamCraftLabs#117, velocity council idea 2, shadow mode). The crate
//! compares the PR's own commits between its two heads with git patch-id and
//! git range-diff only, and writes a label suggestion to a file; nothing is
//! posted on CamCraft PRs.

pub mod check;
pub mod git;
pub mod label;
pub mod rangediff;
pub mod replay;
pub mod report;
