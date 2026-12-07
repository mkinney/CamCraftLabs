//! Independent check of simultaneous 4/5-axis toolpaths (CamCraftLabs#23):
//! machine kinematics turn the posted rotary moves into tool poses, the
//! poses are interpolated at the operation's tolerance, and parry3d tests
//! the tool shape against the part mesh (gouge) and the holder and fixtures
//! against the part, the stock and each other (collision). Everything runs
//! in Rust with no external oracle, so it can fold into CamCraft.

pub mod case;
pub mod check;
pub mod interp;
pub mod kin;
pub mod program;
pub mod report;
pub mod shapes;
