//! The texts of the machine fit that `mold make` does not reach, because it checks its input
//! first or always gives a block and a gate (CamCraftLabs#711): each error and note of
//! `fit::check` reads from the catalog.
//! Provenance: our own tests.

mod make_common;

use make_common::part;
use mold::fit::{Feed, Flow, Job, Tables, check};

fn job() -> Job {
    Job {
        process: "injection".into(),
        material: "ldpe".into(),
        machine: "morgan-g100t".into(),
        pull: [0.0, 0.0, 1.0],
        cavities: 1,
        feed: Feed::default(),
        block_mm: None,
        flow: None,
    }
}

/// A change to the job of [`job`].
type Change = dyn Fn(&mut Job);

fn error(change: impl Fn(&mut Job)) -> String {
    let t = Tables::shipped().expect("tables");
    let tris = mold::make_checks::tris(&part("clean"));
    let mut j = job();
    change(&mut j);
    check(&tris, &j, &t).expect_err("refused")
}

#[test]
fn each_refusal_of_the_fit_names_what_is_wrong() {
    let cases: [(&Change, &str); 7] = [
        (
            &|j| j.process = "nope".into(),
            "mold fit: no process nope in processes.json",
        ),
        (
            &|j| j.material = "nope".into(),
            "mold fit: no material nope in materials.json",
        ),
        (
            &|j| j.machine = "nope".into(),
            "mold fit: no machine nope in machines.json",
        ),
        (
            &|j| j.process = "gravity-permanent".into(),
            "mold fit: machines.json holds injection machines; process gravity-permanent has none (gravity uses CAST-MELT)",
        ),
        (
            &|j| j.material = "aluminium-a356".into(),
            "mold fit: process injection does not take aluminium-a356",
        ),
        (&|j| j.cavities = 0, "mold fit: at least one cavity"),
        (
            &|j| j.feed.volume_mm3 = -1.0,
            "mold fit: the feed volume and area are numbers of zero or more",
        ),
    ];
    for (change, want) in cases {
        assert_eq!(error(change), want);
    }
    let wall = error(|j| {
        j.flow = Some(Flow {
            gate: [0.0, 0.0, 0.0],
            wall_mm: 0.0,
        })
    });
    assert_eq!(wall, "mold fit: the wall is a number above zero");
}

#[test]
fn a_fit_without_a_block_or_a_gate_says_what_it_did_not_check() {
    let t = Tables::shipped().expect("tables");
    let tris = mold::make_checks::tris(&part("clean"));
    let f = check(&tris, &job(), &t).expect("fit");
    assert!(
        f.notes
            .contains(&"MOLD-FLOW: not run, no gate and wall given".to_string()),
        "{:?}",
        f.notes
    );
    assert!(
        f.notes
            .iter()
            .any(|n| n
                .starts_with("MOLD-SIZE: no block given, so the part's own extents are checked")),
        "{:?}",
        f.notes
    );
    let detail = f.findings.first().and_then(|x| x.location.detail.clone());
    assert!(
        detail.is_some_and(|d| d.ends_with(", 1 cavity, pull [0.0, 0.0, 1.0]")),
        "{:?}",
        f.findings
    );
}
