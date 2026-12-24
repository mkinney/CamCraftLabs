use std::path::Path;

use super::*;

const MIN: &str = r#"
name = "t"
nc = "t.nc"
profile = [[0.0, 0.0], [5.0, 0.0], [5.0, 10.0], [0.0, 10.0]]

[[tool]]
name = "od"
shape = "round"
nose_radius = 0.4
centre = [1.0, 1.0]

[[op]]
name = "Turn"
tool = "od"
"#;

#[test]
fn the_committed_stub_case_parses_and_is_clean() {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pilot/clcheck/lathe/stub.toml");
    let (c, out) = run_file(&p, None).unwrap();
    assert_eq!(out.refused, None);
    assert_eq!(c.name, "stub");
    assert_eq!(c.tool.len(), 3);
    assert_eq!(out.findings, vec![], "{:?}", out.findings);
    assert!(out.stats.ops == 3 && out.stats.samples > 500);
}

#[test]
fn a_minimal_case_parses_with_defaults() {
    let c = Case::parse(MIN).unwrap();
    assert!(c.diameter);
    assert_eq!(c.op[0].tolerance, 0.05);
    assert_eq!(c.tolerance.step, 0.05);
}

#[test]
fn unknown_fields_and_bad_shapes_are_refused() {
    assert!(Case::parse(&MIN.replace("name = \"t\"", "name = \"t\"\nextra = 1")).is_err());
    assert!(Case::parse(&MIN.replace("shape = \"round\"", "shape = \"square\"")).is_err());
    assert!(
        Case::parse(&MIN.replace("nose_radius = 0.4", "nose_radius = 0.4\nbogus = 1")).is_err()
    );
    assert!(Case::parse("name = 3").is_err());
}

#[test]
fn the_profile_is_one_of_inline_or_obj() {
    let both = MIN.replace("nc = \"t.nc\"", "nc = \"t.nc\"\npart_obj = \"p.obj\"");
    let c = Case::parse(&both).unwrap();
    assert!(
        profile(&c, Path::new("."), None)
            .unwrap_err()
            .contains("exactly one")
    );
    let none = MIN.replace(
        "profile = [[0.0, 0.0], [5.0, 0.0], [5.0, 10.0], [0.0, 10.0]]",
        "",
    );
    let c = Case::parse(&none).unwrap();
    assert!(profile(&c, Path::new("."), None).is_err());
}

#[test]
fn a_camcraft_path_needs_the_checkout_and_a_missing_file_is_an_error() {
    let e = resolve(Path::new("."), None, "camcraft:a/b.nc").unwrap_err();
    assert!(e.contains("--camcraft"), "{e}");
    let p = resolve(Path::new("d"), Some(Path::new("/c")), "camcraft:a/b.nc").unwrap();
    assert_eq!(p, Path::new("/c/a/b.nc"));
    let p = resolve(Path::new("d"), Some(Path::new("/c")), "b.nc").unwrap();
    assert_eq!(p, Path::new("d/b.nc"));
    let e = run_file(Path::new("/nonexistent/case.toml"), None).unwrap_err();
    assert!(e.contains("/nonexistent/case.toml"), "{e}");
}

#[test]
fn run_with_reads_the_program_text_given() {
    let c = Case::parse(MIN).unwrap();
    let t =
        "(OPERATION: Turn - TURNING - G54)\nG00 X14. Z1.\nG01 X10. Z1. F0.1\nG01 X10. Z9. F0.1\n";
    let out = run_with(&c, Path::new("."), None, t).unwrap();
    assert_eq!(out.stats.ops, 1);
    let e = run_with(&c, Path::new("."), None, "G02 X1. Z1. R1.\n").unwrap_err();
    assert!(e.contains("arc"), "{e}");
}
