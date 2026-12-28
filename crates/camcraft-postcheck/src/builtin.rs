//! The built-in bindings of the post checks and how a binding is read from JSON. Split from
//! `binding.rs` to keep each file short. Our own format (CamCraftLabs#663).

use crate::{
    Error,
    binding::{Binding, FactRef},
};

include!(concat!(env!("OUT_DIR"), "/rules.rs"));

/// Additive rules only: fragments cannot change a control's modal behaviour.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RuleFragment {
    control: String,
    rules: Vec<crate::Rule>,
}

/// A code that a fragment may list: `G72`, `M19`, `G5.1`. The parser of the walk rounds to tenths and
/// takes any letter, so a slip such as `G72.01` or `72` would otherwise become a different code.
fn is_code(code: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let Some(number) = code.strip_prefix(['G', 'M']) else {
        return false;
    };
    match number.split_once('.') {
        Some((whole, tenth)) => digits(whole) && tenth.len() == 1 && digits(tenth),
        None => digits(number),
    }
}

fn add_fragments(binding: &mut Binding, fragments: &[(&str, &str)]) -> Result<(), Error> {
    for (name, text) in fragments {
        let fragment: RuleFragment = serde_json::from_str(text)
            .map_err(|e| Error::Binding(format!("rule fragment {name}: {e}")))?;
        if !BUILTIN.contains(&fragment.control.as_str()) {
            return Err(Error::Binding(format!(
                "rule fragment {name}: unknown control {}",
                fragment.control
            )));
        }
        if fragment.rules.is_empty() {
            return Err(Error::Binding(format!("rule fragment {name}: no rules")));
        }
        for rule in &fragment.rules {
            if let crate::Rule::Word { word, .. } = rule
                && word.needed
                && word.codes.is_empty()
            {
                return Err(Error::Binding(format!(
                    "rule fragment {name}: required word {} needs codes",
                    word.letters
                )));
            }
            if let crate::Rule::ToolNumber { tool, .. } = rule
                && tool.codes.is_empty()
                && (tool.needed || !tool.l.is_empty())
            {
                return Err(Error::Binding(format!(
                    "rule fragment {name}: tool number {} needs codes",
                    tool.letter
                )));
            }
            let planes = match rule {
                crate::Rule::CompPlane { planes, .. } => planes.as_slice(),
                _ => &[],
            };
            for code in rule.codes().iter().chain(planes) {
                if !is_code(code) {
                    return Err(Error::Binding(format!(
                        "rule fragment {name}: bad code `{code}`: expected G or M and a number with at most one decimal"
                    )));
                }
            }
        }
        if fragment.control == binding.control {
            binding.rules.extend(fragment.rules);
        }
    }
    Ok(())
}

/// The controls with a built-in binding.
pub const BUILTIN: [&str; 4] = [
    "tormach-pathpilot",
    "linuxcnc",
    "haas-ngc-mill",
    "fanuc-0if-mc",
];

impl Binding {
    /// Every fact that the binding cites outside its rules.
    pub fn behaviour_facts(&self) -> impl Iterator<Item = &FactRef> {
        self.tool_change_stops_spindle
            .iter()
            .chain(&self.dwell_takes_x)
            .chain(&self.cycle_follows_plane)
            .chain(&self.length_offset_takes_axes)
            .chain(&self.dynamic_comp)
            .chain(&self.saves_state)
            .chain(&self.semicolon_ends_block)
            .chain(self.cycle_words_kept.iter().map(|k| &k.fact))
    }

    /// Reads a binding from JSON text.
    pub fn from_json(text: &str) -> Result<Self, Error> {
        serde_json::from_str(text).map_err(|e| Error::Binding(e.to_string()))
    }

