//! camcraft-nclint: checks posted G-code against control dialect rules (facts from control
//! manuals, kept as JSON data). Fold-in form of the Labs `nc-lint` engine (CamCraftLabs#10).
//! Original design over RS-274 / ISO 6983 and the manuals of the controls; no third-party code.
//!
//! The small stable API: [`RuleSet::load`] (or [`RuleSet::builtin`]) and [`lint`], which return
//! [`Finding`]s with the line, the rule id and the cited fact (document and page).

pub mod advice;
mod builtin;
pub mod check;
mod check_codes;
pub mod frame;
pub mod heidenhain;
pub mod rules;
pub mod source;
pub mod state;
mod step;
pub mod token;
mod trigger;
pub mod unread;

pub use advice::{Advice, Impact};
pub use check::{Finding, lint, lint_report};
pub use rules::{Error, RuleSet, Severity};
pub use unread::{LintReport, Unchecked};
