//! Seeded faults on the committed lathe case `pilot/clcheck/lathe/stub.toml`
//! (own data, so this runs in CI): each fault is one edited block of the
//! program, and the check must report it at that NC line (CamCraftLabs#22).

use std::path::Path;

use cl_check::lathe::case::{Case, run_with};
use cl_check::lathe::check::{Kind, Output};

fn dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../pilot/clcheck/lathe")
}

fn load() -> (Case, String) {
    let d = dir();
    let case = Case::parse(&std::fs::read_to_string(d.join("stub.toml")).unwrap()).unwrap();
    let nc = std::fs::read_to_string(d.join("stub.nc")).unwrap();
    (case, nc)
}

/// The program with `old` replaced by `new` on the 1-based `line` only.
fn seed(nc: &str, line: usize, old: &str, new: &str) -> String {
    let mut out = Vec::new();
    let mut hit = false;
    for (i, l) in nc.lines().enumerate() {
        if i + 1 == line {
            assert!(l.contains(old), "line {line} is {l:?}, not {old:?}");
            out.push(l.replacen(old, new, 1));
            hit = true;
        } else {
            out.push(l.to_string());
        }
    }
    assert!(hit, "no line {line}");
    out.join("\n") + "\n"
}

fn run(case: &Case, nc: &str) -> Result<Output, String> {
    run_with(case, &dir(), None, nc)
}

fn has(o: &Output, kind: Kind, line: usize) -> bool {
    o.findings.iter().any(|f| f.kind == kind && f.line == line)
}

#[test]
fn the_clean_program_has_no_finding() {
    let (c, nc) = load();
    let o = run(&c, &nc).unwrap();
    assert_eq!(o.findings, vec![], "{:?}", o.findings);
    assert_eq!(o.stats.ops, 3);
    // The convex-corner chords and the nose radius keep the margin tiny but not negative.
    assert!(o.stats.min_margin > -0.02, "{}", o.stats.min_margin);
}

#[test]
fn an_od_overcut_is_found_at_its_line() {
    let (c, nc) = load();
    // Line 10 turns r 10; X19.5 is 0.25 mm into the part.
    let o = run(&c, &seed(&nc, 10, "X20.", "X19.5")).unwrap();
    assert!(has(&o, Kind::Gouge, 10), "{:?}", o.findings);
    let f = o
        .findings
        .iter()
        .find(|f| f.kind == Kind::Gouge && f.line == 10)
        .unwrap();
    assert!(f.depth > 0.2 && f.depth < 0.3, "{}", f.depth);
    assert_eq!(f.op, "Turn OD");
}

#[test]
fn an_od_pass_that_stops_short_leaves_material_at_its_line() {
    let (c, nc) = load();
    let o = run(&c, &seed(&nc, 15, "Z39.", "Z30.")).unwrap();
    let f = o
        .findings
        .iter()
        .find(|f| f.kind == Kind::Leftover)
        .unwrap_or_else(|| panic!("no leftover: {:?}", o.findings));
    assert_eq!(f.line, 15);
    assert!(f.at[1] > 30.0 && f.at[0] == 8.0, "{:?}", f.at);
}

#[test]
fn a_bore_overcut_and_a_bore_leftover_are_found_at_their_line() {
    let (c, nc) = load();
    let o = run(&c, &seed(&nc, 25, "X8.", "X8.4")).unwrap();
    assert!(has(&o, Kind::Gouge, 25), "{:?}", o.findings);
    let o = run(&c, &seed(&nc, 25, "X8.", "X7.")).unwrap();
    assert!(has(&o, Kind::Leftover, 25), "{:?}", o.findings);
}

#[test]
fn a_groove_that_is_too_deep_or_too_shallow_is_found_at_its_line() {
    let (c, nc) = load();
    let o = run(&c, &seed(&nc, 34, "X16.", "X15.")).unwrap();
    assert!(has(&o, Kind::Gouge, 34), "{:?}", o.findings);
    let o = run(&c, &seed(&nc, 34, "X16.", "X17.")).unwrap();
    assert!(has(&o, Kind::Leftover, 34), "{:?}", o.findings);
}

#[test]
fn a_blade_in_the_wrong_z_position_cuts_the_wall() {
    let (c, nc) = load();
    // The groove is Z8..Z11 and the blade is 3 wide: Z8.5 puts it into the Z11 wall.
    let o = run(&c, &seed(&nc, 34, "Z8.", "Z8.5")).unwrap();
    assert!(has(&o, Kind::Gouge, 34), "{:?}", o.findings);
}

#[test]
fn a_rapid_into_the_part_is_found_at_its_line() {
    let (c, nc) = load();
    let o = run(&c, &seed(&nc, 16, "X22.", "X14.")).unwrap();
    assert!(has(&o, Kind::RapidGouge, 16), "{:?}", o.findings);
}

#[test]
fn a_wrong_tool_call_is_refused_with_both_numbers() {
    let (c, nc) = load();
    let e = run(&c, &seed(&nc, 31, "T0303", "T0101")).unwrap_err();
    assert!(e.contains("T0101") && e.contains("T0303"), "{e}");
}

#[test]
fn a_wrong_tip_direction_in_the_tool_data_shows_in_the_operation() {
    let (mut c, nc) = load();
    // The offset of the posted point to the nose centre: the wrong sign in Z.
    c.tool[0].insert = cl_check::lathe::tool::Insert::Round {
        nose_radius: 0.4,
        centre: [1.0, -1.0],
    };
    let o = run(&c, &nc).unwrap();
    assert!(
        o.findings.iter().any(|f| f.op == "Turn OD"),
        "{:?}",
        o.findings
    );
    assert!(o.findings.iter().all(|f| f.op == "Turn OD"));
}

#[test]
fn unreadable_programs_are_refused_not_checked() {
    let (c, nc) = load();
    let e = run(&c, &seed(&nc, 11, "G01", "G02")).unwrap_err();
    assert!(e.contains("line 11") && e.contains("arc"), "{e}");
    let e = run(&c, &nc.replace("(OPERATION: Bore", "(OPERATION: Hole")).unwrap_err();
    assert!(e.contains("Hole") || e.contains("Bore"), "{e}");
}
