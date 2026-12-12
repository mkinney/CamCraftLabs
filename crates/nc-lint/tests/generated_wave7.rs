//! The generated rule sets of CamCraftLabs#442 (wave 7): the committed files are what the
//! generator writes, each rule fires on its faulty program only, and one good and one bad
//! sample program of each control gives the expected findings in both engines. The programs
//! are our own.

use std::path::{Path, PathBuf};

use nc_lint::RuleSet;
use nc_lint::generate::{Spec, drift, generate};
use nc_lint::rules::Check;

/// The controls with a set, and the number of its rules (as in the decision file).
const CONTROLS: [(&str, usize); 6] = [
    ("okuma-osp-p300", 31),
    ("okuma-osp-u100l", 33),
    ("okuma-osp5000l-g", 25),
    ("okuma-osp5020m", 28),
    ("prototrak", 4),
    ("sinumerik-801t", 14),
];

/// The controls that the decision file skips.
const SKIPPED: [&str; 4] = ["planetcnc", "richauto", "ruida-rdc6445g", "ruida-rdc644xg"];

const OKUMA: [&str; 4] = [
    "okuma-osp-p300",
    "okuma-osp-u100l",
    "okuma-osp5000l-g",
    "okuma-osp5020m",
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

/// `(line, rule id)` of each finding, the same in this engine and the fold-in crate.
fn findings(control: &str, program: &str) -> Vec<(usize, String)> {
    let foldin = camcraft_nclint::RuleSet::builtin(control).unwrap();
    let a: Vec<_> = nc_lint::lint(program, &generated(control))
        .into_iter()
        .map(|f| (f.line, f.rule))
        .collect();
    let b: Vec<_> = camcraft_nclint::lint(program, &foldin)
        .into_iter()
        .map(|f| (f.line, f.rule))
        .collect();
    assert_eq!(a, b, "{control}: the engines differ\n{program}");
    a
}

/// Lints `good`, then `good` with its line `from` replaced by `to`: only that line is
/// found, by `rule`.
fn good_and_bad(control: &str, good: &str, from: &str, to: &str, rule: &str) {
    assert_eq!(findings(control, good), [], "{control}: the good program");
    let at: Vec<usize> = (1..)
        .zip(good.lines())
        .filter(|(_, l)| *l == from)
        .map(|(n, _)| n)
        .collect();
    assert_eq!(at.len(), 1, "{control}: `{from}` is not one line");
    let bad = good.replace(&format!("{from}\n"), &format!("{to}\n"));
    assert_eq!(
        findings(control, &bad),
        [(at[0], rule.to_string())],
        "{control}: the bad program"
    );
}

#[test]
fn committed_files_are_what_the_generator_writes() {
    for (c, count) in CONTROLS {
        let text = generate(&spec(c), &facts(c)).unwrap();
        assert_eq!(text, read(&format!("rules/generated/{c}.toml")), "{c}");
        let set = generated(c);
        assert_eq!(set.rules.len(), count, "{c}: update the decision file");
        assert_eq!(drift(&set, &facts(c)), Vec::<String>::new());
    }
}

#[test]
fn every_rule_fires_on_its_faulty_program_only() {
    for (c, _) in CONTROLS {
        for rule in spec(c).rules {
            let fired = |program: &str| findings(c, program).iter().any(|(_, r)| *r == rule.id);
            assert!(
                !fired(&rule.clean),
                "{} fires on its clean program",
                rule.id
            );
            assert!(fired(&rule.fault), "{} misses its faulty program", rule.id);
        }
    }
}

/// The same demand as in `generated.rs`: each code that a `claims` rule can fire on has
/// a claim of its own, so the drift watch covers it.
#[test]
fn every_code_of_a_claims_rule_has_its_own_claim() {
    let norm = |s: &str| {
        let (letter, num) = s.split_at(1);
        num.parse::<u32>()
            .map_or(s.to_string(), |n| format!("{letter}{n:02}"))
    };
    for (c, _) in CONTROLS {
        for rule in spec(c).rules {
            let Some(check) = rule.check.clone() else {
                continue;
            };
            let codes = match toml::Value::Table(check).try_into().unwrap() {
                Check::RequiresWord { triggers, .. } | Check::WordsTogether { triggers, .. } => {
                    triggers
                }
                Check::ForbiddenWhile { codes, .. } => codes,
                _ => continue,
            };
            for code in codes {
                assert!(
                    rule.claims.iter().any(|f| norm(&f.subject) == norm(&code)),
                    "{}: {code} has no claim of its own",
                    rule.id
                );
            }
        }
    }
}

/// A skipped control has no set, and the decision file names it.
#[test]
fn the_skipped_controls_are_recorded() {
    let decision = read("docs/decisions/442-nc-lint-wave7.md");
    for c in SKIPPED {
        assert!(decision.contains(&format!("`{c}`")), "{c} is not recorded");
        assert!(!root().join(format!("rules/generated/{c}.toml")).exists());
        assert!(camcraft_nclint::RuleSet::builtin(c).is_err(), "{c}");
    }
}

/// A turned part: face, contour with nose radius compensation, chamfer, thread. It is a
/// valid program of the three Okuma lathe controls.
const OKUMA_LATHE: &str = "O1234\nN10 G50 S2500\nN20 G00 X200 Z100\nN30 T010101 M42\n\
    N40 G96 S180 M03 M08\nN50 G00 X42 Z2\nN60 G01 G42 X36 F0.2\nN70 G01 Z-20\n\
    N80 G02 X46 Z-25 L5\nN90 G01 G75 X60 L1\nN100 G00 G40 X70\nN110 G97 S600 M03\n\
    N120 G00 X34 Z5\nN130 G33 X29.4 Z-18 F2\nN140 X28.9\nN150 G00 X34 Z5\n\
    N160 G71 X27.4 Z-18 H2.6 D0.6\n$ U0.1 F2 M33 M73\nN170 G04 F2\nN180 G00 X200 Z100 M05\nM02\n";

#[test]
fn okuma_osp_p300() {
    let (from, to) = ("N80 G02 X46 Z-25 L5", "N80 G02 X46 Z-25 L5 K-5");
    good_and_bad("okuma-osp-p300", OKUMA_LATHE, from, to, "OKUMA-OSP-P300-04");
}

#[test]
fn okuma_osp_u100l() {
    let (from, to) = ("N170 G04 F2", "N170 G04");
    good_and_bad(
        "okuma-osp-u100l",
        OKUMA_LATHE,
        from,
        to,
        "OKUMA-OSP-U100L-01",
    );
}

#[test]
fn okuma_osp5000l_g() {
    let (from, to) = ("N10 G50 S2500", "N10 G50 S2500 M42");
    let id = "OKUMA-OSP5000L-G-15";
    good_and_bad("okuma-osp5000l-g", OKUMA_LATHE, from, to, id);
}

#[test]
fn okuma_osp5020m() {
    let good = "O0100\nN1 G15 H1\nN2 T1 M06\nN3 G90 G17 G00 X0 Y0 S3000\nN4 G56 H1 Z50 M03\n\
        N5 M08\nN6 G01 Z-5 F300\nN7 G41 D1 X10\nN8 G03 X20 Y10 R10\nN9 G01 G40 X40\n\
        N10 G00 Z50\nN11 G81 X50 Y50 Z-10 R2 F200 M54\nN12 X60\nN13 G80\nN14 G15 H2\n\
        N15 G04 P1\nN16 M05\nN17 M02\n";
    let (from, to) = ("N14 G15 H2", "N14 G15");
    good_and_bad("okuma-osp5020m", good, from, to, "OKUMA-OSP5020M-02");
}

#[test]
fn prototrak() {
    let good = "N10 G20 G17\nN20 T1 M06\nN30 M03 S1500\nN40 G00 X0 Y0 Z1\nN50 G01 Z-.1 F5\n\
        N60 G41 X1\nN70 G02 X2 Y1 I0 J1\nN80 G40 G01 X3\nN90 M98 P200 L2\nN100 M05\nN110 M30\n";
    good_and_bad(
        "prototrak",
        good,
        "N20 T1 M06",
        "N20 T100 M06",
        "PROTOTRAK-04",
    );
}

#[test]
fn sinumerik_801t() {
    let good = "N10 G18 G90 G95 G54 G40\nN20 T1 D1\nN30 G96 S200 LIMS=2500 M4 M8\nN40 G0 X42 Z2\n\
        N50 G1 G42 X40 Z0 F0.2\nN60 G2 X50 Z-5 CR=5\nN70 G1 Z-30\nN80 G1 G40 X60\n\
        N90 G97 S500 M3\nN100 G33 Z-30 K2\nN110 G0 X80\nN120 G4 S30\nN130 G74 X0 Z0\n\
        N140 L10 P2\nN150 M2\n";
    let (from, to) = ("N130 G74 X0 Z0", "N130 G0 G74 X0 Z0");
    // G0 and G74 are in two groups, so only the own-block rule finds the line.
    good_and_bad("sinumerik-801t", good, from, to, "SINUMERIK-801T-01");
}

/// A `$` line adds its words to the block before it (the four Okuma controls): the words
/// of both lines count, a finding names the first line, and the mark itself is no fault.
#[test]
fn a_dollar_line_continues_the_block_of_the_okuma_controls() {
    for c in OKUMA {
        assert_eq!(spec(c).continuation, Some('$'), "{c}");
        assert_eq!(generated(c).continuation, Some('$'), "{c}");
    }
    let c = "okuma-osp-p300";
    let cycle = "G73 X20 Z-30 I2 K3 D1 F0.1\nM02\n";
    for split in [
        "G73 X20 Z-30 I2 K3\n$ D1 F0.1\nM02\n",
        "G73 X20\n$ Z-30 I2\n$K3 D1 F0.1\nM02\n",
        "G73 X20 Z-30\n(the pecks)\n\n$ I2 K3 D1 F0.1\nM02\n",
    ] {
        assert_eq!(findings(c, cycle), findings(c, split), "{split}");
        assert_eq!(findings(c, split), [], "{split}");
    }
    // No D on either line: one finding, on the first line.
    assert_eq!(
        findings(c, "G00 X50\nG73 X20\n$ Z-30 F0.1\nM02\n"),
        [(2, "OKUMA-OSP-P300-14".to_string())]
    );
    // An assignment on the second line makes the whole block unreadable, as on one line.
    assert_eq!(findings(c, "G73 X20\n$ Z=V1 F0.1\nM02\n"), []);
    // A mark with no block before it, one after the `%` line, and the `$NAME.MIN%` header
    // of a tape file do no harm.
    for start in ["$ G00 X1", "%\n$ G00 X1", "$SHAFT.MIN%\nO0100"] {
        assert_eq!(findings(c, &format!("{start}\nG96 S180\nM02\n")), []);
    }
    // A control without the mark keeps its lines apart.
    assert_eq!(generated("sinumerik-801t").continuation, None);
}

/// G31 to G35 while G96 is active, in the forms that a program can write.
#[test]
fn a_thread_in_constant_surface_speed_is_found() {
    for (control, rule) in [
        ("okuma-osp-p300", "OKUMA-OSP-P300-11"),
        ("okuma-osp-u100l", "OKUMA-OSP-U100L-12"),
        ("okuma-osp5000l-g", "OKUMA-OSP5000L-G-18"),
    ] {
        let found = |program: &str| {
            findings(control, program)
                .into_iter()
                .filter(|(_, r)| r == rule)
                .map(|(line, _)| line)
                .collect::<Vec<_>>()
        };
        for g in ["G31", "G32", "G33", "G34", "G35"] {
            let thread = format!("{g} X29 Z-30 F2");
            assert_eq!(found(&format!("G96 S180\n{thread}\n")), [2], "{control}");
            assert_eq!(found(&format!("G96 S180 {thread}\n")), [1], "{control}");
            for ok in [
                format!("G97 S600\n{thread}\n"),
                format!("G96 S180\nG97 S600\n{thread}\n"),
                format!("G96 S180\nG97 S600 {thread}\n"),
            ] {
                assert_eq!(found(&ok), [0usize; 0], "{control}\n{ok}");
            }
        }
    }
}

/// The limits that the specs keep on purpose: none of these is a finding.
#[test]
fn programs_that_must_stay_clean() {
    for (control, program) in [
        // Names with letters are not numbers: a LAP call with them is not read.
        ("okuma-osp-p300", "NLAP1 G85 NSHP D4 F0.3\n"),
        ("okuma-osp5000l-g", "NLAP1 G81\nG00 X20\nG80\nM02\n"),
        // The radius arc, the centre arc and the lead of G71 as the manuals write them.
        ("okuma-osp-p300", "G03 X40 Z-20 I0 K-5 F0.2\n"),
        ("okuma-osp-u100l", "G71 X28 Z-30 I1 H2.6 D1 F2\n"),
        // A zero shift G50 has axis words and no S.
        ("okuma-osp5000l-g", "G50 X100 Z50\n"),
        ("okuma-osp-u100l", "G50 X100 Z50 C0\n"),
        // These M codes may share a block; G71 only sets a return level.
        (
            "okuma-osp5020m",
            "M03 M15 M53\nG71 Z100 G81 X1 Y1 Z-5 R2 F100\nM02\n",
        ),
        // Compensation is off again, so the plane and the system may change.
        ("okuma-osp5020m", "G41 D1\nG40\nG18\nG92 X0\nM02\n"),
        // T0 and D0 are valid; a subroutine call has its repeat count.
        ("sinumerik-801t", "T0\nD0\nL871 P3\nM2\n"),
        ("sinumerik-801t", "G25 S100\nG26 S2000\nG4 F0.5\nM2\n"),
        // The data has no claim about these codes, so they are not judged.
        ("prototrak", "G90 G00 X1\nG91 X1\nT0\n"),
    ] {
        assert_eq!(findings(control, program), [], "{control}\n{program}");
    }
}
