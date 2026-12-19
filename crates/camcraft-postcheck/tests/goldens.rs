//! Example consumer (CamCraftLabs#663): checks CamCraft's posted goldens through the public API,
//! each post's goldens with its control's binding, and seeds one fault into a PathPilot golden.
//!
//! The goldens are at `crates/app/tests/golden/nc` of a CamCraft checkout, which is
//! `../app/tests/golden/nc` once this crate is in CamCraft's `crates/`. Outside CamCraft (the
//! Labs workspace) the directory is absent and each test returns early, unless
//! CAMCRAFT_REQUIRE_GOLDENS is set, which makes absence a failure (as for camcraft-nclint), or
//! CAMCRAFT_GOLDENS names the goldens directory of a CamCraft checkout.

use std::path::{Path, PathBuf};

use camcraft_postcheck::{Binding, Severity, check};

fn golden_dir() -> Option<PathBuf> {
    // CAMCRAFT_GOLDENS points at the goldens of a CamCraft checkout elsewhere (a Labs run).
    let dir = std::env::var_os("CAMCRAFT_GOLDENS").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../app/tests/golden/nc"),
        PathBuf::from,
    );
    if dir.is_dir() {
        return Some(dir);
    }
    assert!(
        std::env::var_os("CAMCRAFT_REQUIRE_GOLDENS").is_none(),
        "CAMCRAFT_REQUIRE_GOLDENS is set but {} does not exist",
        dir.display()
    );
    eprintln!("no CamCraft goldens next to this crate; skipped");
    None
}

/// The `.nc` files of `sub` (a directory of the goldens) and the named single files.
fn programs(dir: &Path, sub: &str, singles: &[&str]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let d = dir.join(sub);
    if let Ok(entries) = std::fs::read_dir(&d) {
        for e in entries.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "nc") {
                let text = std::fs::read_to_string(&p).expect("read golden");
                out.push((p.display().to_string(), text));
            }
        }
    }
    for s in singles {
        let p = dir.join(s);
        if let Ok(text) = std::fs::read_to_string(&p) {
            out.push((p.display().to_string(), text));
        }
    }
    out.sort();
    out
}

fn errors(control: &str, progs: &[(String, String)]) -> Vec<String> {
    let b = Binding::builtin(control).expect("binding");
    let mut out = Vec::new();
    for (name, text) in progs {
        let r = check(text, &b, None).expect("check");
        for f in r.findings.iter().filter(|f| f.severity == Severity::Error) {
            out.push(format!(
                "{name}:{} {} - {} ({})",
                f.line, f.check, f.message, f.cite
            ));
        }
    }
    out
}

#[test]
fn goldens_of_each_post_have_no_errors() {
    let Some(dir) = golden_dir() else { return };
    for (control, sub, singles) in [
        ("tormach-pathpilot", "tormach", &["synth_tormach.nc"][..]),
        ("tormach-pathpilot", "inch/tormach", &[][..]),
        ("linuxcnc", "linuxcnc", &["synth_linuxcnc.nc"][..]),
        ("haas-ngc-mill", "haas", &["synth_haas.nc"][..]),
        ("fanuc-0if-mc", "fanuc", &["synth_fanuc.nc"][..]),
    ] {
        let progs = programs(&dir, sub, singles);
        assert!(!progs.is_empty(), "{control}: no goldens in {sub}");
        let e = errors(control, &progs);
        assert!(e.is_empty(), "{control}:\n{}", e.join("\n"));
    }
}

#[test]
fn a_seeded_fault_in_a_golden_is_found() {
    let Some(dir) = golden_dir() else { return };
    let progs = programs(&dir, "tormach", &[]);
    let Some((name, text)) = progs.iter().find(|(_, t)| t.contains("G73 ")) else {
        panic!("no G73 in the tormach goldens");
    };
    let faulty: String = text
        .lines()
        .map(|l| {
            if l.starts_with("G73 ") {
                l.split(' ')
                    .filter(|w| !w.starts_with('Q'))
                    .collect::<Vec<_>>()
                    .join(" ")
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let e = errors("tormach-pathpilot", &[(name.clone(), faulty)]);
    assert!(e.iter().any(|x| x.contains("cycle-words")), "{e:?}");
}
