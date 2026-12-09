//! The part-turning 4th-axis catalog case `multiaxis/wrapped`, read from a
//! CamCraft checkout (set CAMCRAFT_CHECKOUT to a directory that holds
//! `examples/catalog/...`; the tests pass without doing anything when it is
//! not set). Checks, with no oracle, that the posted program and CamCraft's
//! own CL moves agree on every feed pose with the table kinematics of
//! CamCraftLabs#129, that the other frame does not, and that a wrong index
//! word is found at its NC line. Provenance: our own test of our own readers
//! against CamCraft's own output.

use cl_check::case::{Case, CaseFile};
use cl_check::{Move, MoveKind, cl, index, nc, table};

const CASES: &str = include_str!("../../../pilot/clcheck/cases.toml");

struct Loaded {
    case: Case,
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
        .find(|c| c.name == "multiaxis/wrapped")
        .expect("case")
        .clone();
    let names = case.op_names();
    let camproj = case.camproj.as_deref().expect("camproj");
    let proj = std::fs::read_to_string(format!("{root}/{camproj}")).expect("camproj");
    let text = std::fs::read_to_string(format!("{root}/{}", case.nc)).expect("nc");
    Some(Loaded {
        rotary: index::rotary_from_camproj(&proj, case.table_pivot).expect("rotary"),
        cl: cl::read(&proj, &names).expect("cl reads"),
        case,
        names,
        text,
    })
}

#[test]
fn the_project_machine_is_one_part_turning_a_axis() {
    let Some(l) = load() else { return };
    assert_eq!(l.rotary.len(), 1);
    assert_eq!(l.rotary[0].letter, 'A');
    assert!(l.rotary[0].turns_part);
    assert_eq!(l.rotary[0].axis, [1.0, 0.0, 0.0]);
    assert_eq!(l.case.table_pivot, Some([0.0; 3]));
}

#[test]
fn every_posted_feed_pose_agrees_with_the_cl() {
    let Some(l) = load() else { return };
    let moves = nc::read_indexed(&l.text, &l.names, &l.rotary).expect("nc reads");
    for (op, name) in l.names.iter().enumerate() {
        let count = |k: MoveKind| moves.iter().filter(|m| m.op == op && m.kind == k).count();
        let (fixed, turning) = (count(MoveKind::Feed), count(MoveKind::Simultaneous));
        eprintln!("{name}: {fixed} feed blocks hold A, {turning} turn it");
        assert!(fixed > 0 && turning > 0, "{name}: {fixed} / {turning}");
    }
    let (found, error) = table::axis_mismatches(&l.rotary, &moves, &l.cl, 0.01);
    assert!(found.is_empty(), "{found:?}");
    assert_eq!(error, None);
}

/// The other frame (X Y Z as part-frame tips, as with tool centre point
/// control) leaves CL moves without a posted block: the comparison is not
/// blind to the frame.
#[test]
fn the_tool_centre_point_frame_does_not_agree() {
    let Some(l) = load() else { return };
    let tcp: Vec<Move> = nc::read_indexed(&l.text, &l.names, &l.rotary)
        .expect("nc reads")
        .into_iter()
        .map(|mut m| {
            let back = table::machine_point(&l.rotary, m.to, m.axis);
            m.to = back;
            m
        })
        .collect();
    let (_, error) = table::axis_mismatches(&l.rotary, &tcp, &l.cl, 0.01);
    assert!(error.is_some_and(|e| e.contains("no posted block")));
}

/// Seeded fault: the Wrap finish index word posted 10 degrees off (A38.826
/// -> A28.826). The four feed blocks that hold that angle no longer have
/// the CL axis, and the finding is at the NC line that holds the word.
#[test]
fn a_wrong_index_angle_is_found_at_its_nc_line() {
    let Some(l) = load() else { return };
    let line = l
        .text
        .lines()
        .position(|t| t == "G0 A38.826")
        .expect("the Wrap finish index block")
        + 1;
    assert_eq!(line, 3241, "the seed's line in CamCraft bd6c63e");
    let bad = l.text.replacen("G0 A38.826", "G0 A28.826", 1);
    let moves = nc::read_indexed(&bad, &l.names, &l.rotary).expect("nc reads");
    let (found, error) = table::axis_mismatches(&l.rotary, &moves, &l.cl, 0.01);
    assert_eq!(error, None);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!((found[0].line, found[0].op, found[0].count), (line, 1, 4));
    assert!(
        (found[0].degrees - 10.0).abs() < 1e-3,
        "{}",
        found[0].degrees
    );
}
