//! The plain summary of an analysis (CamCraftLabs#261): which checks ran, the setups found, and,
//! for a part with no findings, a positive line instead of a bare "No findings".
//! Provenance: our own wording; the checks are the rule titles of data/machinability/rules.json.

use crate::rules::Rules;
use crate::settings::Settings;
use crate::text::{full_stop, language, one_or, sentences, t, tr};
use findings::letters::lower_first;

/// The end of the summary. The page links "the notes below" to its notes on what is not checked.
pub fn not_checked() -> &'static str {
    t("summary.not_checked")
}

/// The one-line headline of a report with no findings (CamCraftLabs#337) on the page, the live
/// page and the plugin panel: the score and the setups already show above it, and the checks
/// that ran are a closed list under it ([`checks_label`]).
pub fn no_problems() -> &'static str {
    t("summary.no_problems")
}

/// The label of the closed list of the checks that ran (CamCraftLabs#337):
/// `What was checked (17 checks)`.
pub fn checks_label(n: usize) -> String {
    let id = one_or(n, "summary.checks.one", "summary.checks.other");
    tr!(id, n = n)
}

/// The titles of the rules that ran, in rule-id order (the rules are a `BTreeMap`), in lower case. The stock,
/// travel (and near-travel), thread and finish rules run only when the stock, the travel, a thread
/// or a finish finer than the standard one is given; the spindle speed rule only when a machine
/// with specs is picked, and the sheet bend rule only for a material with a least bend radius.
pub fn checks(rules: &Rules, s: &Settings) -> Vec<String> {
    rules
        .rules
        .iter()
        .filter(|(id, _)| match id.as_str() {
            "MACH-STOCK" => s.stock.is_some(),
            "MACH-TRAVEL" | "MACH-NEAR-TRAVEL" => s.travel.is_some(),
            // only with a picked machine that has specs (CamCraftLabs#572)
            "MACH-SPINDLE-SPEED" => s.machine.is_some(),
            // only for a sheet metal with a least bend radius (CamCraftLabs#642)
            "MACH-SHEET-BEND" => {
                crate::material::lookup(&s.material).is_ok_and(|(_, m)| !m.bend_k.is_empty())
            }
            "MACH-HARDEN" => s.hardened,
            // a typed thread, a confirmed tap drill match or a feature's thread (CamCraftLabs#616)
            "MACH-THREAD" | "MACH-THREAD-ENGAGE" => {
                !(s.threads.is_empty() && s.tapped.is_empty() && s.hole_threads.is_empty())
            }
            // the standard finish (and a rougher one) needs no extra work, so nothing to check
            // (the same bands as the rule, so the list cannot drift from it)
            "MACH-FINISH" => {
                crate::finish::table().is_ok_and(|t| crate::finish::band(&t, s.finish_ra).is_some())
            }
            _ => true,
        })
        .map(|(_, r)| lower_first(language(), &r.title))
        .collect()
}

/// `1 setup (top)`, `2 setups (top, bottom)`.
fn setups_words(sides: &[String]) -> String {
    let n = sides.len();
    let id = one_or(n, "summary.setups.one", "summary.setups.other");
    tr!(id, n = n, sides = sides.join(", "))
}

/// The summary line: for no findings `No problems found: all faces reachable in 1 setup (top).
/// Checked: ... Not checked: see the notes below.`; else `problems` in its place, the problems and
/// their places (CamCraftLabs#263): `2 problems in 73 places. Checked: ...`.
pub fn summary(findings: usize, problems: &str, sides: &[String], checks: &[String]) -> String {
    summary_with(findings, problems, sides, checks, &[])
}

/// The summary with what a check could not measure directly after its first sentence, so that "No
/// problems found" does not stand alone (CamCraftLabs#1618).
pub fn summary_with(
    findings: usize,
    problems: &str,
    sides: &[String],
    checks: &[String],
    not_measured: &[String],
) -> String {
    let head = match (findings, sides.is_empty()) {
        (0, false) => tr!("summary.clean", setups = setups_words(sides)),
        (0, true) => t("summary.clean_no_face").to_string(),
        _ => format!("{}{}", crate::groups::capital(problems), full_stop()),
    };
    let checked = tr!("summary.checked", checks = checks.join(", "));
    let mut all = vec![head];
    all.extend_from_slice(not_measured);
    all.extend([checked, not_checked().to_string()]);
    sentences(&all)
}

#[cfg(test)]
#[path = "summary_tests.rs"]
mod tests;
