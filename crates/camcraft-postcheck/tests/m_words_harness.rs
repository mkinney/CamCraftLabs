//! The programs that the rs274 lane runs for M codes in a block: the checker finds each fault on its
//! own line and nothing else. Our own programs in `harness/postcheck-rs274/m-words`; skips when the
//! directory is absent (CamCraftLabs#663).

use std::path::PathBuf;

use camcraft_postcheck::{Binding, check};

/// The lines with a finding on LinuxCNC.
fn lines(name: &str) -> Option<Vec<usize>> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../harness/postcheck-rs274/m-words")
        .join(name);
    let text = std::fs::read_to_string(dir).ok()?;
    let binding = Binding::builtin("linuxcnc").expect("binding");
    let r = check(&text, &binding, None).expect("check");
    assert_eq!(r.skipped_total, 0, "{name}: {:?}", r.skipped);
    Some(r.findings.iter().map(|f| f.line).collect())
}

#[test]
fn each_fault_is_found_and_the_clean_programs_pass() {
    let Some(faults) = lines("faults.ngc") else {
        eprintln!("skipped: no harness programs");
        return;
    };
    assert_eq!(faults, (8..=20).collect::<Vec<usize>>());
    for name in ["clean.ngc", "mist-and-flood.ngc"] {
        assert_eq!(lines(name), Some(Vec::new()), "{name}");
    }
}
