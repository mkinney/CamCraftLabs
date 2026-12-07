//! The lane file runs clean (hard cases agree, seeded faults are caught), and
//! the checks themselves fail when they should: a fault that is too small to
//! see is reported as missed, and a CamCraft path that is off is a difference.

use std::fs;
use std::path::PathBuf;

use offset_check::cases::CaseFile;
use offset_check::run::{Status, run};

fn lane() -> CaseFile {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../lane/offset-check.toml");
    CaseFile::parse(&fs::read_to_string(p).unwrap()).unwrap()
}

#[test]
fn hard_cases_agree_and_the_three_seeded_faults_are_caught() {
    let mut f = lane();
    f.catalog.clear();
    let rows = run(&f, None);
    let bad: Vec<_> = rows
        .iter()
        .filter(|r| r.status.is_failure())
        .map(|r| &r.name)
        .collect();
    assert!(bad.is_empty(), "failures: {bad:?}");
    assert_eq!(
        rows.iter().filter(|r| r.status == Status::Caught).count(),
        3
    );
    assert!(f.cases.len() >= 8);
}

#[test]
fn a_fault_too_small_to_see_is_missed() {
    let mut f = lane();
    f.catalog.clear();
    f.fault.retain(|x| x.kind == "wrong_distance");
    f.fault[0].amount = 0.0005;
    let rows = run(&f, None);
    assert!(
        rows.iter()
            .any(|r| r.status == Status::Missed && r.status.is_failure())
    );
}

#[test]
fn unknown_fault_kind_is_refused() {
    let text = "[tolerance]\nhausdorff=0.01\nsag=0.002\ndensity=0.02\n\
        [[case]]\nname=\"a\"\nnote=\"\"\ndelta=-1.0\nouter={start=[0,0],segs=[{to=[5,0]},{to=[5,5]},{to=[0,0]}]}\n\
        [[fault]]\nname=\"f\"\ncase=\"a\"\nkind=\"shrug\"\n";
    assert!(CaseFile::parse(text).unwrap_err().contains("unknown kind"));
}

/// A project with one slot (centres 4 mm apart, 6 mm wide) and a 4 mm tool:
/// the true centre path is a stadium of radius 1 mm. The path in the project
/// is a stadium of radius `1 + grow` mm.
fn project(grow: f64) -> String {
    let r = 1.0 + grow;
    let (ax, bx) = (-2.0_f64, 2.0_f64);
    let mv = |kind: &str, from: [f64; 2], to: [f64; 2], c: Option<([f64; 2], bool)>| {
        let arc = c.map_or(String::new(), |(c, ccw)| {
            format!(",\"arc\":{{\"center\":[{},{}],\"ccw\":{ccw}}}", c[0], c[1])
        });
        format!(
            "{{\"kind\":\"{kind}\",\"from\":[{},{},5],\"to\":[{},{},5]{arc}}}",
            from[0], from[1], to[0], to[1]
        )
    };
    let moves = [
        mv("feed", [ax, -r], [bx, -r], None),
        mv("feed", [bx, -r], [bx, r], Some(([bx, 0.0], true))),
        mv("feed", [bx, r], [ax, r], None),
        mv("feed", [ax, r], [ax, -r], Some(([ax, 0.0], true))),
    ]
    .join(",");
    format!(
        "{{\"entities\":[{{\"kind\":\"tool\",\"name\":\"T\",\"tool\":{{\"diameter\":4.0}}}},\
         {{\"kind\":\"operation\",\"name\":\"S\",\"operation\":{{\"tool\":\"T\",\"order\":0,\
         \"params\":{{\"slot\":{{\"a\":[-2,0],\"b\":[2,0],\"width\":6.0,\"stock_to_leave\":0.0}}}},\
         \"cache\":{{\"moves\":[{moves}]}}}}}}]}}"
    )
}

fn catalog_row(grow: f64, tag: &str) -> Status {
    let dir = std::env::temp_dir().join(format!("offset-check-test-{}-{tag}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("p.camproj"), project(grow)).unwrap();
    let text = "[tolerance]\nhausdorff=0.01\nsag=0.002\ndensity=0.02\n\
        [[catalog]]\nname=\"s\"\ncamproj=\"p.camproj\"\nop=\"S\"\nboundary=\"slot\"\n";
    let rows = run(&CaseFile::parse(text).unwrap(), Some(&dir));
    fs::remove_dir_all(&dir).unwrap();
    rows.into_iter().next().unwrap().status
}

/// A pocket whose floor is a 10 x 10 square at Z 5 in an OBJ model, with a 4 mm
/// tool: the true centre path is the square inset by 2 mm. The path in the
/// project is the square inset by `inset` mm.
fn pocket_row(inset: f64, tag: &str) -> Status {
    let dir =
        std::env::temp_dir().join(format!("offset-check-pocket-{}-{tag}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("m.obj"),
        "v 0 0 5\nv 10 0 5\nv 10 10 5\nv 0 10 5\nf 1 2 3 4\n",
    )
    .unwrap();
    let (a, b) = (inset, 10.0 - inset);
    let corners = [[a, a], [b, a], [b, b], [a, b], [a, a]];
    let moves: Vec<String> = corners
        .windows(2)
        .map(|w| {
            format!(
                "{{\"kind\":\"feed\",\"from\":[{},{},5],\"to\":[{},{},5]}}",
                w[0][0], w[0][1], w[1][0], w[1][1]
            )
        })
        .collect();
    fs::write(
        dir.join("p.camproj"),
        format!(
            "{{\"entities\":[{{\"kind\":\"tool\",\"name\":\"T\",\"tool\":{{\"diameter\":4.0}}}},\
             {{\"kind\":\"operation\",\"name\":\"P\",\"operation\":{{\"tool\":\"T\",\"order\":0,\
             \"params\":{{\"pocket\":{{\"stock_to_leave\":0.0}}}},\
             \"cache\":{{\"moves\":[{}]}}}}}}]}}",
            moves.join(",")
        ),
    )
    .unwrap();
    let text = "[tolerance]\nhausdorff=0.01\nsag=0.002\ndensity=0.02\n\
        [[catalog]]\nname=\"p\"\ncamproj=\"p.camproj\"\nop=\"P\"\nboundary=\"obj_floor\"\n\
        obj=\"m.obj\"\nfloor_z=5.0\n";
    let rows = run(&CaseFile::parse(text).unwrap(), Some(&dir));
    fs::remove_dir_all(&dir).unwrap();
    rows.into_iter().next().unwrap().status
}

#[test]
fn a_pocket_from_an_obj_floor_agrees_and_a_wrong_inset_is_a_difference() {
    assert_eq!(pocket_row(2.0, "ok"), Status::Agree);
    assert_eq!(pocket_row(1.5, "wrong"), Status::Differ);
}

#[test]
fn a_correct_camcraft_path_agrees_and_an_oversize_one_is_a_difference() {
    assert_eq!(catalog_row(0.0, "ok"), Status::Agree);
    assert_eq!(catalog_row(0.05, "big"), Status::Differ);
}
