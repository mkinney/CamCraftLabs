//! The multi-axis catalog cases of CamCraft, run through the gouge and
//! collision check with their own part meshes (CamCraftLabs#23, #95). Needs
//! the CamCraft files, read from the directory in `CAMCRAFT_CHECKOUT` (an
//! absolute path, or one relative to the working directory; a read-only copy
//! made with `git show upstream/main:<path>`, or a sparse checkout of
//! NeoTech/Camcraft), and returns at once when it is not set, so CI without
//! a checkout skips it. The lane
//! `.github/workflows/clcheck-multiaxis-lane.yml` runs these against CamCraft
//! `main` every night and on pull requests that touch the check.
//! Provenance: our own test of our own check against CamCraft's own catalog
//! cases.

use std::path::{Path, PathBuf};

use cl_check::multiaxis::catalog;

fn load() -> Option<(catalog::Catalog, catalog::Triage)> {
    let root = PathBuf::from(std::env::var_os("CAMCRAFT_CHECKOUT")?);
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pilot/clcheck/multiaxis");
    let cat =
        catalog::Catalog::parse(&std::fs::read_to_string(dir.join("catalog.toml")).ok()?).ok()?;
    let tri =
        catalog::Triage::parse(&std::fs::read_to_string(dir.join("triage.toml")).ok()?).ok()?;
    Some((cat, tri))
}

#[test]
fn the_catalog_cases_run_with_zero_untriaged_findings() {
    let Some((cat, tri)) = load() else { return };
    let root = PathBuf::from(std::env::var_os("CAMCRAFT_CHECKOUT").unwrap());
    let mut bad = Vec::new();
    for c in &cat.cases {
        let out = match catalog::run(&root, c) {
            Ok(out) => out,
            Err(e) => {
                bad.push(format!("{}: {e}", c.name));
                continue;
            }
        };
        eprintln!(
            "{}: {} moves, {} poses, {:.2} s, {} findings, coarsened {:?}",
            c.name,
            out.stats.moves,
            out.stats.poses,
            out.stats.seconds,
            out.findings.len(),
            out.stats.coarsened
        );
        assert!(
            out.stats.poses <= c.tolerance.budget,
            "{}: {} poses are over the budget {}",
            c.name,
            out.stats.poses,
            c.tolerance.budget
        );
        let (untriaged, stale) = tri.split(&c.name, &out.findings);
        for f in untriaged {
            bad.push(format!(
                "{}: untriaged {:?} on {} at line {} ({}), obstacle {}, piece {}, depth {:.3}, tip ({:.2}, {:.2}, {:.2}), axis ({:.2}, {:.2}, {:.2}), {} samples",
                c.name,
                f.kind,
                f.op,
                f.line,
                if f.rapid { "rapid" } else { "feed" },
                f.obstacle,
                f.piece,
                f.depth,
                f.tip[0],
                f.tip[1],
                f.tip[2],
                f.axis[0],
                f.axis[1],
                f.axis[2],
                f.samples,
            ));
        }
        for e in stale {
            bad.push(format!(
                "{}: stale triage entry ({} on {}): {}",
                c.name, e.kind, e.piece, e.reason
            ));
        }
    }
    assert!(
        bad.is_empty(),
        "{} problem(s):\n{}",
        bad.len(),
        bad.join("\n")
    );
}
