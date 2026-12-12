//! Tests of the wave 5 generated rule sets (CamCraftLabs#440): seven controls from
//! `data/ncfacts/` (three more are skipped, docs/decisions/440-nclint-wave5.md).
//! The committed files match the generator, each rule fires on its faulty program
//! and not on its clean one, no claim has drifted, and a sample program of each
//! control lints with the expected findings.

use std::path::{Path, PathBuf};

use nc_lint::generate::{Spec, drift, generate};
use nc_lint::rules::Check;
use nc_lint::{RuleSet, lint};

/// The controls of wave 5 and the number of rules of each set
/// (docs/decisions/440-nclint-wave5.md).
const WAVE5: [(&str, usize); 7] = [
    ("heidenhain-tnc7", 3),
    ("hurco-winmax", 14),
    ("knd-10m", 12),
    ("knd-k0t", 9),
    ("masso-g3", 10),
    ("mazak-eia-iso", 17),
    ("mazak-eia-iso-lathe", 11),
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap()
}

fn facts(control: &str) -> Vec<ncfacts::Fact> {
    ncfacts::load_file(&root().join(format!("data/ncfacts/{control}.jsonl"))).unwrap()
}

fn spec(control: &str) -> Spec {
    Spec::from_toml(&read(&format!("rules/generated/spec/{control}.toml"))).unwrap()
}

fn generated(control: &str) -> RuleSet {
    RuleSet::from_toml(&read(&format!("rules/generated/{control}.toml"))).unwrap()
}

#[test]
fn committed_files_are_what_the_generator_writes() {
    for (c, _) in WAVE5 {
        let text = generate(&spec(c), &facts(c)).unwrap();
        assert_eq!(
            text,
            read(&format!("rules/generated/{c}.toml")),
            "{c}: run `nc-lint gen rules/generated/spec/{c}.toml --out rules/generated/{c}.toml`"
        );
    }
}

#[test]
fn rule_counts_match_the_decision_file() {
    for (c, n) in WAVE5 {
        assert_eq!(generated(c).rules.len(), n, "{c}");
    }
}

#[test]
fn every_rule_has_facts_and_a_test_that_fires_it() {
    for (c, _) in WAVE5 {
        let set = generated(c);
        let sp = spec(c);
        assert_eq!(set.rules.len(), sp.rules.len());
        for (rule, sr) in set.rules.iter().zip(&sp.rules) {
            assert_eq!(rule.id, sr.id);
            assert!(rule.id.starts_with(&c.to_uppercase()), "{}", rule.id);
            assert!(!rule.from_facts.is_empty(), "{} names no fact", rule.id);
            let fired = |text: &str| lint(text, &set).iter().any(|f| f.rule == rule.id);
            assert!(!fired(&sr.clean), "{} fires on its clean program", rule.id);
            assert!(fired(&sr.fault), "{} does not fire on its fault", rule.id);
        }
    }
}

#[test]
fn committed_rules_have_no_drift() {
    for (c, _) in WAVE5 {
        assert_eq!(drift(&generated(c), &facts(c)), Vec::<String>::new());
    }
}

/// Every code that a `claims` rule's check acts on has a claim that names it:
/// as the claim's subject, or in its object (a nose radius compensation claim
/// that lists G17/G18/G19 and G31). The drift watch then covers every code the
/// rule fires on.
#[test]
fn every_code_a_claims_rule_checks_is_named_by_a_claim() {
    for (c, _) in WAVE5 {
        for sr in spec(c).rules {
            if sr.predicate != "claims" {
                continue;
            }
            let value = toml::Value::Table(sr.check.clone().unwrap());
            let check: Check = value.try_into().unwrap();
            let codes: Vec<String> = match &check {
                Check::RequiresWord { triggers, .. } => triggers.clone(),
                Check::WordsTogether { triggers, .. } => triggers.clone(),
                Check::ForbiddenWhile { codes, .. } | Check::OnlyGCode { codes } => codes.clone(),
                Check::SameGroup { groups } => groups.concat(),
                Check::CycleReturnR { cycles } => [cycles.clone(), vec!["G99".into()]].concat(),
                _ => continue,
            };
            for code in &codes {
                assert!(
                    sr.claims
                        .iter()
                        .any(|cl| &cl.subject == code || cl.object.contains(code.as_str())),
                    "{}: the code {code} of the check is named by no claim",
                    sr.id
                );
            }
        }
    }
}