    /// The built-in binding of a control (see [`BUILTIN`]).
    pub fn builtin(control: &str) -> Result<Self, Error> {
        let text = match control {
            "tormach-pathpilot" => include_str!("../bindings/tormach-pathpilot.json"),
            "linuxcnc" => include_str!("../bindings/linuxcnc.json"),
            "haas-ngc-mill" => include_str!("../bindings/haas-ngc-mill.json"),
            "fanuc-0if-mc" => include_str!("../bindings/fanuc-0if-mc.json"),
            other => {
                return Err(Error::UnknownControl(format!(
                    "{other} (built in: {})",
                    BUILTIN.join(", ")
                )));
            }
        };
        let mut b = Self::from_json(text)?;
        if b.control != control {
            return Err(Error::Binding(format!(
                "built-in binding for {control} names control {}",
                b.control
            )));
        }
        add_fragments(&mut b, RULE_FRAGMENTS)?;
        Ok(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn broken_fragments_are_errors_instead_of_silent_omissions() {
        for text in [
            "{",
            r#"{"control":"typo","rules":[]}"#,
            r#"{"control":"haas-ngc-mill","rules":[]}"#,
            r#"{"control":"haas-ngc-mill","rules":[],"semicolon_ends_block":null}"#,
            r#"{"control":"haas-ngc-mill","rules":[{"check":"typo"}]}"#,
        ] {
            let mut binding = Binding::builtin("linuxcnc").expect("binding");
            let error = add_fragments(&mut binding, &[("broken", text)])
                .expect_err("invalid fragment must be refused");
            assert!(
                error.to_string().contains("rule fragment broken"),
                "{error}"
            );
        }
    }

    #[test]
    fn a_needed_tool_word_without_codes_is_refused() {
        for extra in [r#""needed":true"#, r#""l":[1]"#] {
            let text = format!(
                r#"{{"control":"linuxcnc","rules":[{{"check":"tool-number","tool":{{"letter":"P","zero":"refused",{extra}}},"severity":"error","fact":{{"subject":"s","qualifier":"","predicate":"p","object":"o","source":"d","page":1}}}}]}}"#
            );
            let mut binding = Binding::builtin("linuxcnc").expect("binding");
            let error = add_fragments(&mut binding, &[("tools", &text)]).expect_err("no codes");
            assert!(error.to_string().contains("needs codes"), "{error}");
        }
    }

    #[test]
    fn a_fragment_with_a_bad_code_is_refused_by_name() {
        let good = include_str!("../bindings/rules/haas-g72-words.json");
        for bad in [
            "Gbad", "", "G", "72", "X72", "G72.01", "G-72", "Gnan", "G72.",
        ] {
            let text = good.replacen("[\"G72\"]", &format!("[\"{bad}\"]"), 1);
            // Also refused while another control loads.
            for control in ["haas-ngc-mill", "linuxcnc"] {
                let mut binding = Binding::builtin(control).expect("binding");
                let error = add_fragments(&mut binding, &[("broken", &text)])
                    .expect_err("a bad code must be refused")
                    .to_string();
                assert!(
                    error.contains(&format!("rule fragment broken: bad code `{bad}`")),
                    "{error}"
                );
            }
        }
        for ok in ["G5.1", "M19"] {
            assert!(is_code(ok), "{ok}");
        }
    }

    #[test]
    fn required_word_fragments_need_trigger_codes() {
        let good = include_str!("../bindings/rules/haas-g72-words.json");
        for replacement in ["", "\"codes\": [], "] {
            let text = good.replacen("\"codes\": [\"G72\"], ", replacement, 1);
            for control in ["haas-ngc-mill", "linuxcnc"] {
                let mut binding = Binding::builtin(control).expect("binding");
                let original = binding.clone();
                let error = add_fragments(&mut binding, &[("missing-codes", &text)])
                    .expect_err("a required word needs trigger codes")
                    .to_string();
                assert!(error.contains("rule fragment missing-codes"), "{error}");
                assert!(error.contains("required word I needs codes"), "{error}");
                assert_eq!(binding, original);
            }
        }
    }

    #[test]
    fn compensation_plane_fragment_codes_are_validated() {
        let linux =
            Binding::from_json(include_str!("../bindings/linuxcnc.json")).expect("base binding");
        let rule = linux
            .rules
            .iter()
            .find(|r| matches!(r, crate::Rule::CompPlane { .. }))
            .expect("compensation plane rule");
        for planes in [vec!["Gbad"], vec!["G17", "G72.01"]] {
            let mut rule = serde_json::to_value(rule).expect("rule JSON");
            rule["planes"] = serde_json::json!(planes);
            let text = serde_json::json!({"control": "linuxcnc", "rules": [rule]}).to_string();
            for control in ["haas-ngc-mill", "linuxcnc"] {
                let mut binding = Binding::builtin(control).expect("binding");
                let original = binding.clone();
                let error = add_fragments(&mut binding, &[("bad-plane", &text)])
                    .expect_err("a bad plane code must be refused")
                    .to_string();
                assert!(
                    error.contains("rule fragment bad-plane: bad code"),
                    "{error}"
                );
                assert!(
                    error.contains(planes.last().expect("last plane")),
                    "{error}"
                );
                assert_eq!(binding, original);
            }
        }
        let text = serde_json::json!({"control": "linuxcnc", "rules": [rule]}).to_string();
        let mut binding = Binding::builtin("linuxcnc").expect("binding");
        let count = binding.rules.len();
        add_fragments(&mut binding, &[("good-plane", &text)]).expect("valid planes");
        assert_eq!(binding.rules.len(), count + 1);
    }

    #[test]
    fn unscoped_word_limits_remain_valid_in_fragments() {
        let mut fragment: serde_json::Value =
            serde_json::from_str(include_str!("../bindings/rules/haas-g72-words.json"))
                .expect("fragment JSON");
        fragment["rules"][0]["word"] = serde_json::json!({"letters": "S", "min": 0});
        fragment["rules"].as_array_mut().expect("rules").truncate(1);
        let mut binding = Binding::builtin("haas-ngc-mill").expect("binding");
        add_fragments(&mut binding, &[("word-limit", &fragment.to_string())])
            .expect("unscoped value limits do not require codes");
        let report = crate::check("S-1", &binding, None).expect("report");
        assert!(
            report
                .findings
                .iter()
                .any(|f| f.message.contains("S-1 is below 0"))
        );
    }

    #[test]
    fn custom_bindings_do_not_inherit_builtin_fragments() {
        let text = include_str!("../bindings/haas-ngc-mill.json");
        let custom = Binding::from_json(text).expect("custom binding");
        let builtin = Binding::builtin("haas-ngc-mill").expect("built-in binding");
        assert!(builtin.rules.len() > custom.rules.len());
        let custom_report = crate::check("G72", &custom, None).expect("report");
        assert!(
            !custom_report
                .findings
                .iter()
                .any(|f| f.message.starts_with("G72"))
        );
    }
}
