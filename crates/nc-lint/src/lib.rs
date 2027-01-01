//! nc-lint: checks posted G-code against control dialect rules (facts from
//! control manuals, kept as TOML data) and compares it with the moves of an
//! independent RS-274/NGC interpreter run as an external program.

pub mod advice;
pub mod builtin;
pub mod canon;
pub mod check;
mod check_codes;
pub mod frame;
pub mod generate;
mod generate_claims;
pub mod generate_spec;
pub mod glob;
pub mod grbl_sim;
pub mod heidenhain;
pub mod lane;
pub mod lane_report;
pub mod readback;
pub mod rules;
pub mod source;
pub mod state;
mod step;
pub mod token;
mod trigger;
pub mod unread;
pub mod wire_limits;
pub mod wire_taper;

pub use advice::Advice;
pub use check::{Finding, lint, lint_report};
pub use rules::{RuleSet, Severity};
pub use unread::{LintReport, Unchecked};
