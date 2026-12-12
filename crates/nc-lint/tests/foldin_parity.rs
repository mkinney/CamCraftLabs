//! Parity of the fold-in crate `camcraft-nclint` (CamCraftLabs#10) with this crate.
//! The JSON rule files of the fold-in crate are generated from
//! `rules/generated/*.toml`: this test fails when one is out of date
//! (`UPDATE_FOLDIN_RULES=1 cargo test -p nc-lint --test foldin_parity` rewrites
//! them), and it lints the same programs with both engines and compares the
//! findings.

use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn control_files() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(root().join("rules/generated"))
        .unwrap()
        .filter_map(|e| {
            let p = e.unwrap().path();
            (p.extension()? == "toml")
                .then(|| p.file_stem().unwrap().to_string_lossy().into_owned())
        })
        .collect();
    names.sort();
    names
}

fn json_of(control: &str) -> String {
    let text =
        std::fs::read_to_string(root().join(format!("rules/generated/{control}.toml"))).unwrap();
    let mut value: toml::Value = toml::from_str(&text).unwrap();
    if let Some(rules) = value.get_mut("rule").and_then(toml::Value::as_array_mut) {
        for rule in rules {
            if let Some(rule) = rule.as_table_mut() {
                rule.remove("from_facts");
            }
        }
    }
    let mut out = serde_json::to_string_pretty(&value).unwrap();
    out.push('\n');
    out
}

#[test]
fn json_rule_files_match_the_toml_rule_files() {
    let update = std::env::var_os("UPDATE_FOLDIN_RULES").is_some();
    let names = control_files();
    // A floor, not a count: each new set would change a count. The built-in list below
    // must name every file.
    assert!(names.len() >= 51, "{names:?}");
    for control in &names {
        let path = root().join(format!("crates/camcraft-nclint/rules/{control}.json"));
        let want = json_of(control);
        if update {
            std::fs::write(&path, &want).unwrap();
        }
        let have = std::fs::read_to_string(&path).unwrap_or_default();
        assert_eq!(have, want, "{control}.json is out of date");
    }
    let mut builtin: Vec<&str> = camcraft_nclint::RuleSet::builtin_controls().collect();
    builtin.sort_unstable();
    assert_eq!(
        builtin,
        names.iter().map(String::as_str).collect::<Vec<_>>()
    );
}

const PROGRAMS: [&str; 5] = [
    "G4 F1 G90\nG73 X1 Y1 Z-5 R1 F10\nG1 G73 X2\nT1 M6\nG1 G41 NORM X1 F10\nG1 G42 KONT F10\n\
     G18 G1 X5\nG110 X0 G90\nM5\n",
    "O12345\nG00 X10 Y0.\nG01 X5.\nF0.\nG02 X0. Y5.\nG83 X1. Y1. Z-5. R1. F10.\n\
     G28 Z0.\nG80\nG41 D1 G01 X1. F10.\nG18\nG40\nG02 X2. Y2. I1. J0.\nG40 X3.\nG01 X\n",
    "G00 X1 Y0. Z0.\nM3 M8 S100\nG00 G01 X2.\nG01 X3.\nG43 H0\nG41 X1.\n\
     G02 X4. Y0. R1. I1.\nG03 X4. Y0. R2.\nG81 X1. Y1. R1. F5.\nG80\nM06\n",
    "%\nO1\nG90 G54 G00 X0. Y0.\nG01 Z-1. F100.\nM30\n%\n",
    "G21\nG0 X10\nG1 X20 F200\nG2 X30 Y10 I5 J0\nM2\n",
];

#[test]
fn both_engines_give_the_same_findings() {
    let mut total = 0;
    for control in control_files() {
        let text = std::fs::read_to_string(root().join(format!("rules/generated/{control}.toml")))
            .unwrap();
        let old = nc_lint::RuleSet::from_toml(&text).unwrap();
        let new = camcraft_nclint::RuleSet::builtin(&control).unwrap();
        assert_eq!(old.rules.len(), new.rules.len(), "{control}");
        for program in PROGRAMS {
            let a: Vec<_> = nc_lint::lint(program, &old)
                .into_iter()
                .map(|f| (f.line, f.rule, f.message, f.doc, f.page, f.fact, f.block))
                .collect();
            let b: Vec<_> = camcraft_nclint::lint(program, &new)
                .into_iter()
                .map(|f| (f.line, f.rule, f.message, f.doc, f.page, f.fact, f.block))
                .collect();
            total += a.len();
            assert_eq!(a, b, "{control}\n{program}");
        }
    }
    assert!(
        total > 20,
        "the programs should trigger many rules: {total}"
    );
}

