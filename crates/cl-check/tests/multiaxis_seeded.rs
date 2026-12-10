//! The three seeded faults of CamCraftLabs#23 and #95 seeded into the
//! five-axis case of the CamCraft catalog: a tilted gouge, a holder touch
//! and a fixture touch, each caught at the NC line that holds it, and a
//! spindle-body touch that pins the project's spindle in the catalog run
//! (CamCraftLabs#95 item 4). The clean
//! catalog program runs with the same case and a coarser gouge threshold and
//! has no finding, so each finding below comes from the seed.
//! Provenance: our own test of our own check against CamCraft's own catalog.

use std::path::PathBuf;

use cl_check::multiaxis::{
    case::Solid,
    catalog::{Case, Catalog},
    check::Kind,
};

/// The catalog's own shallow grazes reach 0.074 mm; 0.5 mm is far above them
/// and far below every seeded fault, so a clean run at this threshold has no
/// finding and a seeded fault stands out.
const CLEAN_GOUGE: f64 = 0.5;

/// The five-axis case, or none when `CAMCRAFT_CHECKOUT` is not set (CI without
/// a checkout skips). With the checkout set, a missing or bad catalog file
/// fails the test: it must not pass by checking nothing.
fn five_axis() -> Option<(PathBuf, Case)> {
    let root = PathBuf::from(std::env::var_os("CAMCRAFT_CHECKOUT")?);
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../pilot/clcheck/multiaxis");
    let text = std::fs::read_to_string(dir.join("catalog.toml")).expect("read catalog.toml");
    let cat = Catalog::parse(&text).expect("parse catalog.toml");
    let mut c = cat
        .cases
        .into_iter()
        .find(|c| c.name.ends_with("five-axis"))
        .expect("the five-axis case in catalog.toml");
    c.tolerance.gouge = CLEAN_GOUGE;
    Some((root, c))
}

fn append_seed(nc: &str, seed: &str) -> String {
    let seeded = format!("M30\nG90\nG43.4 H01\n{seed}M30\n%");
    assert_eq!(nc.matches("M30\n%").count(), 1, "one program end");
    nc.replacen("M30\n%", &seeded, 1)
}

fn line_of(nc: &str, prefix: &str) -> usize {
    nc.lines()
        .position(|l| l.starts_with(prefix))
        .map(|i| i + 1)
        .unwrap_or_else(|| panic!("no line starts with {prefix:?}"))
}

#[test]
fn the_clean_catalog_case_has_no_finding_at_the_seeded_threshold() {
    let Some((root, c)) = five_axis() else { return };
    let nc = std::fs::read_to_string(root.join(&c.nc)).expect("nc");
    let out = cl_check::multiaxis::catalog::run_with(&root, &c, &nc).expect("run");
    assert!(out.findings.is_empty(), "{:?}", out.findings);
}

#[test]
fn a_seeded_tilted_gouge_is_caught_at_its_line() {
    let Some((root, c)) = five_axis() else { return };
    let nc = append_seed(
        &std::fs::read_to_string(root.join(&c.nc)).expect("nc"),
        "(OPERATION: Seeded gouge)\n\
         G00 X24.105 Y-6.047 Z25. A0. B0.\n\
         G01 X24.105 Y-6.047 Z10.557 A-90. B-75. F100.\n",
    );
    let line = line_of(&nc, "G01 X24.105 Y-6.047 Z10.557 A-90. B-75.");
    let out = cl_check::multiaxis::catalog::run_with(&root, &c, &nc).expect("run");
    let hits: Vec<_> = out
        .findings
        .iter()
        .filter(|f| f.kind == Kind::Gouge && f.line == line)
        .collect();
    assert!(
        !hits.is_empty(),
        "no gouge at line {line}: {:?}",
        out.findings
    );
    for f in hits {
        assert_eq!(f.op, "Seeded gouge");
        assert_eq!(f.obstacle, "part");
        assert_eq!(f.piece, "flutes");
        assert!(!f.rapid);
        assert!(f.depth > CLEAN_GOUGE, "{f:?}");
    }
}

