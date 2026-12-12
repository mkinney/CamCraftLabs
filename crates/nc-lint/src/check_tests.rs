//! Tests of the lint engine against the pilot rule files (facts from control manuals).

use super::*;

const FANUC: &str = include_str!("../../../rules/generated/fanuc-0if-mc.toml");
const HAAS: &str = include_str!("../../../rules/generated/haas-ngc-mill.toml");
const TORMACH: &str = include_str!("../../../rules/generated/tormach-pathpilot.toml");
const LINUXCNC: &str = include_str!("../../../rules/generated/linuxcnc.toml");

fn ids(text: &str, rules: &str) -> Vec<(usize, String)> {
    let set = RuleSet::from_toml(rules).unwrap();
    lint(text, &set)
        .into_iter()
        .map(|f| (f.line, f.rule))
        .collect()
}

fn has(found: &[(usize, String)], line: usize, rule: &str) -> bool {
    found.iter().any(|(l, r)| *l == line && r == rule)
}

#[test]
fn rule_files_load_with_10_to_30_rules_and_unique_ids() {
    for text in [FANUC, HAAS, TORMACH, LINUXCNC] {
        let set = RuleSet::from_toml(text).unwrap();
        assert!((10..=30).contains(&set.rules.len()), "{}", set.control);
        let mut ids: Vec<&str> = set.rules.iter().map(|r| r.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), set.rules.len());
        assert!(
            set.rules
                .iter()
                .all(|r| r.source.page > 0 && !r.fact.is_empty())
        );
    }
}

#[test]
fn clean_program_has_no_findings() {
    let text = "%\nO0001\nG21\nG90 G17 G94 G54 G40 G49 G80\nT1 M6\nG43 H1\nS1000 M3\n\
                G00 X0. Y0. Z5.\nG01 Z-1. F100.\nG02 X10. Y0. I5. J0.\nG83 X5. Y5. Z-10. R2. Q2. F50.\n\
                G80\nG91 G28 Z0.\nM30\n%\n";
    assert_eq!(ids(text, FANUC), []);
    assert_eq!(ids(text, HAAS), []);
}

#[test]
fn fanuc_rules_fire() {
    let text = "O12345\nG00 X10 Y0.\nG01 X5.\nF0.\nG02 X0. Y5.\nG83 X1. Y1. Z-5. R1. F10.\n\
                G28 Z0.\nG80\nG41 D1 G01 X1. F10.\nG18\nG40\nG02 X2. Y2. I1. J0.\nG40 X3.\nG01 X\n";
    let f = ids(text, FANUC);
    assert!(has(&f, 1, "FANUC-0IF-MC-02"), "{f:?}");
    assert!(has(&f, 2, "FANUC-0IF-MC-01"), "{f:?}");
    assert!(has(&f, 3, "FANUC-0IF-MC-03"), "{f:?}");
    assert!(has(&f, 4, "FANUC-0IF-MC-04"), "{f:?}");
    assert!(has(&f, 5, "FANUC-0IF-MC-05"), "{f:?}");
    assert!(has(&f, 6, "FANUC-0IF-MC-06"), "{f:?}");
    assert!(has(&f, 7, "FANUC-0IF-MC-07"), "{f:?}");
    assert!(has(&f, 10, "FANUC-0IF-MC-08"), "{f:?}");
    assert!(has(&f, 13, "FANUC-0IF-MC-09"), "{f:?}");
    assert!(has(&f, 14, "FANUC-0IF-MC-10"), "{f:?}");
}

#[test]
fn haas_rules_fire() {
    let text = "G00 X1 Y0. Z0.\nM3 M8 S100\nG00 G01 X2.\nG01 X3.\nG43 H0\nG41 X1.\n\
                G02 X4. Y0. R1. I1.\nG03 X4. Y0. R2.\nG81 X1. Y1. R1. F5.\nG80\nM06\n";
    let f = ids(text, HAAS);
    for (line, rule) in [
        (1, "HAAS-NGC-MILL-01"),
        (2, "HAAS-NGC-MILL-02"),
        (3, "HAAS-NGC-MILL-03"),
        (4, "HAAS-NGC-MILL-04"),
        (5, "HAAS-NGC-MILL-05"),
        (6, "HAAS-NGC-MILL-06"),
        (7, "HAAS-NGC-MILL-07"),
        (8, "HAAS-NGC-MILL-08"),
        (9, "HAAS-NGC-MILL-09"),
        (11, "HAAS-NGC-MILL-10"),
    ] {
        assert!(has(&f, line, rule), "{rule} at {line}: {f:?}");
    }
}