/// A sample program of each control: the good lines lint clean, the bad line
/// gives exactly the expected finding. The tail closes the program where the
/// set checks the program frame (the Heidenhain ISO end block).
#[test]
fn a_sample_program_of_each_control_lints_with_the_expected_findings() {
    let samples: [(&str, &str, &str, &str, &str); 7] = [
        (
            "heidenhain-tnc7",
            "%P1 G71 *\nN10 G98 L1*",
            "N20 G98*",
            "N99999999 %P1 G71 *\n",
            "HEIDENHAIN-TNC7-03",
        ),
        ("hurco-winmax", "G54.1 P1", "G54.1", "", "HURCO-WINMAX-07"),
        ("knd-10m", "M03 S1000", "M03 M08", "", "KND-10M-02"),
        (
            "knd-k0t",
            "G00 X10. Z5.",
            "G01 X12. U2. F100.",
            "",
            "KND-K0T-06",
        ),
        ("masso-g3", "T1 M06", "M06", "", "MASSO-G3-08"),
        (
            "mazak-eia-iso",
            "G40",
            "G40 G01 X2. F100.",
            "",
            "MAZAK-EIA-ISO-04",
        ),
        (
            "mazak-eia-iso-lathe",
            "G00 X0. Z5.",
            "G00 G83 X0. Z-10. Q2000 F0.1",
            "",
            "MAZAK-EIA-ISO-LATHE-07",
        ),
    ];
    for (c, good, bad, tail, rule) in samples {
        let set = generated(c);
        let program = format!("{good}\n{bad}\n{tail}");
        let line = good.lines().count() + 1;
        let found: Vec<(usize, String)> = lint(&program, &set)
            .into_iter()
            .map(|f| (f.line, f.rule))
            .collect();
        assert_eq!(found, vec![(line, rule.to_string())], "{c}");
    }
}

/// MASSO compensation works in G17 only, whichever comes first: the plane or
/// the compensation code. Both engines must refuse each order.
#[test]
fn masso_refuses_compensation_outside_the_xy_plane_in_either_order() {
    for (program, want) in [
        ("G18\nG41\nG01 X1. F100.\n", vec![(2, "MASSO-G3-10")]),
        ("G19\nG00 X0.\nG42\n", vec![(3, "MASSO-G3-10")]),
        ("G18 G41\n", vec![(1, "MASSO-G3-07")]),
        ("G41 G18\n", vec![(1, "MASSO-G3-07")]),
        ("G41\nG18\nG01 X1. F100.\n", vec![(2, "MASSO-G3-07")]),
        ("G42\nG19\n", vec![(2, "MASSO-G3-07")]),
        // G17 is active when compensation turns on: by default, or selected again.
        ("G41\nG01 X1. F100.\n", vec![]),
        ("G18\nG17\nG41\n", vec![]),
        ("G18\nG17 G41\n", vec![]),
        ("G41\nG40\nG18\n", vec![]),
    ] {
        both_engines_find("masso-g3", program, &want);
    }
}

/// Both engines give exactly these findings (line, rule) for the program.
fn both_engines_find(control: &str, program: &str, want: &[(usize, &str)]) {
    let found = lint(program, &generated(control));
    let found: Vec<_> = found.iter().map(|f| (f.line, f.rule.as_str())).collect();
    assert_eq!(found, want, "{control}: {program}");
    let foldin = camcraft_nclint::RuleSet::builtin(control).unwrap();
    let copy = camcraft_nclint::lint(program, &foldin);
    let copy: Vec<_> = copy.iter().map(|f| (f.line, f.rule.as_str())).collect();
    assert_eq!(copy, want, "fold-in {control}: {program}");
}

