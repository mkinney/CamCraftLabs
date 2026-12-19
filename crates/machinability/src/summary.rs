//! The plain summary of an analysis (CamCraftLabs#261): which checks ran, the setups found, and,
//! for a part with no findings, a positive line instead of a bare "No findings".
//! Provenance: our own wording; the checks are the rule titles of data/machinability/rules.json.

use crate::rules::Rules;
use crate::settings::Settings;

/// The end of the summary. The page links "the notes below" to its notes on what is not checked.
pub const NOT_CHECKED: &str = "Not checked: see the notes below.";

/// The one-line headline of a report with no findings (CamCraftLabs#337) on the page, the live
/// page and the plugin panel: the score and the setups already show above it, and the checks
/// that ran are a closed list under it ([`checks_label`]).
pub const NO_PROBLEMS: &str = "No problems found.";

/// The label of the closed list of the checks that ran (CamCraftLabs#337):
/// `What was checked (17 checks)`.
pub fn checks_label(n: usize) -> String {
    format!(
        "What was checked ({n} check{})",
        if n == 1 { "" } else { "s" }
    )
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
        .map(|(_, r)| lower_first(&r.title))
        .collect()
}

fn lower_first(t: &str) -> String {
    let mut c = t.chars();
    match c.next() {
        Some(f) => f.to_lowercase().chain(c).collect(),
        None => String::new(),
    }
}

/// `1 setup (top)`, `2 setups (top, bottom)`.
fn setups_words(sides: &[String]) -> String {
    match sides.len() {
        1 => format!("1 setup ({})", sides[0]),
        n => format!("{n} setups ({})", sides.join(", ")),
    }
}

/// The summary line: for no findings `No problems found: all faces reachable in 1 setup (top).
/// Checked: ... Not checked: see the notes below.`; else `problems` in its place, the problems and
/// their places (CamCraftLabs#263): `2 problems in 73 places. Checked: ...`.
pub fn summary(findings: usize, problems: &str, sides: &[String], checks: &[String]) -> String {
    let head = match (findings, sides.is_empty()) {
        (0, false) => format!(
            "No problems found: all faces reachable in {}.",
            setups_words(sides)
        ),
        (0, true) => "No problems found: no face needs a tool.".to_string(),
        _ => format!("{}.", crate::groups::capital(problems)),
    };
    format!("{head} Checked: {}. {NOT_CHECKED}", checks.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::rules;

    #[test]
    fn no_findings_names_the_setups_and_the_checks() {
        let s = summary(
            0,
            "no findings",
            &["top".into()],
            &["a".into(), "b c".into()],
        );
        assert_eq!(
            s,
            "No problems found: all faces reachable in 1 setup (top). Checked: a, b c. Not checked: see the notes below."
        );
        let two = summary(0, "", &["top".into(), "bottom".into()], &["a".into()]);
        assert!(
            two.starts_with("No problems found: all faces reachable in 2 setups (top, bottom).")
        );
        assert!(
            summary(0, "", &[], &["a".into()])
                .starts_with("No problems found: no face needs a tool.")
        );
        // With findings, the problems and their places lead (CamCraftLabs#263).
        assert!(
            summary(3, "1 problem in 3 places", &["top".into()], &["a".into()])
                .starts_with("1 problem in 3 places. Checked: a.")
        );
    }

    #[test]
    fn the_clean_headline_is_one_line_and_the_label_counts_the_checks() {
        assert_eq!(NO_PROBLEMS, "No problems found.");
        assert_eq!(checks_label(17), "What was checked (17 checks)");
        assert_eq!(checks_label(1), "What was checked (1 check)");
    }

    #[test]
    fn the_checks_come_from_the_rules_table() {
        let r = rules().expect("rules");
        let s = Settings::default();
        let c = checks(&r, &s);
        // these need a setting; no count, so that a new rule changes nothing here
        for id in [
            "MACH-STOCK",
            "MACH-TRAVEL",
            "MACH-NEAR-TRAVEL",
            "MACH-THREAD",
            "MACH-THREAD-ENGAGE",
            "MACH-FINISH",
            "MACH-SPINDLE-SPEED",
            "MACH-SHEET-BEND",
            "MACH-HARDEN",
        ] {
            assert!(!c.contains(&r.rules[id].title.to_lowercase()), "{id}");
        }
        let fine = Settings {
            finish_ra: 0.8,
            ..Settings::default()
        };
        assert_eq!(checks(&r, &fine).len(), c.len() + 1);
        assert!(c.contains(&"sharp inside corner".to_string()));
        assert!(!c.contains(&"part is larger than the stock".to_string()));
        let with_stock = Settings {
            stock: Some([10.0, 10.0, 10.0]),
            ..Settings::default()
        };
        assert!(checks(&r, &with_stock).contains(&"part is larger than the stock".to_string()));
    }
}
