//! The multi-axis catalog cases of CamCraft, run through the gouge and
//! collision check with their own part meshes (CamCraftLabs#23, #95). Needs
//! the CamCraft files, read from the directory in `CAMCRAFT_CHECKOUT` (an
//! absolute path, or one relative to the working directory; a read-only copy
//! made with `git show upstream/main:<path>`, or a sparse checkout of
//! NeoTech/Camcraft), and returns at once when it is not set, so CI without
//! a checkout skips it. With the checkout set, a missing or bad catalog or
//! triage file fails the tests instead of skipping them. The lane
//! `.github/workflows/clcheck-multiaxis-lane.yml` runs these against CamCraft
//! `main` every night and on pull requests that touch the check.
//! Provenance: our own test of our own check against CamCraft's own catalog
//! cases.

use std::path::{Path, PathBuf};

use cl_check::multiaxis::{catalog, kin::Kinematics, program};
use cl_check::{MoveKind, cl};

fn load() -> Option<(PathBuf, catalog::Catalog, catalog::Triage)> {
    let root = PathBuf::from(std::env::var_os("CAMCRAFT_CHECKOUT")?);
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pilot/clcheck/multiaxis");
    let read = |name: &str| {
        let path = dir.join(name);
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
    };
    let cat = catalog::Catalog::parse(&read("catalog.toml")).expect("parse catalog.toml");
    let tri = catalog::Triage::parse(&read("triage.toml")).expect("parse triage.toml");
    Some((root, cat, tri))
}

#[test]
fn the_catalog_cases_run_with_zero_untriaged_findings() {
    let Some((root, cat, tri)) = load() else {
        return;
    };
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

/// The wrapped case is a posted table-table program: the work turns about
/// the A axis and the program words are machine positions. Its project cache
/// holds the CL moves the post was made from, in the part frame. Matching
/// every CL feed move against the posted program with `rtcp = false`, and
/// failing to match it with `rtcp = true`, proves the sign and the frame.
#[test]
fn the_table_table_sign_is_proved_against_the_posted_program() {
    let Some((root, cat, _tri)) = load() else {
        return;
    };
    let c = cat
        .cases
        .iter()
        .find(|c| c.name.ends_with("wrapped"))
        .expect("wrapped case");
    let read = |rel: &str| std::fs::read_to_string(root.join(rel)).expect(rel);
    let mch = read(&c.machine);
    let nc = read(&c.nc);
    let proj = read(&c.camproj);
    let kin = Kinematics::from_mch_with_rtcp(&mch, c.rtcp).expect("kin");
    assert!(!kin.rtcp, "the wrapped case states the machine frame");
    let w = program::read(&nc, &kin).expect("read");
    let ops = ["Wrap rough", "Wrap finish", "Groove rings"];
    let names: Vec<String> = ops.iter().map(|s| s.to_string()).collect();
    let cl = cl::read(&proj, &names).expect("CL moves");
    // Feed moves that turn the axis while they cut are `Simultaneous` (#129).
    let feeds: Vec<&cl_check::Move> = cl
        .iter()
        .filter(|m| matches!(m.kind, MoveKind::Feed | MoveKind::Simultaneous))
        .collect();
    assert!(feeds.len() >= 300, "only {} CL feed moves", feeds.len());
    for (i, op) in ops.iter().enumerate() {
        let n = feeds.iter().filter(|m| m.op == i).count();
        assert!(n >= 100, "operation {op}: {n} CL feed moves");
    }

    let by_op: Vec<Vec<&program::Waypoint>> = ops
        .iter()
        .map(|op| w.iter().filter(|m| m.op == *op && !m.rapid).collect())
        .collect();
    let (matched, max_a, misses) = match_cl(&kin, &by_op, &feeds);
    assert!(
        misses.is_empty(),
        "{} CL feed moves do not match the posted program: {}",
        misses.len(),
        misses
            .iter()
            .take(5)
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("; ")
    );
    assert!(matched >= 300, "only {matched} matched");
    assert!(max_a > 30.0, "largest matched |A| is {max_a}");

    // The same waypoints with tool centre point control assumed: the program
    // words are taken as part-frame tip positions and no longer match the CL.
    let tcp = Kinematics::from_mch_with_rtcp(&mch, Some(true)).expect("kin tcp");
    let (matched_tcp, _, misses_tcp) = match_cl(&tcp, &by_op, &feeds);
    assert!(
        matched_tcp * 2 < matched,
        "rtcp = true matched {matched_tcp} of {matched}"
    );
    assert!(!misses_tcp.is_empty(), "rtcp = true matched every CL move");
}

/// Matches every CL feed move, in order, against the posted feed waypoints of
/// the same operation, in order. A match is the kinematic pose of the NC
/// waypoint within 0.005 mm of the CL point and within 0.001 of the CL axis
/// (about 0.06 degrees). Returns the number matched, the largest |A| seen and
/// short descriptions of the CL moves that found no later NC waypoint.
fn match_cl(
    kin: &Kinematics,
    by_op: &[Vec<&program::Waypoint>],
    feeds: &[&cl_check::Move],
) -> (usize, f64, Vec<String>) {
    let mut next = vec![0usize; by_op.len()];
    let mut matched = 0;
    let mut max_a: f64 = 0.0;
    let mut misses = Vec::new();
    for m in feeds {
        let mut hit = false;
        while next[m.op] < by_op[m.op].len() {
            let n = by_op[m.op][next[m.op]];
            next[m.op] += 1;
            let p = kin.pose(n.to.xyz, &n.to.angles);
            let tip = (0..3)
                .map(|k| (p.tip[k] - m.to[k]).abs())
                .fold(0.0, f64::max);
            let axis = (0..3)
                .map(|k| (p.axis[k] - m.axis[k]).abs())
                .fold(0.0, f64::max);
            if tip <= 0.005 && axis <= 0.001 {
                hit = true;
                matched += 1;
                max_a = max_a.max(n.to.angles.iter().map(|a| a.abs()).fold(0.0, f64::max));
                break;
            }
        }
        if !hit {
            misses.push(format!(
                "op {} move {}: CL to ({:.3}, {:.3}, {:.3})",
                m.op, m.line, m.to[0], m.to[1], m.to[2]
            ));
        }
    }
    (matched, max_a, misses)
}