/// G99 is modal, so the KND 10M refuses G87 with a G99 of an earlier block too,
/// and G99 while G87 is active; G98, G80 or a move code ends the conflict.
#[test]
fn knd_10m_refuses_back_boring_with_the_r_point_return_across_blocks() {
    const G87: &str = "G87 X1. Y1. Z5. R-10. Q1. F100.\n";
    let bad = |line| vec![(line, "KND-10M-08")];
    for (program, want) in [
        (format!("G99\n{G87}"), bad(2)),
        (format!("G99 {G87}"), bad(1)),
        (format!("{G87}G99 X2.\n"), bad(2)),
        (format!("G98 {G87}X2.\nG99\nX3.\n"), bad(3)),
        // G80 ends the cycle, not the return mode.
        (
            format!("G99 G81 X1. Y1. Z-1. R1. F100.\nG80\n{G87}"),
            bad(3),
        ),
        // One finding for the cycle, not one for each hole.
        (format!("G99\n{G87}X2.\nX3.\n"), bad(2)),
        (G87.to_string(), vec![]),
        (format!("G99\nG98\n{G87}"), vec![]),
        (format!("G99\nG98 {G87}"), vec![]),
        (format!("{G87}G80\nG99\n"), vec![]),
        (format!("{G87}G00 X2.\nG99\n"), vec![]),
        ("G99\nG81 X1. Y1. Z-1. R1. F100.\n".to_string(), vec![]),
    ] {
        both_engines_find("knd-10m", &program, &want);
    }
}

/// The claims forbid a *change* of plane during compensation. The code of the
/// plane that is already active changes nothing: G17 at the start of the KND
/// mill, G18 at the start of the Mazak lathe.
#[test]
fn only_a_real_plane_change_during_compensation_is_refused() {
    for (control, rule, start, other, on) in [
        (
            "knd-10m",
            "KND-10M-06",
            "G17",
            "G18",
            "G41 D1 G01 X1. F100.\n",
        ),
        (
            "mazak-eia-iso-lathe",
            "MAZAK-EIA-ISO-LATHE-06",
            "G18",
            "G17",
            "G42 G01 X20. Z0. F0.2\n",
        ),
    ] {
        for (program, want) in [
            // unchanged: selected before, or the plane of the program start
            (format!("{start}\n{on}{start} G01 X21.\n"), vec![]),
            (format!("{on}{start} G01 X21.\n"), vec![]),
            (format!("{other}\n{on}{other} G01 X21.\n"), vec![]),
            (format!("{on}G40\n{other}\n"), vec![]),
            // changed
            (format!("{start}\n{on}{other} G01 X21.\n"), vec![(3, rule)]),
            (format!("{on}{other} G01 X21.\n"), vec![(2, rule)]),
            (format!("{on}G19\n"), vec![(2, rule)]),
            (format!("{other}\n{on}{start}\n"), vec![(3, rule)]),
        ] {
            both_engines_find(control, &program, &want);
        }
    }
}

/// Every drilling cycle that the claims of a control give turns the cycle state on, until G80
/// or a move code: the control's own codes (Mazak mill G75, lathe G88.2) too.
#[test]
fn every_cycle_of_the_control_blocks_the_codes_forbidden_in_a_cycle() {
    let of_group = |control: &str| -> Vec<String> {
        let cycle = |f: &ncfacts::Fact| {
            f.predicate == "in_modal_group" && f.object == "09" && f.subject != "G80"
        };
        let all = facts(control).into_iter().filter(cycle);
        all.map(|f| f.subject).collect()
    };
    let hole: Vec<String> = ["G83", "G84", "G84.2", "G85", "G87", "G88", "G88.2", "G89"]
        .map(String::from)
        .to_vec();
    for (control, cycles, count, forbidden, rule) in [
        (
            "mazak-eia-iso",
            of_group("mazak-eia-iso"),
            20,
            "G10 L2 P1 X0.",
            "MAZAK-EIA-ISO-07",
        ),
        (
            "mazak-eia-iso-lathe",
            hole,
            8,
            "G10 P1 X0. Z0.",
            "MAZAK-EIA-ISO-LATHE-08",
        ),
        ("knd-10m", of_group("knd-10m"), 12, "G28 X0.", "KND-10M-07"),
    ] {
        assert_eq!(cycles.len(), count, "{control}: {cycles:?}");
        for c in cycles {
            let on = format!("{c} X0. Z-5. R1. Q1. F100.\n");
            both_engines_find(control, &format!("{on}{forbidden}\n"), &[(2, rule)]);
            for end in ["G80", "G00 X5."] {
                both_engines_find(control, &format!("{on}{end}\n{forbidden}\n"), &[]);
            }
        }
    }
}