#[test]
fn zero_without_decimal_and_macro_blocks_pass() {
    let f = ids("G00 X0 Y0\n#100=5\nG01 X#100 F10.\n", FANUC);
    assert_eq!(f, []);
}

#[test]
fn empty_program_reports_line_one() {
    let f = ids("", LINUXCNC);
    assert_eq!(f, [(1, "LINUXCNC-21".to_string())]);
}

#[test]
fn same_block_only_for_states_a_block_code_sets() {
    let rule = [
        "control = \"t\"",
        "title = \"T\"",
        "[[rule]]",
        "id = \"T-1\"",
        "kind = \"forbidden_while\"",
        "codes = [\"G28\"]",
        "state = \"canned_cycle\"",
        "same_block = true",
        "fact = \"x\"",
        "source = { doc = \"D\", page = 1 }",
    ]
    .join("\n");
    for state in ["canned_cycle", "arc_motion", "not_xy_plane"] {
        let err = RuleSet::from_toml(&rule.replace("canned_cycle", state)).unwrap_err();
        assert!(err.contains("T-1") && err.contains("same_block"), "{err}");
    }
    let ok = rule.replace("canned_cycle", "cutter_comp");
    assert!(RuleSet::from_toml(&ok).is_ok());
}

#[test]
fn fanuc_rules_keep_the_state_before_the_block() {
    // FANUC-0IF-MC-08 has no same_block: a plane code in the block that turns
    // compensation on is not flagged, only a plane change while it is on.
    let f = ids("G00 X0 Y0\nG41 D1 G17 G01 X1. F100.\nG18\n", FANUC);
    assert!(!has(&f, 2, "FANUC-0IF-MC-08"), "{f:?}");
    assert!(has(&f, 3, "FANUC-0IF-MC-08"), "{f:?}");
}

#[test]
fn finding_names_its_source() {
    let set = RuleSet::from_toml(FANUC).unwrap();
    let f = lint("G00 X10\n", &set);
    assert_eq!(f[0].source, "D74F-0210-PB11-02.1-2018 p.98");
    assert_eq!(f[0].severity, Severity::Error);
}

const GRBL: &str = include_str!("../../../rules/generated/grbl.toml");

#[test]
fn grbl_rules_accept_a_clean_program_and_catch_unsupported_codes() {
    let clean = "G21 G17 G90 G91.1 G94 G40 G80\nS1000 M3\nG0 Z5\nG1 X1 Y1 F100\n\
                 G2 X2 Y2 I1 J0\nG4 P0.5\nG53 G0 Z0\nM30\n";
    assert!(ids(clean, GRBL).is_empty(), "{:?}", ids(clean, GRBL));
    let bad = "G21\nT1 M6\nG43 H1\nG81 X1 Y1 Z-1 R1 F50\nG64\nG41 D1\n";
    let found = ids(bad, GRBL);
    for line in 2..=6 {
        assert!(has(&found, line, "GRBL-02"), "line {line}: {found:?}");
    }
    assert!(!has(&found, 1, "GRBL-02"));
}

#[test]
fn only_g_code_flags_a_shared_block_and_ignores_a_lone_code() {
    let set = RuleSet::from_toml(
        "control = \"x\"\ntitle = \"x\"\n[[rule]]\nid = \"X-1\"\nkind = \"only_g_code\"\n\
         codes = [\"G04\"]\nfact = \"f\"\nsource = { doc = \"d\", page = 1 }\n",
    )
    .unwrap();
    assert!(lint("G4 P1\nG90 G1 X1 F10\n", &set).is_empty());
    let found = lint("G4 P1 G90\n", &set);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].message.contains("G90"), "{}", found[0].message);
}

#[test]
fn only_g_code_with_two_listed_codes_in_one_block_gives_one_finding() {
    let set = RuleSet::from_toml(
        "control = \"x\"\ntitle = \"x\"\n[[rule]]\nid = \"X-1\"\nkind = \"only_g_code\"\n\
         codes = [\"G04\", \"G11\"]\nfact = \"f\"\nsource = { doc = \"d\", page = 1 }\n",
    )
    .unwrap();
    // The first listed code that is present is the subject; the other is named as a companion.
    let found = lint("G4 P1 G11\n", &set);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].message.starts_with("G04 "), "{}", found[0].message);
    assert!(found[0].message.contains("G11"), "{}", found[0].message);
}
