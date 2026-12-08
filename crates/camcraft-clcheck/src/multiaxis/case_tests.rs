use std::path::Path;

use super::*;

fn sample() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("cases/case.toml")
}

#[test]
fn the_sample_case_file_runs_clean() {
    let (case, out) = run_file(&sample()).expect("run");
    assert_eq!(case.name, "wall-run");
    assert!(out.findings.is_empty(), "{:?}", out.findings);
    assert!(out.stats.poses > 0 && out.stats.coarsened.is_none());
}

#[test]
fn unknown_keys_and_missing_files_are_errors_with_the_name() {
    let t = std::fs::read_to_string(sample()).expect("case");
    let e = Case::parse(&t.replace("gouge = 0.01", "gouge = 0.01\ngoug = 1"))
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default();
    assert!(e.contains("goug"), "{e}");
    assert!(Case::parse("name = 'x'").is_err());
    let e = run_file(Path::new("/nonexistent/case.toml"))
        .expect_err("missing")
        .to_string();
    assert!(e.contains("case.toml"), "{e}");
}

#[test]
fn solids_say_what_is_missing_or_unknown() {
    let dir = Path::new(".");
    let s = |shape: &str| Solid {
        name: "s".into(),
        shape: shape.into(),
        min: None,
        max: None,
        base: None,
        radius: None,
        height: None,
        file: None,
    };
    assert!(
        s("box")
            .build(dir)
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default()
            .contains("needs min")
    );
    assert!(
        s("cylinder_z")
            .build(dir)
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default()
            .contains("needs base")
    );
    assert!(
        s("obj")
            .build(dir)
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default()
            .contains("needs file")
    );
    assert!(
        s("torus")
            .build(dir)
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default()
            .contains("unknown shape")
    );
    let ok = Solid {
        min: Some([0.0; 3]),
        max: Some([1.0; 3]),
        ..s("box")
    };
    assert!(ok.build(dir).is_ok());
    let cyl = Solid {
        base: Some([0.0; 3]),
        radius: Some(2.0),
        height: Some(3.0),
        ..s("cylinder_z")
    };
    assert!(cyl.build(dir).is_ok());
}

#[test]
fn defaults_are_the_documented_tolerances() {
    let t = Tol::default();
    assert_eq!(
        (t.gouge, t.clearance, t.chord, t.max_step),
        (0.01, 0.1, 0.01, 1.0)
    );
    assert_eq!(t.budget, 2_000_000);
}
