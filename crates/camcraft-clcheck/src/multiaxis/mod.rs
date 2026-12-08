//! Independent check of simultaneous 4/5-axis toolpaths (CamCraftLabs#23):
//! machine kinematics turn the posted rotary moves into tool poses, the
//! poses are interpolated at the operation's tolerance, and parry3d tests
//! the tool shape against the part mesh (gouge) and the holder, shank,
//! spindle body and fixtures against the part, the stock and the fixtures
//! (collision). Everything runs in Rust with no external oracle, so it can
//! fold into CamCraft. The text report and the shared finding form of the
//! Labs CLI live in the `cl-check` crate, not here.

pub mod case;
pub mod catalog;
pub mod check;
pub mod interp;
pub mod kin;
pub mod program;
pub mod project;
pub mod shapes;