#[test]
fn a_seeded_holder_touch_is_caught_at_its_line() {
    let Some((root, c)) = five_axis() else { return };
    let nc = append_seed(
        &std::fs::read_to_string(root.join(&c.nc)).expect("nc"),
        "(OPERATION: Seeded holder)\n\
         G00 X40. Y40. Z-100. A0. B0.\n\
         G01 X0. Y0. Z-100. A0. B0. F500.\n",
    );
    let line = line_of(&nc, "G01 X0. Y0. Z-100. A0. B0. F500.");
    let out = cl_check::multiaxis::catalog::run_with(&root, &c, &nc).expect("run");
    let hits: Vec<_> = out
        .findings
        .iter()
        .filter(|f| f.kind == Kind::HolderPart && f.line == line)
        .collect();
    assert!(
        !hits.is_empty(),
        "no holder touch at line {line}: {:?}",
        out.findings
    );
    for f in hits {
        assert_eq!(f.op, "Seeded holder");
        assert_eq!(f.obstacle, "part");
        assert!(f.piece == "holder" || f.piece == "shank", "{f:?}");
        assert!(!f.rapid);
    }
}

/// The tip height of the spindle seed. Its NC lines are built from this value.
const SPINDLE_SEED_Z: f64 = -150.0;
/// The X and Y where the spindle seed's feed ends. Its NC lines are built
/// from these values.
const SPINDLE_SEED_END: (f64, f64) = (0.0, 0.0);

/// The rapid and the feed of the spindle seed, from [`SPINDLE_SEED_Z`] and
/// [`SPINDLE_SEED_END`]. The geometry guard and the run use the same numbers.
fn spindle_seed_lines() -> (String, String) {
    let (x, y) = SPINDLE_SEED_END;
    let z = SPINDLE_SEED_Z;
    (
        format!("G00 X80. Y80. Z{z:.1} A0. B0."),
        format!("G01 X{x:.1} Y{y:.1} Z{z:.1} A0. B0. F500."),
    )
}

/// The seed's NC words follow the constants, so the geometry guard checks the
/// seed the run uses. Runs without a CamCraft checkout.
#[test]
fn the_spindle_seed_lines_follow_the_constants() {
    let (rapid, feed) = spindle_seed_lines();
    assert_eq!(rapid, "G00 X80. Y80. Z-150.0 A0. B0.");
    assert_eq!(feed, "G01 X0.0 Y0.0 Z-150.0 A0. B0. F500.");
    let (x, y) = SPINDLE_SEED_END;
    for (word, v) in [('X', x), ('Y', y), ('Z', SPINDLE_SEED_Z)] {
        let n: f64 = feed
            .split_whitespace()
            .find_map(|w| w.strip_prefix(word))
            .and_then(|s| s.parse().ok())
            .unwrap_or(f64::NAN);
        assert_eq!(n, v, "{word} word of {feed}");
    }
}

/// Checks the geometry the spindle seed relies on, from the same project and
/// part files the run reads: with the tip at [`SPINDLE_SEED_Z`] the holder top
/// is below the part by more than the clearance, the spindle body reaches into
/// the part's Z range, and the seed path ends inside the part's XY extent. A
/// catalog change that breaks this fails here with the numbers, not later as
/// "no spindle touch".
fn assert_spindle_seed_geometry(root: &std::path::Path, c: &Case) {
    use cl_check::multiaxis::{
        project,
        shapes::{Assembly, Obstacle},
    };
    let proj = std::fs::read_to_string(root.join(&c.camproj)).expect("camproj");
    let tool = project::tool(&proj, &c.tool).expect("project tool");
    let reach = Assembly::new(&tool).expect("tool assembly").reach;
    let (_, len) = project::spindle(&proj)
        .expect("project spindle")
        .expect("the five-axis project states a spindle body");
    let part = std::fs::read_to_string(root.join(&c.part)).expect("part");
    let (min, max) = Obstacle::obj_bounds(&part).expect("part bounds");
    let holder_top = SPINDLE_SEED_Z + reach;
    assert!(
        holder_top < min[2] - c.tolerance.clearance,
        "seed geometry: holder top Z{holder_top} is not below the part bottom Z{} \
         by more than the clearance {}",
        min[2],
        c.tolerance.clearance
    );
    assert!(
        holder_top + len > min[2],
        "seed geometry: the spindle body (Z{holder_top} to Z{}) does not reach \
         the part bottom Z{}",
        holder_top + len,
        min[2]
    );
    let (x, y) = SPINDLE_SEED_END;
    assert!(
        (min[0]..=max[0]).contains(&x) && (min[1]..=max[1]).contains(&y),
        "seed geometry: the seed ends at X{x} Y{y}, outside the part {min:?}..{max:?}"
    );
}

