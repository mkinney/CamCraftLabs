//! Example consumer (CamCraftLabs#663): checks CamCraft's posted goldens through the public API,
//! each post's goldens with its control's binding, and seeds one fault for each control.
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

/// The goldens of one control: directories, each with the start of the file names.
type Sources = &'static [(&'static str, &'static str)];

/// The FANUC goldens are at the top of the directory, beside one `synth_` file of every post.
const GOLDENS: [(&str, Sources); 4] = [
    (
        "tormach-pathpilot",
        &[
            ("tormach", ""),
            ("inch/tormach", ""),
            ("", "synth_tormach."),
        ],
    ),
    ("linuxcnc", &[("linuxcnc", ""), ("", "synth_linuxcnc.")]),
    (
        "haas-ngc-mill",
        &[
            ("haas", ""),
            ("inch/haas", ""),
            ("inverted", "haas_"),
            ("program_entry", "haas_"),
            ("", "synth_haas."),
        ],
    ),
    (
        "fanuc-0if-mc",
        &[
            ("", ""),
            ("fanuc", ""),
            ("inch/fanuc", ""),
            ("inverted", "fanuc_"),
            ("pattern_folder", "fanuc_"),
            ("program_entry", "fanuc_"),
            ("", "synth_fanuc."),
        ],
    ),
];

/// The programs of `control`, with their paths. A source with no program fails the test: the
/// goldens have moved, and the control would be checked on fewer programs than it seems.
fn programs(dir: &Path, control: &str) -> Vec<(String, String)> {
    let found = GOLDENS.iter().find(|(c, _)| *c == control);
    let (_, sources) = found.expect("control in GOLDENS");
    let mut out = Vec::new();
    for (sub, start) in *sources {
        let before = out.len();
        let d = dir.join(sub);
        for e in std::fs::read_dir(&d).expect("goldens directory") {
            let p = e.expect("goldens entry").path();
            let name = p.file_name().unwrap_or_default().to_string_lossy();
            let other_post = start.is_empty() && name.starts_with("synth_");
            if name.ends_with(".nc") && name.starts_with(start) && !other_post {
                let text = std::fs::read_to_string(&p).expect("read golden");
                out.push((p.display().to_string(), text));
            }
        }
        assert!(
            out.len() > before,
            "{control}: no goldens {start}*.nc in {}",
            d.display()
        );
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
    let mut all = Vec::new();
    for (control, _) in GOLDENS {
        let progs = programs(&dir, control);
        let e = errors(control, &progs);
        println!("{control}: {} programs, {} errors", progs.len(), e.len());
        all.extend(e.into_iter().map(|e| format!("{control}: {e}")));
    }
    assert!(all.is_empty(), "{}", all.join("\n"));
}

/// `text` without the words `letter` of the blocks that start with `code`; `None` if it has none.
fn without(text: &str, code: &str, letter: char) -> Option<String> {
    let mut dropped = false;
    let mut out = String::new();
    for l in text.lines() {
        if l.split(' ').next() == Some(code) {
            let keep: Vec<&str> = l.split(' ').filter(|w| !w.starts_with(letter)).collect();
            dropped |= keep.len() < l.split(' ').count();
            out.push_str(&keep.join(" "));
        } else {
            out.push_str(l);
        }
        out.push('\n');
    }
    dropped.then_some(out)
}

#[test]
fn a_seeded_fault_in_a_golden_is_found() {
    let Some(dir) = golden_dir() else { return };
    for (control, code, letter) in [
        ("tormach-pathpilot", "G73", 'Q'),
        ("linuxcnc", "G73", 'Q'),
        ("haas-ngc-mill", "G81", 'Z'),
        ("fanuc-0if-mc", "G83", 'Q'),
    ] {
        let progs = programs(&dir, control);
        let seeded = progs
            .iter()
            .find_map(|(name, text)| Some((name.clone(), without(text, code, letter)?)));
        let Some(faulty) = seeded else {
            panic!("{control}: no {code} with {letter} in the goldens");
        };
        let e = errors(control, &[faulty]);
        assert!(
            e.iter().any(|x| x.contains("cycle-words")),
            "{control}: {e:?}"
        );
    }
}