/// The Mazak lathe ignores a hole cycle that shares its block with a group 01 code, in either
/// order, and refuses one during nose radius compensation. The codes come from the claims, so a
/// cycle or a move code that the rules miss (a decimal code, a thread) fails here.
#[test]
fn mazak_lathe_refuses_every_hole_cycle_with_a_move_code_or_compensation() {
    let control = "mazak-eia-iso-lathe";
    let group = |n: &str| -> std::collections::BTreeSet<String> {
        let in_group = |f: &ncfacts::Fact| f.predicate == "in_modal_group" && f.object == n;
        let all = facts(control).into_iter().filter(in_group);
        all.map(|f| f.subject).collect()
    };
    let moves = group("01");
    assert_eq!(moves.len(), 8, "{moves:?}");
    let mut cycles = group("09");
    cycles.retain(|c| c.starts_with("G8") && c != "G80");
    assert_eq!(cycles.len(), 8, "{cycles:?}");
    for c in &cycles {
        let words = "X0. Z-5. R1. F100.\n";
        for m in &moves {
            for program in [format!("{m} {c} {words}"), format!("{c} {m} {words}")] {
                both_engines_find(control, &program, &[(1, "MAZAK-EIA-ISO-LATHE-07")]);
            }
            both_engines_find(control, &format!("{m} X0. Z5. F1.\n{c} {words}"), &[]);
        }
        let on = "G42 G01 X20. Z0. F0.2\n";
        let rule = "MAZAK-EIA-ISO-LATHE-06";
        both_engines_find(control, &format!("{on}{c} {words}"), &[(2, rule)]);
        both_engines_find(control, &format!("{on}G40\n{c} {words}"), &[]);
    }
}

/// G75 is a boring cycle on the Mazak mill only: another set does not take it for one.
#[test]
fn a_cycle_of_one_control_is_no_cycle_on_another() {
    assert_eq!(generated("knd-10m").cycles, Vec::<String>::new());
    both_engines_find("knd-10m", "G75 X0. Z-5. R1. F100.\nG28 X0.\n", &[]);
}

/// X with U, and Z with W, are refused on every move that the KND K0T rules name, the G32 thread
/// too: in its own block, in a later block of the same mode, and after another mode.
#[test]
fn knd_k0t_refuses_two_end_points_on_one_axis_on_every_move() {
    for (pair, clean, rule) in [
        ("X12. U2.", ["X12.", "U2."], "KND-K0T-06"),
        ("Z-5. W-5.", ["Z-5.", "W-5."], "KND-K0T-07"),
    ] {
        for g in ["G00", "G01", "G02", "G03", "G32"] {
            let start = "G97 S500\nM03\n";
            for (program, line) in [
                (format!("{start}{g} {pair} F1.\n"), 3),
                (format!("{start}{g} X20. W-1. F1.\n{pair}\n"), 4),
                (format!("G00 X20. Z5.\nG01 X19. F1.\n{g} {pair}\n"), 3),
            ] {
                both_engines_find("knd-k0t", &program, &[(line, rule)]);
                let found = lint(&program, &generated("knd-k0t"));
                assert!(found[0].message.starts_with(g), "{}", found[0].message);
            }
            for word in clean {
                let program = format!("{start}{g} {word} F1.\n{word}\nG04 U1.\nG00 {word}\n");
                both_engines_find("knd-k0t", &program, &[]);
            }
        }
        // The dwell's words are its own, and no mode is active before the first move.
        both_engines_find("knd-k0t", &format!("G32 X20. F1.\nG04 {pair}\n"), &[]);
        both_engines_find("knd-k0t", &format!("{pair}\n"), &[]);
    }
}

/// A removed claim makes the generator refuse the rule, and a changed claim
/// is drift that names the rule.
#[test]
fn a_removed_or_changed_claim_is_refused_or_drifts() {
    let c = "knd-10m";
    let all = facts(c);
    let is_it = |f: &ncfacts::Fact| f.subject == "G87" && f.predicate == "conflicts_with";
    let gone: Vec<_> = all.iter().filter(|f| !is_it(f)).cloned().collect();
    let err = generate(&spec(c), &gone).unwrap_err();
    assert!(err.contains("KND-10M-08"), "{err}");
    let changed: Vec<_> = all
        .iter()
        .cloned()
        .map(|mut f| {
            if is_it(&f) {
                f.object = "something else".into();
            }
            f
        })
        .collect();
    let msgs = drift(&generated(c), &changed);
    assert!(msgs.iter().any(|m| m.contains("KND-10M-08")), "{msgs:?}");
}