/// An arc with R and I/J/K fires BROTHER-TC-S2D-01 in both engines also when the block
/// has no endpoint word (a full circle), with G02 written or modal; the I/J/K of
/// another command do not (review of PR #463).
#[test]
fn brother_full_circle_with_r_fires_in_both_engines() {
    let cases: [(&str, &[usize]); 15] = [
        ("G02 I5 J0 R5\n", &[1]),
        ("G02 K5 R5\n", &[1]),
        ("G02 X10 Y0 I5 J0 R5\n", &[1]),
        ("G02 X10 Y0 I5 J0\nI-5 J0 R5\n", &[2]),
        ("G02 X10 Y0 I5 J0\nG91 G17 I-5 R5 M08\n", &[2]),
        ("G02 X10 Y0 I5 J0\nG09 I-5 J0 R5\n", &[2]),
        ("G02 X10 Y0 I5 J0\nG64 G43 H1 I-5 J0 R5\n", &[2]),
        ("G02 I5 J0\n", &[]),
        ("G02 X10 Y0 I5 J0\nI-5 J0\n", &[]),
        ("G02 X10 Y0 R5\nR5\n", &[]),
        ("G02 X10 Y0 R5\nG65 P9010 I1. R2.\n", &[]),
        ("G02 X10 Y0 R5\nG66 P9010 I1. R2.\n", &[]),
        ("G02 X10 Y0 R5\nG12 I5. D1 R2. F100.\n", &[]),
        ("G02 X10 Y0 R5\nG01 I5 R5\n", &[]),
        ("G02 X10 Y0 R5\nG80\nI5 R5\n", &[]),
    ];
    fires_on_lines("brother-tc-s2d", "BROTHER-TC-S2D-01", &cases);
}

/// CINCINNATI-A2100DI-09 fires in both engines on an arc block with no end point, with G2
/// or G3 written or modal; the words of another command are not an arc's (review of PR #463).
#[test]
fn cincinnati_modal_arc_without_endpoint_fires_in_both_engines() {
    let cases: [(&str, &[usize]); 26] = [
        ("G2 X1 Y1 I0.5 J0\nI-0.5 J0\n", &[2]),
        ("G3 X1 Y1 I0.5 J0\nI-0.5 J0\n", &[2]),
        ("G2 X1 Y1 I0.5 J0\nG2 I-0.5 J0\n", &[2]),
        ("G2 X1 Y1 P1\nP2\n", &[2]),
        ("G2 X1 Y1 P1\nG70 G90 G17 G60 K1 F10 M8\n", &[2]),
        ("G2 X1 Y1 P1\nA10\n", &[2]),
        // Written G2 with no arc word at all, as before the change.
        ("G2 P1\n", &[1]),
        ("G2 F10\n", &[1]),
        ("G2 A10\n", &[1]),
        ("G43 P1 Q0 G1 X1\nG2 P1\n", &[2]),
        ("G43 P1 Q0 G1 X1\nG40\nG2 X1 Y1 P1\nP1\n", &[4]),
        // Good programs: an end point, no arc, or no arc word.
        ("G2 X1 Y1 I0.5 J0\nX0 I-0.5 J0\n", &[]),
        ("G2 X1 Y1 I0.5 J0\nW1 I-0.5 J0\n", &[]),
        ("G2 X1 Y1 I0.5 J0\nU1 V0 P1\n", &[]),
        ("G2 X1 Y1 I0.5 J0\nF10 M8\nM9\nG90\nN5\n", &[]),
        ("G2 X1 Y1 I0.5 J0\nG1 I0.5\nI0.5\n", &[]),
        // The words belong to another command.
        ("G2 X1 Y1 I0.5 J0\nG61.3 I1 J1 K90 P50\n", &[]),
        ("G2 X1 Y1 I0.5 J0\nG151 I1 J1 P2\n", &[]),
        ("G2 X1 Y1 I0.5 J0\nG5.1 I2 J5\n", &[]),
        ("G2 X1 Y1 I0.5 J0\nG26.1 I1 J1 K1 P50\n", &[]),
        ("G2 X1 Y1 I0.5 J0\nG28 P2\n", &[]),
        ("G2 X1 Y1 I0.5 J0\nG12 A0\n", &[]),
        ("G2 X1 Y1 I0.5 J0\nG52 A5\n", &[]),
        ("G2 X1 Y1 I0.5 J0\nG4 F1\n", &[]),
        ("G2 X1 Y1 I0.5 J0\n(CLS,\"HOLE\",1,I1 J1 P1)\n", &[]),
        ("G2 X1 Y1 I0.5 J0\nG43 P1 Q0\nP0.8 Q0.6\n", &[]),
    ];
    fires_on_lines("cincinnati-a2100di", "CINCINNATI-A2100DI-09", &cases);
}

