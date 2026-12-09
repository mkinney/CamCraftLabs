//! The indexed catalog case, read from a CamCraft checkout (set
//! CAMCRAFT_CHECKOUT to a directory that holds `examples/catalog/...`; the
//! tests pass without doing anything when it is not set, so CI needs no
//! CamCraft files). Checks, with no oracle, that the posted program and
//! CamCraft's own CL moves agree: the tool axis that the rotary words give
//! (axes from the machine in the project) equals the CL axis of each
//! operation, and the feed moves land on the same points. Provenance: our
//! own test of our own readers against CamCraft's own output.

use cl_check::case::CaseFile;
use cl_check::{Move, MoveKind, cl, index, nc};

const CASES: &str = include_str!("../../../pilot/clcheck/cases.toml");

struct Loaded {
    names: Vec<String>,
    text: String,
    rotary: Vec<index::Rotary>,
    cl: Vec<Move>,
}

fn load() -> Option<Loaded> {
    let root = std::env::var("CAMCRAFT_CHECKOUT").ok()?;
    let file = CaseFile::parse(CASES).expect("cases parse");
    let case = file
        .case
        .iter()
        .find(|c| c.name == "multiaxis/indexed")
        .expect("case");
    let names = case.op_names();
    let camproj = case.camproj.as_deref().expect("camproj");
    let proj = std::fs::read_to_string(format!("{root}/{camproj}")).expect("camproj");
    let text = std::fs::read_to_string(format!("{root}/{}", case.nc)).expect("nc");
    Some(Loaded {
        rotary: index::rotary_from_camproj(&proj, case.table_pivot).expect("rotary"),
        cl: cl::read(&proj, &names).expect("cl reads"),
        names,
        text,
    })
}

#[test]
fn nc_and_cl_agree_on_axes_and_feed_points() {
    let Some(l) = load() else { return };
    let nc_moves = nc::read_indexed(&l.text, &l.names, &l.rotary).expect("nc reads");
    for (op, name) in l.names.iter().enumerate() {
        let feed = |m: &[Move]| -> Vec<Move> {
            m.iter()
                .filter(|m| m.op == op && m.kind == MoveKind::Feed)
                .cloned()
                .collect()
        };
        let (n, c) = (feed(&nc_moves), feed(&l.cl));
        assert!(!n.is_empty(), "{name}: no NC feed moves");
        assert_eq!(n.len(), c.len(), "{name}: feed move counts");
        for (a, b) in n.iter().zip(&c) {
            assert!(
                index::angle_between(a.axis, b.axis) < 0.01,
                "{name}: NC line {} axis {:?} vs CL {:?}",
                a.line,
                a.axis,
                b.axis
            );
            let d: f64 = (0..3)
                .map(|k| (a.to[k] - b.to[k]).abs())
                .fold(0.0, f64::max);
            assert!(d < 0.002, "{name}: NC line {} is {d} mm from CL", a.line);
        }
    }
}

/// Seeded fault: the first index word posted 10 degrees off (A90 -> A80).
/// The CL axes are CamCraft's own, so the posted axis no longer agrees, and
/// the finding is at the NC line that holds the word.
#[test]
fn a_wrong_index_angle_is_found_at_its_nc_line() {
    let Some(l) = load() else { return };
    let clean = nc::read_indexed(&l.text, &l.names, &l.rotary).expect("nc reads");
    assert!(index::axis_mismatches(&clean, &l.cl, 0.01).is_empty());
    let line = l
        .text
        .lines()
        .position(|t| t.contains("A90. B0."))
        .expect("the front pocket's index block")
        + 1;
    let bad = l.text.replacen("A90. B0.", "A80. B0.", 1);
    let moves = nc::read_indexed(&bad, &l.names, &l.rotary).expect("nc reads");
    let found = index::axis_mismatches(&moves, &l.cl, 0.01);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!((found[0].line, found[0].op), (line, 0));
    assert!((found[0].degrees - 10.0).abs() < 1e-6);
}
