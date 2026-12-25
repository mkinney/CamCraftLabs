//! camcraft-clcheck: an independent check of posted simultaneous 4/5-axis
//! toolpaths (CamCraftLabs#23, #95). The machine kinematics turn the posted
//! rotary moves into tool poses, the poses are interpolated at the operation
//! tolerance, and parry3d tests the tool shape against the part mesh (gouge)
//! and the holder, shank, spindle body and fixtures against the part, the
//! stock and the fixtures (collision). Everything runs in Rust with no
//! external oracle, so the crate can fold into CamCraft (docs/fold-in.md).
//!
//! The shapes come from a CamCraft project file (`.camproj`): the tool
//! entity (`kind`, `diameter`, `flute_len`, `shank_d`, `shank_len`,
//! `holder_d`, `holder_len`), the machine spindle body and the stock. The
//! catalog cases of CamCraft's own examples run through
//! [`multiaxis::catalog`]; every finding a run may have is triaged with its
//! reason, so a run fails on anything unexplained.

pub mod error;
pub mod guard;
pub mod math;
pub mod multiaxis;
pub mod nc;