/// A G code that only sets a mode (acceleration G45/G46, guide pp.79-83; corner override,
/// units, ...) and takes none of the arc's words does not hide a modal arc with no end
/// point (review of PR #463).
#[test]
fn a_mode_code_does_not_hide_a_modal_arc() {
    for mode in [
        "G45", "G45.01", "G45.02", "G45.03", "G45.1", "G45.2", "G46", "G44", "G44.1", "G50", "G60",
        "G61", "G61.1", "G61.2", "G62", "G63", "G9", "G93", "G94", "G95", "G97", "G97.1",
    ] {
        let (cw, ccw, radius, good, alone) = (
            format!("G2 X1 Y1 I0.5 J0\n{mode} I-0.5 J0\n"),
            format!("G3 X1 Y1 I0.5 J0\n{mode} I-0.5 J0\n"),
            format!("G2 X1 Y1 P1\n{mode} P2\n"),
            format!("G2 X1 Y1 I0.5 J0\n{mode} X0 I-0.5 J0\n"),
            format!("G2 X1 Y1 I0.5 J0\n{mode} F10\n"),
        );
        let cases: [(&str, &[usize]); 5] = [
            (&cw, &[2]),
            (&ccw, &[2]),
            (&radius, &[2]),
            (&good, &[]),
            (&alone, &[]),
        ];
        fires_on_lines("cincinnati-a2100di", "CINCINNATI-A2100DI-09", &cases);
    }
    for mode in ["G50", "G67", "G69"] {
        let bad = format!("G02 X10 Y0 I5 J0\n{mode} I-5 J0 R5\n");
        let good = format!("G02 X10 Y0 I5 J0\n{mode} I-5 J0\n");
        let cases: [(&str, &[usize]); 2] = [(&bad, &[2]), (&good, &[])];
        fires_on_lines("brother-tc-s2d", "BROTHER-TC-S2D-01", &cases);
    }
}

/// A SmoothX hole pattern followed in its block by another group 00 code does not run
/// (pp. 247, 249), so its hole count is not required; written last, it is (review of
/// PR #522).
#[test]
fn smoothx_cancelled_hole_pattern_needs_no_count_in_both_engines() {
    let g35: [(&str, &[usize]); 4] = [
        ("G35 G04 P1\n", &[]),
        ("G04 P1 G35\n", &[1]),
        ("G35 X0. Y0. I50. J0. K6\nG04 P1 G35\n", &[2]),
        ("G35 G37.1 X0. Y0. I10. P5 J10. K3\n", &[]),
    ];
    fires_on_lines("mazak-smoothx", "MAZAK-SMOOTHX-04", &g35);
    for rule in ["MAZAK-SMOOTHX-05", "MAZAK-SMOOTHX-06"] {
        let g37: [(&str, &[usize]); 3] = [
            ("G37.1 G04 P1\n", &[]),
            ("G04 X1. G37.1\n", &[1]),
            ("G37.1 G35 X0. Y0. I50. J0. K6\n", &[]),
        ];
        fires_on_lines("mazak-smoothx", rule, &g37);
    }
}

/// Lints each program with both engines; `rule` must fire on exactly these lines.
fn fires_on_lines(control: &str, rule: &str, cases: &[(&str, &[usize])]) {
    let path = root().join(format!("rules/generated/{control}.toml"));
    let old = nc_lint::RuleSet::from_toml(&std::fs::read_to_string(path).unwrap()).unwrap();
    let new = camcraft_nclint::RuleSet::builtin(control).unwrap();
    for &(program, want) in cases {
        let a: Vec<usize> = nc_lint::lint(program, &old)
            .iter()
            .filter(|f| f.rule == rule)
            .map(|f| f.line)
            .collect();
        let b: Vec<usize> = camcraft_nclint::lint(program, &new)
            .iter()
            .filter(|f| f.rule == rule)
            .map(|f| f.line)
            .collect();
        assert_eq!(a, want, "nc-lint: {program}");
        assert_eq!(b, want, "camcraft-nclint: {program}");
    }
}
