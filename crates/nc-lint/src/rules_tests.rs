//! Tests of the rule data model: what a rule file may and may not say. Our own test data.

use super::*;

#[test]
fn reads_a_rule_file() {
    let text = r#"
control = "test"
title = "Test"
[[rule]]
id = "T-1"
kind = "requires_word"
triggers = ["G01"]
when = "motion"
any_of = ["F"]
scope = "modal"
fact = "Linear feed moves need a feed rate."
source = { doc = "DOC-1", page = 9 }
"#;
    let set = RuleSet::from_toml(text).unwrap();
    assert_eq!(set.rules.len(), 1);
    assert_eq!(set.rules[0].severity, Severity::Error);
    assert!(matches!(
        set.rules[0].check,
        Check::RequiresWord {
            when: When::Motion,
            scope: Scope::Modal,
            ..
        }
    ));
}

#[test]
fn rejects_a_bad_code() {
    for check in [
        "kind = \"forbidden_while\"\ncodes = [\"Gxx\"]\nstate = \"cutter_comp\"\n",
        "kind = \"cycle_return_r\"\ncycles = [\"Gxx\"]\n",
    ] {
        let err = RuleSet::from_toml(&format!("{BASE}{check}")).unwrap_err();
        assert!(err.contains("T-1"), "{err}");
    }
}

const BASE: &str = "control = \"test\"\ntitle = \"Test\"\n[[rule]]\nid = \"T-1\"\n\
                    fact = \"x\"\nsource = { doc = \"D\", page = 1 }\n";

#[test]
fn rejects_a_misspelt_key() {
    let good = "kind = \"requires_word\"\ntriggers = [\"G83\"]\nany_of = [\"Q\"]\n";
    assert!(RuleSet::from_toml(&format!("{BASE}{good}nonzero = true\n")).is_ok());
    for bad in [
        // check keys, for a check with fields and for one without
        format!("{good}non_zero = true\n"),
        format!("{good}scop = \"modal\"\n"),
        "kind = \"word_format\"\nwords = [\"X\"]\n".to_string(),
        // common keys
        format!("{good}severty = \"warning\"\n"),
    ] {
        let err = RuleSet::from_toml(&format!("{BASE}{bad}")).unwrap_err();
        assert!(
            err.contains("T-1") && err.contains("unknown field"),
            "{bad}: {err}"
        );
    }
}
