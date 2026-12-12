//! Tests of the rule file format: what a rule file may and may not say. Our own test data.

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

/// A rule on the active motion mode that names a code the modal state does not follow would
/// never fire, so the file is refused until the set names the code in `motions` or `cycles`.
#[test]
fn rejects_a_motion_code_that_the_modal_state_does_not_follow() {
    let together = "kind = \"words_together\"\ntriggers = [\"G01\", \"G32\"]\n\
                    first = [\"X\"]\nsecond = [\"U\"]\n";
    let needs = "kind = \"requires_word\"\ntriggers = [\"G32\"]\nany_of = [\"F\"]\n";
    let cycle = "kind = \"cycle_return_r\"\ncycles = [\"G32\"]\n";
    for check in [
        format!("{together}when = \"motion\"\n"),
        format!("{needs}when = \"motion\"\n"),
        format!("{together}when = \"arc\"\n"),
        format!("{needs}when = \"arc\"\n"),
        cycle.to_string(),
    ] {
        let err = RuleSet::from_toml(&format!("{BASE}{check}")).unwrap_err();
        assert!(err.contains("T-1") && err.contains("G32"), "{err}");
        for key in ["motions", "cycles"] {
            let named = format!("{key} = [\"G32\"]\n{BASE}{check}");
            assert!(RuleSet::from_toml(&named).is_ok(), "{named}");
        }
    }
    // A code that only has to be written in the block needs no modal state.
    for check in [together, needs] {
        assert!(RuleSet::from_toml(&format!("{BASE}{check}")).is_ok());
    }
    let err = RuleSet::from_toml(&format!("motions = [\"Gxx\"]\n{BASE}{needs}")).unwrap_err();
    assert!(err.contains("motions"), "{err}");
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