/// The spindle body comes from the project's machine (`spindle_d` by
/// `spindle_len`) and stands on the end of the holder. A feed at
/// [`SPINDLE_SEED_Z`] under the part keeps the flutes, the shank and the holder
/// below the part, while the spindle body runs through it
/// ([`assert_spindle_seed_geometry`] checks this). Only the spindle can touch,
/// so the test fails when the catalog run stops adding the project's spindle
/// body.
#[test]
fn a_seeded_spindle_touch_is_caught_at_its_line() {
    let Some((root, c)) = five_axis() else { return };
    assert_spindle_seed_geometry(&root, &c);
    let (rapid, feed) = spindle_seed_lines();
    let nc = append_seed(
        &std::fs::read_to_string(root.join(&c.nc)).expect("nc"),
        &format!("(OPERATION: Seeded spindle)\n{rapid}\n{feed}\n"),
    );
    let line = line_of(&nc, &feed);
    let out = cl_check::multiaxis::catalog::run_with(&root, &c, &nc).expect("run");
    let at_line: Vec<_> = out.findings.iter().filter(|f| f.line == line).collect();
    let hits: Vec<_> = at_line
        .iter()
        .filter(|f| f.kind == Kind::HolderPart)
        .collect();
    assert!(
        !hits.is_empty(),
        "no spindle touch at line {line}: {:?}",
        out.findings
    );
    for f in &at_line {
        assert_eq!(f.op, "Seeded spindle");
        assert_eq!(f.piece, "spindle", "only the spindle body may touch: {f:?}");
        assert!(!f.rapid);
    }
}

#[test]
fn a_seeded_fixture_touch_is_caught_at_its_line() {
    let Some((root, mut c)) = five_axis() else {
        return;
    };
    c.fixture.push(Solid {
        name: "clamp".into(),
        shape: "box".into(),
        min: Some([37.0, 37.0, -60.0]),
        max: Some([43.0, 43.0, -56.0]),
        base: None,
        radius: None,
        height: None,
        file: None,
    });
    let nc = append_seed(
        &std::fs::read_to_string(root.join(&c.nc)).expect("nc"),
        "(OPERATION: Seeded fixture)\n\
         G00 X60. Y60. Z-100. A0. B0.\n\
         G01 X40. Y40. Z-100. A0. B0. F500.\n",
    );
    let line = line_of(&nc, "G01 X40. Y40. Z-100. A0. B0. F500.");
    let clean = std::fs::read_to_string(root.join(&c.nc)).expect("nc");
    let out = cl_check::multiaxis::catalog::run_with(&root, &c, &clean).expect("clean");
    assert!(
        !out.findings.iter().any(|f| f.kind == Kind::FixtureTouch),
        "the clamp is in the clean path: {:?}",
        out.findings
    );
    let out = cl_check::multiaxis::catalog::run_with(&root, &c, &nc).expect("run");
    let hits: Vec<_> = out
        .findings
        .iter()
        .filter(|f| f.kind == Kind::FixtureTouch && f.line == line)
        .collect();
    assert!(
        !hits.is_empty(),
        "no fixture touch at line {line}: {:?}",
        out.findings
    );
    for f in hits {
        assert_eq!(f.op, "Seeded fixture");
        assert_eq!(f.obstacle, "clamp");
        assert_eq!(f.piece, "flutes");
        assert!(!f.rapid);
    }
}
