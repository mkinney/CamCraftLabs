//! `audit_nc`: a posted program against the dialect rules of its control.
//! Implements nothing new: it runs nc-lint (CamCraftLabs#1) and returns its
//! findings in the shared form (CamCraftLabs#34), each with document and page.

use std::path::Path;

use nc_lint::{RuleSet, lint_report};

/// The generated rule sets shipped in `rules/generated/`, compiled in so the server needs no
/// files next to it.
const EMBEDDED: [&str; 3] = [
    include_str!("../../../rules/generated/fanuc-0if-mc.toml"),
    include_str!("../../../rules/generated/grbl.toml"),
    include_str!("../../../rules/generated/haas-ngc-mill.toml"),
];

/// The rule sets that this server knows, by control name.
pub struct Rules {
    sets: Vec<RuleSet>,
}

impl Rules {
    /// The embedded sets, then every `*.toml` of `dir` (a set of the same
    /// control replaces the embedded one).
    pub fn load(dir: Option<&Path>) -> Result<Self, String> {
        let mut rules = Rules { sets: Vec::new() };
        for text in EMBEDDED {
            rules.put(RuleSet::from_toml(text)?);
        }
        if let Some(dir) = dir {
            let mut names: Vec<_> = std::fs::read_dir(dir)
                .map_err(|e| format!("{}: {e}", dir.display()))?
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().is_some_and(|x| x == "toml"))
                .collect();
            names.sort();
            for p in names {
                let text =
                    std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
                rules.put(RuleSet::from_toml(&text).map_err(|e| format!("{}: {e}", p.display()))?);
            }
        }
        Ok(rules)
    }

    fn put(&mut self, set: RuleSet) {
        self.sets.retain(|s| s.control != set.control);
        self.sets.push(set);
    }

    /// The control names, sorted.
    pub fn controls(&self) -> Vec<String> {
        let mut v: Vec<String> = self.sets.iter().map(|s| s.control.clone()).collect();
        v.sort();
        v
    }

    /// The findings of `program` for `control`, and a note for each part that was not checked.
    /// `label` is the file name that they show.
    pub fn audit(
        &self,
        control: &str,
        program: &str,
        label: &str,
    ) -> Result<Vec<findings::Finding>, String> {
        let set = self
            .sets
            .iter()
            .find(|s| s.control == control)
            .ok_or_else(|| {
                format!(
                    "no rules for control `{control}`; known: {}",
                    self.controls().join(", ")
                )
            })?;
        let report = lint_report(program, set);
        let found = report.findings.iter().map(|f| f.to_shared(label));
        let unchecked = report.unchecked.iter().map(|u| u.to_shared(label));
        let mut out: Vec<findings::Finding> = found.chain(unchecked).collect();
        out.sort_by_key(|f| (f.severity, f.location.line));
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fanuc_g01_without_feed_is_reported_in_the_shared_form() {
        let rules = Rules::load(None).unwrap();
        let found = rules
            .audit("fanuc-0if-mc", "O0001\nG01 X5\nM30\n", "a.nc")
            .unwrap();
        let f = found
            .iter()
            .find(|f| f.rule_id == "FANUC-0IF-MC-03")
            .expect("rule fires");
        f.validate().unwrap();
        assert_eq!(f.location.line, Some(2));
        assert!(f.why.source.document.is_some() && f.why.source.page.is_some());
    }

    #[test]
    fn a_macro_statement_is_a_note_that_it_was_not_checked() {
        let rules = Rules::load(None).unwrap();
        let text = "O0001\nG90 G54 G00 X0. Y0.\nG00 X#1\nM30\n";
        let found = rules.audit("fanuc-0if-mc", text, "a.nc").unwrap();
        assert_eq!(found.len(), 1, "{found:?}");
        found[0].validate().unwrap();
        assert_eq!(found[0].location.line, Some(3));
        assert_eq!(found[0].what, "not checked: macro statement");
    }

    #[test]
    fn unknown_control_names_the_known_ones() {
        let rules = Rules::load(None).unwrap();
        let e = rules.audit("nope", "G0 X1\n", "a.nc").unwrap_err();
        assert!(e.contains("grbl") && e.contains("haas-ngc-mill"), "{e}");
    }

    #[test]
    fn all_three_embedded_controls_load() {
        assert_eq!(
            Rules::load(None).unwrap().controls(),
            ["fanuc-0if-mc", "grbl", "haas-ngc-mill"]
        );
    }
}
