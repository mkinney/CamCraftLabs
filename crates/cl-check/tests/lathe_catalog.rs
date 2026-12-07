//! The lathe check on CamCraft's turning catalog cases (CamCraftLabs#22).
//! The files are read from the CamCraft checkout in `CAMCRAFT_CHECKOUT` (a
//! scratch export of `git show upstream/main:<path>`, never a checkout whose
//! HEAD moves); the tests return at once when it is not set, as CI has none.
//! The case data is committed in `pilot/clcheck/lathe/catalog/`.

use std::path::{Path, PathBuf};

use cl_check::lathe::case::{Case, run_with};
use cl_check::lathe::check::{Kind, Output};

fn checkout() -> Option<PathBuf> {
    std::env::var_os("CAMCRAFT_CHECKOUT").map(PathBuf::from)
}

fn case_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pilot/clcheck/lathe/catalog")
}

struct Loaded {
    case: Case,
    nc: String,
    camcraft: PathBuf,
}

fn load(name: &str) -> Option<Loaded> {
    let camcraft = checkout()?;
    let text = std::fs::read_to_string(case_dir().join(format!("{name}.toml"))).unwrap();
    let case = Case::parse(&text).unwrap();
    let rel = case.nc.strip_prefix("camcraft:").unwrap();
    let nc = std::fs::read_to_string(camcraft.join(rel)).unwrap();
    Some(Loaded { case, nc, camcraft })
}

impl Loaded {
    fn run(&self, nc: &str) -> Output {
        run_with(&self.case, &case_dir(), Some(&self.camcraft), nc).unwrap()
    }

    /// The 1-based line of the one block that is `block` (trimmed).
    fn line_of(&self, block: &str) -> usize {
        let hits: Vec<usize> = self
            .nc
            .lines()
            .enumerate()
            .filter(|(_, l)| l.trim() == block)
            .map(|(i, _)| i + 1)
            .collect();
        assert_eq!(hits.len(), 1, "{block:?} must be on one line: {hits:?}");
        hits[0]
    }

    /// The program with the block `old` changed to `new`; the line it is on.
    fn seed(&self, old: &str, new: &str) -> (String, usize) {
        let line = self.line_of(old);
        let text = self
            .nc
            .lines()
            .enumerate()
            .map(|(i, l)| if i + 1 == line { new } else { l })
            .collect::<Vec<_>>()
            .join("\n")
            + "\n";
        (text, line)
    }

    fn caught(&self, old: &str, new: &str, kind: Kind) {
        self.caught_within(old, new, kind, 0);
    }

    /// A leftover is reported at the feed move that comes nearest to the
    /// point, which can be the move after the edited one when the edit moves
    /// the shared end point; `after` lines are allowed for that.
    fn caught_within(&self, old: &str, new: &str, kind: Kind, after: usize) {
        let (text, line) = self.seed(old, new);
        let o = self.run(&text);
        assert!(
            o.findings
                .iter()
                .any(|f| f.kind == kind && (line..=line + after).contains(&f.line)),
            "{old:?} -> {new:?}: wanted {kind:?} at line {line}, got {:?}",
            o.findings
        );
    }
}

const ALL: [&str; 5] = [
    "bushing",
    "contour-finishes",
    "taper-finish",
    "groove-part-off",
    "cone-thread",
];

#[test]
fn every_catalog_case_has_zero_findings() {
    for name in ALL {
        let Some(l) = load(name) else { return };
        let o = l.run(&l.nc);
        assert_eq!(o.findings, vec![], "{name}: {:?}", o.findings);
        assert!(
            o.stats.ops >= 1 && o.stats.samples > 100,
            "{name}: {:?}",
            o.stats
        );
        // The clean run must stay clean for a reason: the path is on the profile.
        assert!(o.stats.min_margin > -0.05, "{name}: {}", o.stats.min_margin);
    }
}

#[test]
fn the_thread_operation_is_reported_as_not_checked() {
    let Some(l) = load("cone-thread") else { return };
    let o = l.run(&l.nc);
    assert!(
        o.notes
            .iter()
            .any(|n| n.contains("Thread") && n.contains("not checked")),
        "{:?}",
        o.notes
    );
}

#[test]
fn bushing_faults_are_caught_at_their_line() {
    let Some(l) = load("bushing") else { return };
    let bore = "G01 X11.996 Z57.6 F0.03";
    l.caught(bore, "G01 X12.5 Z57.6 F0.03", Kind::Gouge);
    l.caught(bore, "G01 X11.4 Z57.6 F0.03", Kind::Leftover);
    let form = "G01 X16.046 Z30. F0.0133";
    l.caught(form, "G01 X15.5 Z30. F0.0133", Kind::Gouge);
    l.caught(form, "G01 X16.6 Z30. F0.0133", Kind::Leftover);
}

#[test]
fn contour_and_taper_faults_are_caught_at_their_line() {
    let Some(l) = load("contour-finishes") else {
        return;
    };
    l.caught("G01 X18. Z34.4 F0.08", "G01 X17. Z34.4 F0.08", Kind::Gouge);
    let Some(l) = load("taper-finish") else {
        return;
    };
    l.caught(
        "G01 X16.054 Z58.4 F0.08",
        "G01 X15.4 Z58.4 F0.08",
        Kind::Gouge,
    );
    l.caught(
        "G01 X18.054 Z28.4 F0.08",
        "G01 X19. Z28.4 F0.08",
        Kind::Leftover,
    );
}

#[test]
fn groove_part_off_faults_are_caught_at_their_line() {
    let Some(l) = load("groove-part-off") else {
        return;
    };
    l.caught("G01 X22. Z38. F0.02", "G01 X21. Z38. F0.02", Kind::Gouge);
    l.caught("G01 X22. Z35. F0.02", "G01 X23. Z35. F0.02", Kind::Leftover);
    // The second blade position moved up 0.5: a strip of the floor is not cut.
    l.caught(
        "G01 X22. Z38. F0.02",
        "G01 X22. Z37.5 F0.02",
        Kind::Leftover,
    );
    // The part-off blade 0.5 too high cuts into the part's floor.
    l.caught("G01 X0. Z12. F0.02", "G01 X0. Z12.5 F0.02", Kind::Gouge);
}

#[test]
fn cone_thread_faults_are_caught_at_their_line() {
    let Some(l) = load("cone-thread") else { return };
    l.caught("G01 X-1.6 Z78. F0.06", "G01 X-1.6 Z77. F0.06", Kind::Gouge);
    // The finishing pass ends its shoulder run 0.5 mm short of the cone.
    l.caught_within(
        "G01 X19.812 Z20. F0.04",
        "G01 X21. Z20. F0.04",
        Kind::Leftover,
        1,
    );
    l.caught("G01 X8. Z60. F0.02", "G01 X7. Z60. F0.02", Kind::Gouge);
}
