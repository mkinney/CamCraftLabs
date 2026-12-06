//! The rules that `Rules::from_facts` reads from the real tormach-pathpilot facts.

mod common;

use nc_sim::rules::{Need, Support, code_of};

#[test]
fn codes_parse_with_decimals() {
    assert_eq!(code_of("G91.1"), Some(('G', 911)));
    assert_eq!(code_of("G10 L2"), Some(('G', 100)));
    assert_eq!(code_of("M06"), Some(('M', 60)));
    assert_eq!(code_of("T"), None);
    assert_eq!(code_of("#5220"), None);
}

#[test]
fn support_comes_from_facts_with_a_page() {
    let (rules, _) = common::rules_and_machine();
    // G09 is "not supported" with no qualifier; G12 is "not supported on mill/router".
    for code in [('G', 90), ('G', 120)] {
        match rules.support_of(code) {
            Support::Unsupported(c) => {
                assert!(c.page > 0);
                assert!(c.fact.starts_with("tormach-pathpilot/"));
            }
            other => panic!("expected unsupported, got {other:?}"),
        }
    }
    assert!(matches!(rules.support_of(('G', 0)), Support::Documented(_)));
    assert!(matches!(
        rules.support_of(('G', 730)),
        Support::Documented(_)
    ));
}

#[test]
fn a_lathe_only_fact_does_not_refuse_the_mill() {
    let (rules, _) = common::rules_and_machine();
    // "G32 lathe: not supported on lathe" is a lathe fact; G76 "lathe only" is not read for a mill.
    assert!(!matches!(
        rules.support_of(('G', 320)),
        Support::Documented(_)
    ));
}

#[test]
fn a_code_without_facts_is_unknown_not_accepted() {
    let (rules, _) = common::rules_and_machine();
    assert_eq!(rules.support_of(('G', 9990)), &Support::Unknown);
}

#[test]
fn groups_needs_and_limits_are_read() {
    let (rules, _) = common::rules_and_machine();
    assert_eq!(rules.group.get(&('M', 80)).map(|g| g.0), Some(8));
    assert_eq!(rules.group.get(&('M', 90)).map(|g| g.0), Some(8));
    let needs = rules.needs.get(&('G', 730)).expect("G73 needs words");
    assert!(needs.iter().any(|(n, _)| *n == Need::Letter('Q')));
    assert!(needs.iter().any(|(n, _)| *n == Need::Letter('R')));
    assert_eq!(rules.limits.line_chars.as_ref().map(|l| l.0), Some(256));
    assert_eq!(rules.limits.m_words.as_ref().map(|l| l.0), Some(4));
    assert_eq!(rules.limits.tool_max.as_ref().map(|l| l.0), Some(1000));
    assert_eq!(
        rules.limits.work_offset_max.as_ref().map(|l| l.0),
        Some(500)
    );
    assert_eq!(
        rules.limits.program_lines.as_ref().map(|l| l.0),
        Some(999_999)
    );
}

#[test]
fn alarm_texts_carry_their_citation() {
    let (rules, _) = common::rules_and_machine();
    let c = rules
        .alarm(('G', 730), "negative or zero")
        .expect("G73 Q alarm");
    assert!(c.page > 0 && !c.document.is_empty());
}
