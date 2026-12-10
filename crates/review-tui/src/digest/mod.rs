//! The review queue by the "waits for the maintainer" rules of the maintainer
//! digest (CamCraftLabs#180): a port of `coor digest` of NeoTech/agent-swarm
//! (#351, commit 3081f9d095b51a8b7b1326ab119bec3fe6c8d40a, Apache-2.0,
//! Copyright 2026 The agent-swarm contributors). Each file names the upstream
//! file it ports and what changed. The rules are read from the upstream rules
//! file (`data/digest-camcraft.toml`) or from a file the user gives.
//! docs/decisions/180-review-queue-digest.md records the port.

pub mod eval;
pub mod render;
pub mod review;
pub mod rules;
pub mod stored;
pub mod text;

pub use eval::Entry;
pub use rules::{DigestRules, camcraft};
pub use stored::{Queue, judge_card};
