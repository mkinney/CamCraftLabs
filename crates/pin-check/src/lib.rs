//! pin-check (CamCraftLabs#115): a fix PR's new tests must fail on the PR's
//! base commit. The PR's test changes are copied onto that commit in a
//! throwaway clone and the named tests are run there; CamCraft itself is
//! never changed. Original design; the method is shift-left council idea 14
//! (CamCraftLabs#5); no outside source.

pub mod cargo;
pub mod check;
pub mod git;
pub mod pull;
pub mod replay;
pub mod report;
pub mod rustsrc;
